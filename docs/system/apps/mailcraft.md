# MailCraft

Design for Outlook workflows. Nothing described in this chapter is built yet.
App facts and source locations are **from study, not verified** in this workspace.
[Spine](../00-spine.md) · [adapter](../adapter.md) · [document API](../document-api.md) · [permissions](../permissions.md) ·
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

[MailCraft domain study](../../redesign/apps/mailcraft.md) · [Workspace adapters](../../redesign/pair/adapters-workspace.md#mailcraft)

## 2. Kinds hosted and slots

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
| `ui.param`, `ui.page`, `ui.status` | Analysis options, export settings and reader summary | `crates/ui-egui/src/chrome.rs:473` and compose settings | L2 | M · proof without extra reads |
| `ui.overlay` | Host-rendered draft underline and calendar preview | `crates/ui-egui/src/spelling.rs:846`, `calendar_view.rs:1142` | L2 | L · anchors and trusted chrome |
| `ui.decorations` | Scoped message and task row status | `crates/ui-egui/src/mail_view.rs:136`, `tasks_view.rs:57` | L2 | M · authorized visible targets only |
| `tool.pointer` | Calendar planning overlay | native week view in `calendar_view.rs` | L2 | L · collision, focus and timed recurrence |
| `job` | Analyze chosen mail, draft or free/busy and stage artifacts | `crates/host/src/jobs.rs` | L2 | L · immutable scope and no sync on trial |
| `hook.event` | Selection, draft and named committed rule events | selection, compose and sync apply paths | L2 | M · scoped event generation |
| `hook.check` | Advisory review at native Send | `crates/engine/src/send_warnings.rs` | L2 | L · explicit no authorization path |

There is no L1 Processor pipeline for mail. Keep HTML, image and audio rendering native.
No studio, formula or motion Processors. No `geometry.snap`, `cite.source`, `io.codec`,
`io.preview`, `ui.lane` or `hook.timer` in the offer.
No document Elements. Accepted rich text, templates and calendar items are native
data, and sent mail stays interoperable. No embedded live panels or pixels for tracking.
LUT, palette, gradient, pattern, brush and shader asset forms have no offered consumer.
L3 adds panel extensions and replacement, plus approved `transfer`.

## 3. Document API

Offer `text` for selected rich draft spans and admitted mail display blocks.
Offer the common node model for the currently authorized account container,
message, draft, task, event and rule. Calendar recurrence uses app commands
and native projection. Keep scope at the selected message, draft or events.
An account handle qualifies item identity without exposing credentials
or enumerating mailbox content. No whole-account default or cross-account search.
A thread relationship is a separately approved read.

| Node | Public shape when authorized |
|---|---|
| Folder or query result | Selected owner and display label; no implied mailbox traversal |
| Message | Subject, sender and visible header fields, received time, admitted display blocks, attachment descriptors, user-selected flags |
| Draft | Independent draft ID, format, subject, sent-by-user status, visible body ranges and only opted-in recipient fields |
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
on the resulting draft as a separate action.

## 4. Evaluation integration

### Read pane, compose and private recipients

The reader provides selected authorized message headers and sanitized native blocks.
Do not hydrate attachments, resolve embedded URLs, fetch pixels, execute HTML or
deliver a payload to external CRM when a pane opens. Links display as inert text.
The entry may prepare a local task, pick a destination file or request a reviewed
connector operation. User consent shows exact selected fields, recipient and account
before a named post-core upload. Hide Bcc, recipient suggestions, contact identities,
other folders, thread bodies, attachments and quoted remote content by default.
Bcc stays unavailable to guests in the first offer, including metadata and counts.
Project explicitly approved To/Cc values only for allowed preview with a bounded
selector. Selection and grant intersections apply before counting.
Safety warnings can return host-approved category summaries without recipient data.

Compose proofing reuses the portable `text.checker` driver. Select committed
paragraph windows from `RichBody`, with language, style and quote boundaries.
Capture draft ID, account, revision, expected range and quote/edit scope.
Suppress during IME preedit at `compose/editor.rs:866`. Use an off-thread local
worker and one current foreground request. The host paints underline geometry in
`spelling.rs:846` and a suggestion card. Accept enters one reversible native
`RichBody` edit with an expected text check. A completion ghost also expires on
caret movement, compose closure or a switch to a different forwarded message.
No automatic spellchecker network. A paid translation or writing service needs
`network` and fresh per-request projection review after the broker ships.

### Calendar, rules and native Send

A calendar panel receives local free/busy intervals in one captured time zone and
selected date range. Read titles, attendee data or attached content only when separately
granted and implemented. Preserve floating dates, all-day boundaries and recurrence
exceptions. Render a time-blocking ghost in native week geometry.
On accept, stage a host-native local appointment or `.ics` file to an approved
destination. Event invites, RSVP publication and cross-account moves remain native.
An external scheduling lookup needs a reviewed post-core `network` operation.
A local planner uses only approved intervals and works offline.

Rule entries analyze a chosen message projection and return a typed classification.
Use a bounded local rule test with preview. In an approved native rule, map to
allowlisted reversible local actions such as categorize or set a follow-up.
Keep routing to a remote folder, deletion and external sends out of plugin rule
evaluation. Use `background` only for a named approved unattended trigger
alongside the right document read, and stop on revoke. Account sync and plugin
activation are separate. A rule result is neither a send nor an auto-reply.

Native send warnings at `crates/engine/src/send_warnings.rs` always run.
An optional local `hook.check` may advise from a deliberately scoped projection
after the user's Send click. Its result or timeout is one input to trusted send UI.
It receives no outbound action and never supplies confirmation, trust or a Bcc edit.
Set an initial 50 ms foreground budget for local preparation and analysis. If the
entry is unavailable or times out, show the exact advisory outcome.
A local plugin check shall never weaken a required native warning or decide
recipient privacy. Native send action binds the confirmed draft revision and actual
recipients. Test that a guest cannot mint or reuse confirmation parameters.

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
Calendar tool overlays map confirmed native time to visible week coordinates
and have an equivalent keyboard action.

L3 permits Calendar Side and Task Details body replacement after pin qualification.
Keep the reading document renderer, compose, sender warnings, Send modal, native
account and permissions settings, folders and support surfaces host-owned.
Never auto-open a pane from a message or draw outside its clipping region.
Restore native focus and body on close, error or revocation.
Qualify KWin activation, Wayland drops and HTML/picture paste before changing the
winit stack. Keep headless previews usable where possible.

## 6. Persistence

Store local plugin placement/metadata only for accepted draft, calendar or mailbox
records in an app-owned versioned sidecar keyed by verified stable local identities.
Do not attach plugin state to incoming message bytes, Internet headers, HTML,
remote mailbox flags or calendar invitations by default.
Store accepted content and task/event data in the native model.
Track sync or draft replacement by local lineage and account. Avoid content hash alone
as identity for repeated messages or duplicates across accounts.
Keep grants, pane selection and connection settings in the user profile.
Clear advisory replies, raw recipients and pending jobs on close or revoke.

Audit unknown mailbox metadata today at the current pin. The new native backup/share
format must preserve unknown framed records and check the reader version before
editable open. If a portable native container cannot retain them, export static
standard MIME/calendar content and report omissions. Joining an old local backup
never promotes a provider. Outlook sees ordinary messages, appointments and locally
baked signature text. Do not depend on custom headers, hidden tracking pixels or
foreign add-in metadata. The native editor receives no unsupported remote sync effects.

## 7. Required changes to the app

S <200 lines, M <800, L <2,500, XL ≥2,500. The kit owns shared registry, grants,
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
8. **M · Post-core connector binding.** Mail-owned projections, exact service operation
   and staged receipts. Test one reviewed send, changed selection or grant, and no default upload.

## 8. Reference plugins

The inventory tests whether the same user workflow can be built. Native send, remote
folder publication and tracking remain separate from the plugin offer.
[100-case inventory](../../redesign/apps/mailcraft.tsv)

| Reference workload | Kinds | Document API level | Permissions and scope | Core outcome |
|---|---|---|---|---|
| MA001 HubSpot Sales for Outlook | `data.connector`, `ui.panel` | Common | `document.read` for selected permitted sender; `files` for picked CRM export; `network` for reviewed company/contact lookup | Partial · Local contact context and drafted note. |
| MA002 Salesforce Outlook Integration | `data.connector`, `ui.panel`, `command` | Common | `document.read` and `document.propose` for selected message; `network` for approved CRM read or single write | Partial · Stage a record without automatic upload. |
| MA003 Dynamics 365 App for Outlook | `data.connector`, `ui.panel`, `command` | Common | `document.read` for chosen event or mail; `network` for selected fields to tenant service | Partial · Local record or appointment proposal. |
| MA007 Pipedrive Outlook add-in by Stehrway | `data.connector`, `ui.panel` | Common | `document.read` and `files` for selected cache; `network` for named pipeline query | Partial · Offline sidebar. |
| MA011 Yesware for Outlook | `doc.checker`, `ui.panel` | Family | `document.read` on chosen message; no tracking authority | Partial · Local copy readiness and tracking-free analytics. |
| MA012 Outreach Sales Engagement Outlook Add-In | `data.connector`, `job`, `ui.panel` | App command | `document.read` and `document.edit` for draft assembly; `network` only for reviewed service data | Partial · No outreach send or queue authority. |
| MA014 Mailbutler for Outlook | `text.checker`, `command`, `ui.panel` | Family | `document.propose` for selected drafts; `document.edit` for explicit draft edit; `network` for reviewed service requests | Partial · Local text, snippets and task preparation. |
| MA015 Mailmeteor for Outlook | `data.connector`, `command`, `job` | Family | `files` for picked table, `document.edit` for draft proposals; `network` for optional reviewed dataset fetch | Partial · No bulk send or recipient leak. |
| MA016 Clio Outlook add-in | `data.connector`, `command` | Common | `document.read` for selected matter mail; `files` for chosen export; `network` for approved case upload | Partial · Offline staged case artifact. |
| MA019 Zendesk for Microsoft Outlook | `data.connector`, `command` | Common | `document.read` on selected headers/body; `network` for a reviewed ticket update | Partial · Local draft with selected fields. |
| MA022 Zoom for Outlook | `data.connector`, `command` | App command | `document.read` for busy intervals; `document.edit` for local event; `network` for approved meeting credential-free request | Partial · Offline slot proposal without invites. |
| MA027 Microsoft Teams Meeting add-in | `data.connector`, `command` | App command | `document.read`/`document.edit` for selected local event; `network` for approved meeting link | Partial · Native host handles invitation. |
| MA028 Calendly for Outlook | `ui.overlay`, `data.connector`, `ui.panel`, `command` | Family | `document.read` for allowed local intervals; `network` for hosted scheduling | Partial · Offline free/busy preview. |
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
| MA059 Copilot in Outlook | `text.completion`, `doc.checker`, `ui.panel` | Family | `document.read`/`document.propose` for chosen text; `network` for exact cloud prompt and content | Partial · Local summary and rewrite on bounded inputs. |
| MA060 Exclaimer Outlook add-in | `asset.snippet`, `command`, `data.connector` | Family | `document.edit` on draft; `files` for picked signature library; `network` for approved organization lookup | Partial · Local signature fragment. |
| MA063 WiseStamp for Outlook | `asset.snippet`, `command` | Family | `document.edit` for draft; `network` for named hosted templates | Partial · Materialized offline signature. |
| MA065 KnowBe4 Phish Alert Button | `doc.checker`, `job` | Common | `document.read` for permitted evidence; `files` for staged report; `network` for exact reviewed upload | Partial · No auto-forward or deletion. |
| MA067 Microsoft Report Message add-in | `doc.checker`, `job` | Common | `document.read` for selected metadata; `network` for approved report upload | Partial · Produce a local inert report. |
| MA073 Virtru for Outlook | `doc.checker`, `io.exporter` | App command | `document.read` and `files` for chosen artifact; `network` for qualified external service | Partial · Native protection requires host authority. |
| MA075 Proofpoint Adaptive Email DLP | `doc.checker`, `hook.check` | Family | `document.propose` for advice; `document.read` for extra selected context; `network` only for deliberate remote analysis | Partial · Local advisory cannot authorize sending. |
| MA077 Send Later for Thunderbird | `command`, `ui.panel` | App command | None for local UI | Blocked · Native user must schedule/deliver the draft. |
| MA078 Quicktext for Thunderbird | `asset.snippet`, `command` | Family | `document.edit` for draft insertion; `files` for optional requested template | L2 · Offline snippets. |
| MA080 Sieve mail filtering language | `doc.checker`, `hook.event`, `command` | App command | `document.read`/`document.edit` for local rules, `background` only for admitted unattended trigger | L2 · Categorization and safe conditions. |
| MA082 iTIP calendar scheduling | `io.importer`, `io.exporter`, `command` | App command | `files` for picked calendar bytes; `document.read`/`document.edit` for local appointment; `network` only for reviewed remote service | Partial · Interchange draft, no outbound invites. |
| MA084 MailCraft send warnings | `doc.checker`, `hook.check` | App command | `document.propose` for advice; `document.read` for additional admissible data | L2 · Host warning remains authoritative. |
| MA092 MailCraft digital signature check | `doc.checker`, `ui.panel` | Common | `document.read` for signature status | L2 · Native verification, no trust-store access. |
| MA094 MailCraft PST import | `io.importer`, `job` | App command | `files` for picked data and `document.edit` for native staged import | L2 · Archive import with explicit scope. |
| MA100 MailCraft MCP server | `command` | App command | `document.read`/`document.edit` where approved for exact invocation | Partial · Typed CLI/MCP parity versus guest transport. |

### Coverage of all 100 inventory rows

L0 **0** · L1 **0** · L2 **17** · L3 **0** · Partial **76** · Blocked **7**.

| Core outcome | Inventory IDs | Basis and limiting dependency |
|---|---|---|
| Partial | MA001–MA010, MA016–MA021, MA038–MA048 | Local selected-context panels and prepared drafts, references or exports. Live CRM, ticketing, work and storage operations need the broker. |
| Partial | MA011–MA015, MA034–MA036 | Local timing, review, selected-content analytics or composed artifacts. Send queues, tracking pixels and silent uploads are unavailable. |
| Partial | MA022–MA033, MA058, MA082 | Local appointment, scheduling, poll or calendar file preparation. Network lookup is reviewed after broker; invitation and delivery authority stay native. |
| L2 | MA037, MA049, MA078–MA080, MA083–MA084, MA086, MA088, MA092–MA099 | Local scoped analysis, output, templates, safe rule subset, advice and native projections. |
| Partial | MA050–MA051, MA065–MA076 | Local review, status and staged evidence. A named secure/reporting/signing service needs reviewed transport. Native send, trust and keys remain closed. |
| Partial | MA052–MA057, MA059–MA064 | Offline model, dictionary, signature or template components. Cloud writing, organization schemes and remote language models need reviewed service calls. |
| Partial | MA100 | Inbound MCP may expose explicit typed invocation. Server trust and execution stay native. |
| Blocked | MA077, MA081, MA085, MA087, MA089–MA091 | Scheduled/automatic sends, agent approval, external unsubscribe and persistent global trust settings are closed. |

## 9. First five proof plugins

1. **Offline compose proofing.** Reuse the WordCraft checker package on two drafts
   with identical body text. Compare locale, revoke mid-check and undo one accepted fix.
2. **Local CRM pane.** Pick a file and show only the matched current contact context.
   Plant private recipient canaries and verify zero leakage or network activity.
3. **Local planner.** Place a tentative block using free/busy and a recurrence exception.
   Export an ICS file through the picker. Assert zero invites and no sync publication.
4. **Rule and phishing-report draft.** Run a scoped classifier with a reversible category
   and staged local report. Attempt a synthetic send and confirm native refusal.
5. **Calendar body replacement.** Explicitly choose a provider, use it with keyboard and
   restore built-in. Fault with a native warning open and verify warning and focus behavior.

## 10. Risks and open questions

| Risk | Settlement |
|---|---|
| Cross-account replies and recipient leakage | Duplicate identities across accounts, deliver out of order and inspect guest buffers/logs for Bcc and hidden counts. |
| Native send bypass | Exercise every command front end and nested operation with forged approvals, stale draft and closed warning. |
| Protected content and active remote pixels | Inspect sanitized fixtures and networking stubs for zero implicit hydration. |
| Server sync consistency | Compare mailbox, history and server queue across canceled jobs, sync races and accepted local edits. |
| UI fork parity | Run native Wayland focus, drops, paste and keyboard/reading usability before selecting the pin. |
| Export scope | Check exact MIME, calendar and print outputs against selected fields and absent provider. |

## Spine change requests

- Make explicit that a host's irreversible action, such as native Send, can consume
  a plugin advisory without giving the entry a transaction or confirmation route.
