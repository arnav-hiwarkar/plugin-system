# Presentations, publishing and local tools

12 December 2026 UTC · Pass 13 · [Host plans](../../apps/README.md) · [Decisions](../../decisions.md)

**One product verdict changes.** A reusable animation library needs a way to capture and
reopen a sequence. DeckCraft can propose applying a supplied fragment, but the capture
operations belong to EffectCraft. K2 moves to loss. Pass 13 recorded 79 buildable on paper,
200 with loss and 53 blocked. See the [later audit](coverage.md) for current grades. No host ran.

## Scope and independent checks

Started from `c697d22` through D146. Compared the [publishing](../design-deck-pdf.md) and
[office and notes](../office-notes.md) studies with their [first](design-deck-pdf.md)
and [second](office-notes.md) reviews, then traced the operations to their proposed callers.
Three parallel checks challenged the host plans and pinned paths. The following five new
tables retain the exact ID, name and task for every inventory row. Tests specify expected
behavior, including where an implementation must refuse. They cannot establish vendor
compatibility, model availability or support on another target.

| Host and individual checks | What to build or withhold | Product grades after review |
|---|---|---|
| [DeckCraft](deckcraft-workflows.md) | [Public playback](../../apps/deckcraft.md#show-identity-and-reuse), editor commands and local libraries | K1, K2, K6, K7 loss. K3–5, K8–9 blocked. |
| [PdfCraft](pdfcraft-workflows.md) | [Native text layer and release](../../apps/pdfcraft.md#recognition-and-release), signed revision, print and structure | P1–8 loss. |
| [MailCraft](mailcraft-workflows.md) | [Detached local drafts](../../apps/mailcraft.md#local-drafts-and-sync) and side-effect-free reads | M3 loss. M1–2 and M4–6 blocked. |
| [NoteCraft](notecraft-workflows.md) | [Exact page ownership](../../apps/notecraft.md#page-identity-and-study-records), local scheduling and protected recovery | N5 and N8 buildable with D150. N1–4, N6–7 and N9–10 loss. |
| [Craft Anything](craft-anything-workflows.md) | [Required checks](../../apps/craft-anything.md#check-coverage-and-reuse), sealed observations and reviewed file changes | No original product rows. Two separate comparisons below. |
| [DesignCraft](designcraft-workflows.md) | Reuse pass 10. Recheck [booklet and print output](../../apps/designcraft.md#color-imposition-and-final-output) against PdfCraft | D1–11 loss, D12 blocked, unchanged. |

These are 33 newly reviewed product rows and 12 revisited publishing rows. The additional
500 inventory checks brought the individual test tables to 2,000 IDs at pass 13. The other
300 came from the [audio study](../audio.md), including 34 direct tags and 266 grouped entries.
[Pass 24](audio-workflows.md) adds an individual test for each of those audio tasks.
[Counting method](../workflows.md) distinguishes inventory coverage from verification.

### Where the verdict depends on the boundary

- DeckCraft K1 and K7 retain keyed refresh only for the offered chart and range types.
  Changing a workbook row between preview and apply must expire both. K6 retains local
  reinsertion, with no recovery of editable graph data from a flattened picture. K3–5
  and K9 require external services or participant input. K8 has no qualified general
  deck model. A prepared poll, local library or layout template cannot stand in for those.
- PdfCraft P1–2 stop at supported print facts and native structure operations. A
  tagged table with a missing header association cannot pass on reading order alone.
  P3–4 require release verification and aligned text respectively. P5 must refuse an
  ambiguous viewport scale. P6 cannot resume a batch without the admitted user run.
  P7 keeps trust and signing native. P8 produces output without an editable imposed document.
- For MailCraft M1–6 distinguish a local result from the defining outward action.
  A CRM preview, busy interval, personalized draft, warning, appointment and local
  summary confer no logging, booking, delivery, key service, meeting creation or hosted
  triage. Only M3's study counted local personalization as an independent partial result.
- NoteCraft N1 and N3 can present indexed rows but cannot mount a live inline query.
  N2 cannot execute arbitrary scripts. N4 and N6 lack a replacement editor for a page.
  N7 cannot run repository operations. N9 and N10 stop at local input and qualified
  models. N5 and N8 depend on the new guarded operations. Without them, duplicate
  creation and lost review history break the earlier buildable verdicts.
- For DesignCraft keep the [pass 10 findings](design-contract.md#designcraft-products).
  D1–2, D7, D9–10 retain bounded local data routes. D4–6 still lose equation, index
  or scripting behavior. D3, D8 and D11 need independent output checks even when
  template, links and structure validate. D12 still requires the editorial service.

## Pinned source checks

Use the [full study commits](../../apps/provenance.md#revision-ledger) and
[DesignCraft snapshot](../../apps/designcraft.md#1-snapshot). Inspect with
`git --no-lazy-fetch show <pin>:<path>`. Paths below start at `crates/` with
`E/` for `engine/src/` and `U/` for `ui-egui/src/`. Facts in this section describe
the pinned sources. The proposed API 4 changes appear in the linked host chapters.

### Display and storage

- **DeckCraft `720c81d951b5`.** `U/panels.rs:113–122,149–156` routes the task pane
  separately from notes. `U/presenter.rs:43–72,95–127` mixes rich notes with current,
  next and grid pictures and caches acknowledged images. A missing image in a delta can
  mean unchanged. `model/src/anim.rs:293–327` includes paragraph targeting, sound,
  repeat and trigger. `E/cmd/reuse.rs:441–451` retains an unmapped numeric target or
  trigger during slide copy. For K2 give a different shape the same local number.
  An incomplete source map must leave all builds untouched.
- **Deck container.** `format/src/lib.rs:31–41,74–80` separates chart parts and uses the
  shared package. At locked craft-libs `c7f3ca30aba6`, `deckcraft-format/src/lib.rs:29–34,142,166–176`
  writes version 1 and requires the named manifest and format string. The read path calls
  `manifest.rs:29–42` to decode and potentially repair numbers before checking the format.
  No upper version rejection was found there. This is why D147 omits the old manifest member
  in a new container. Prove refusal through every recovery and fallback route.
- **MailCraft UI `14cad0f656b3`.** `U/compose/editor.rs:1332–1358` processes IME
  preedit and commit. Test a compose switch during preedit. The old line 866 was not the
  runtime guard. Use the domain revision below for storage and sync evidence.
- **NoteCraft `ca0ba582abab`.** `model/src/anchors.rs:53–78,103–114` folds case
  and whitespace, picks the nearest equal fingerprint and can fall back to the old position.
  `store/src/paragraphs.rs:84–109` can write an ID during resolution. A read projection
  cannot use that mutation. `store/src/coordination.rs:11–65` separates notebook and
  page locks in process, uses size and modification time and excludes ink from
  `same_page`. `store/src/page.rs:1077–1089,1122–1128` checks the expected body and
  can trim leading newlines. `ink/src/lib.rs:41–45,168–187` lacks durable timed stroke
  identities. `U/inkpad.rs:465–479` records settled strokes in a separate undo history.
  A body-only commit cannot stand for coordinated text, markup, anchor and ink edits.
- **Craft Anything `46ed8278a5bf`.** `E/workspace.rs:101,1256–1287,1333–1360`
  uses v10, locks a manifest save and checks newer data. These checks do not demonstrate
  same-version unknown-field retention or many-file rollback. `U/workbench.rs:651–693`
  renders a result string. A displayed line number is insufficient to edit a source file.

### Publication and observation

- **DesignCraft `3352c3c78dcb`.** `pdf/src/export/booklet.rs:62–71,103–104,135–165,181`
  pairs full-document indices, leaves form fields out, uses largest-page dimensions and
  reports output sides as pages. `E/cmd/export/formats.rs:5–24` names the count sheets
  and can write a path. Compare the ordinary effect path at `E/cmd/export/pdf.rs:232–244`
  and prior outputs retained by `E/cmd/export_batch.rs:399–413,443–461`.
- **PdfCraft `4ba163843b92`.** `print/src/sheets.rs:343–379` fits the selected sequence
  into two cells, applies binding and creep and omits blank placements. Positions survive
  in the full layout. The compact list in `print/src/imposition.rs:496–498` loses that
  distinction. Lines 19–35, 244–248 and 262–278 can omit a failed content stream or
  an annotation without usable geometry. Lines 400–430 and 473–493 rebuild from settings,
  handle an inverse transform and drop encryption. Propagate each required omission and
  invalid inverse as a hard failure for approved sheet output. Test a protected source
  that allows physical print but disallows clear file release.
- **PdfCraft saving.** `E/session/save.rs:14–103` separates incremental save from full
  rewrite, refuses signed full output on that path, checks reopening and page count and
  handles renumbering and transient password values. `E/ocr.rs:1012–1062` checks a
  document guard and applies text by page index. `redact/src/verify/mod.rs:25–58,134,188–198`
  distinguishes raw-only evidence and limits some short searches. Its pass predicate
  does not require every image to have decoded coverage. Test a short word in a scan
  and require independent evidence for that representation or refuse sanitized release.
- **MailCraft domain `81be7e70b928`.** `E/cmd/mail.rs:286–332` can mark displayed mail
  read immediately or later. `E/send_warnings.rs:46–96` checks Bcc and can expose
  recipient information through a warning. `model/src/sync/place.rs:89–111` includes
  body, category, read state and attachments. `E/cmd/graph_drafts.rs:18–43,70–103`
  skips local-only drafts on this route and constructs changes including recipients.
  `E/undo.rs:545,588–594` handles queues. Compare actual planned payloads, even when
  the outbox stays empty. `E/store.rs:1782–1791,1997–2008` and `E/store_index.rs:52–62,432–436`
  distinguish legacy upgrade, split storage and index versions. Gate before automatic writes.
- **Craft Anything.** Under `ai/src/rebuild/`, `kinds/plugin_check.rs:53–61,67–115`
  reports an execution error as passed and builds inputs including the request and file
  metadata. Some read failures skip input without marking truncation. `kinds/mod.rs:274–279,295–328`
  derives rule identity and filters applicable checks. `kept_check.rs:20–36,54–88`
  restores nonempty all-passed rounds, renumbers hits and can key results to a scan after
  evaluation. `E/workspace/progress.rs:175–188,214–228` stamps reference and capture trees
  using metadata. Change a capture while retaining its name, length and timestamp.
  An old success cannot establish the new observation.

### UI and revision boundaries

Read the app lockfiles, including both MailCraft pins. These pairs are craft-libs and
egui commit prefixes. DeckCraft uses `c7f3ca30aba6 / 07c20531f897`, DesignCraft
`586aec6c0f36 / 6efc317490d9`, Craft Anything `763a806e44bc / 399fc6e0ea65`
and PdfCraft `9888a585552d / f5025284445e`. In the first three library trees,
`ui-panels/src/docking/panels.rs` defines `DockPanels` at lines 70, 74 and 70
respectively. DeckCraft instead uses `PaneContent` and `PaneArea` from
`ui-patterns/src/patterns/dock/panes.rs:244,662`. PdfCraft's
`U/panels/side_panels.rs:675–685` disables native windows and creates a rail.
Its locked shared `area.rs` and `panels.rs` blobs were unavailable in this pass.
[Pass 22](../../research/delivery-review.md#recovering-the-locked-ui-files) recovered both.
Test that measuring a group cannot dispatch an action.
MailCraft and NoteCraft lock registry egui 0.37.0 without Craft UI. Check their
window patches and NoteCraft's vendored accessibility, framework and paint changes
before binding. A shared version number cannot establish renderer type identity.
Use the [trusted review](../../ui.md#10-consent-sheets-and-trusted-ui) from L0.
Withhold the offer until the application proves that route.

The sibling checkouts moved since the first source audit. At local PdfCraft
`f9578e1e83fc` the six cited PdfCraft files above match the study. At MailCraft
`5f54c234fceb`, the cited store and undo files changed, while the checked editor,
selection, draft, warning, placement and index files match their respective pins.
At NoteCraft `993260b0fd8b` the checked coordination, page, paragraph and anchor
files match but `U/app.rs` changed. The other three app snapshots match local HEAD.
This comparison covers selected files only. No dependency resolution or build ran.

## Public behavior sampled

Checked these user guides and the EditorConfig specification on 12 December 2026 UTC.
Each link supports only the behavior in its row. Earlier product claims outside these
samples remain at their prior evidence level. The right column states proposed tests.

| Study or inventory | User-visible behavior | Distinguishing test |
|---|---|---|
| K2 | [BrightSlide Help, My Animations](https://www.brightcarbon.com/brightslide/help/) includes saving custom sequences with timing and settings and applying them to objects. | Capture two ordered builds, close the source, then reopen the library in another deck. Applying an existing fragment alone fails. |
| K4, K9, DK085 | [PowerPoint speaker notes](https://support.microsoft.com/en-us/powerpoint/training/add-speaker-notes-to-your-slides) distinguishes presenter notes from projected slides. | Check a note canary after blank, reconnect and a repeated slide. This does not establish audience collection or show editing. |
| D3, P8 | [InDesign imposition](https://helpx.adobe.com/indesign/desktop/print/print-booklets/impose-documents-for-booklet-printing.html) keeps document order while arranging print spreads. [Acrobat booklet printing](https://helpx.adobe.com/sg/acrobat/desktop/print-documents/booklets-posters-banners/print-booklets.html) exposes side choices and binding. | Check front-only, back-only and both from one plan, then verify the source stayed unchanged. Neither manual qualifies the studied third-party tools. |
| D8, P1 | [Print-ready PDF preparation](https://helpx.adobe.com/indesign/desktop/print/print-production-and-file-creation/produce-print-ready-pdf-files.html) checks links, fonts, color, bleed and preflight. | Replace a linked picture after preview. Expire the plan before publication. A green source preflight alone cannot certify final bytes. |
| PD001 | [Acrobat bookmarks](https://helpx.adobe.com/acrobat/desktop/view-and-navigate-pdfs/navigate-with-thumbnails-bookmarks-and-articles/page-thumbnails-bookmarks-pdfs.html) have destinations and may represent actions. | Import only admitted internal destinations. Reorder the last page during review. No partial outline or foreign action. |
| P3, P7 | [Hidden content](https://helpx.adobe.com/acrobat/desktop/protect-documents/redact-pdfs/sanitize.html) can include comments, metadata and layers. [Signed document limitations](https://helpx.adobe.com/acrobat/desktop/e-sign-documents/learn-about-signatures/signed-pdf-limitations.html) include locking. | Retain a restricted original exactly. Reopen the separate derivative without the sidecar. Reject incomplete removal. |
| P4, PD099 | [Recognition correction](https://helpx.adobe.com/acrobat/desktop/create-documents/scan-documents-to-pdfs/fix-scanned-text.html) pairs suspect words with the scanned image for correction. | Replace one word in native review. Preserve the scan. Reject a substituted raster, reordered results or stale destination. |
| M1, MA001 | [HubSpot Outlook logging](https://knowledge.hubspot.com/connected-email/track-and-log-emails-with-the-hubspot-sales-office-365-add-in) associates mail with chosen records. | A selected sender match against picked contacts cannot write to the CRM. No logging, tracking or attachment delivery. |
| M3, MA015 | [Mailmeteor preview](https://mailmeteor.com/docs/campaigns/preview) shows substitutions for individual recipients. | Two identical names with different addresses must produce separate local drafts. Swap keys between preview and approval. No draft may land. |
| N5, N8 | [Daily notes](https://obsidian.md/help/plugins/daily-notes) supports date-based opening or creation, location and template. [Reviewing cards](https://stephenmwangi.com/obsidian-spaced-repetition/flashcards/reviewing/) distinguishes new and due cards from cramming. | Race a date choice in two panels. Move a card and duplicate the same prompt. Keep the original schedule only on the moved occurrence. |
| N9, NC031 | [Clipper Interpreter](https://obsidian.md/help/web-clipper/interpreter) uses a configured model provider. | A saved capture imports as inert content. Provider configuration and browser capture stay outside the importer. |

## Project tools

Craft Anything has no independent product set in the 332. These two additional comparisons
test different authority boundaries using existing inventory IDs. Both have **loss** for
the stated scope. Keep them separate from the suite grades.

**CA001, inherited formatting.** The [EditorConfig specification, file processing](https://spec.editorconfig.org/)
looks up settings from the file's directory through ancestors until a root declaration or
the filesystem root. A closer matching rule can override a parent. Start with an approved
root setting LF, a nested rule setting CRLF and a Unicode text file in the nested directory.
Use a `doc.checker` with `workspace@1`, scoped read and propose. Resolve each admitted
rule in source order, expose its provenance and show a diff keyed to the frozen member.
A separate Command needs its own workspace and exact file grants. Stage a single replacement
at the original digest. Change the ancestor or add a nearer settings file after preview.
Reject the patch. If the allowed subtree ends before a known search boundary, report
incomplete coverage without naming the unseen parent. No implicit parent read. Reopen
plain text without the entry. Restoring it is a fresh file action.

**CA100, local action composition.** [Apple's action connections](https://support.apple.com/guide/shortcuts/action-connections-apda850ab0e1/ios)
describe how output becomes input and how to inspect the supported types. Choose a local
list, sort by a selected key, then format the sorted rows as a table. Check the intermediate
order and cancel before creating a file. `asset.macro` can carry ordered steps. Each
`command` rechecks its own resolved effects. The missing piece is a typed, bounded result
port with a preview of the exact retained value and source restrictions on the next step.
A recorded answer or a saved handle cannot supply it. Reject a wrong type or additional
scope without running the consumer. The task needs no OS automation. A successful direct
two-step command would still leave the general authoring workflow incomplete.

## Booklet and scan

Use one six-occurrence selection and pad to eight. For left binding expect two physical
sheets and four sides in this order.

| Sheet | Front left, right | Back left, right |
|---|---|---|
| Outer | blank, 1 | 2, blank |
| Inner | 6, 3 | 4, 5 |

Swap the slots on each face for right binding. Repeat with one intentionally empty source
page and two occurrences of the same source, then select only backs. Check bleed, origin,
mixed rotation, creep, marks and ink independently of pairing. Make one link or layer
stale and reject the result before publishing. A file receipt never proves printer output.
For the paired scan fixture use an asymmetric crop, rotate by a quarter turn, correct
one uncertain word and reorder two equal-sized pages before adoption. Demand exact target
and coverage on retry. Saved quads must survive reopening without a package.

## Bounded calculations

The following are finite in-memory calculations on the design and formulas transcribed
from the pinned source. They did not call an adapter, touch a mailbox or operate on a PDF.
The controls below are simplified counterexamples, not measurements of the current apps.

| Question | Enumeration and result |
|---|---|
| Do the two saddle formulas agree? | For 1–256 selections of increasing length, compare DesignCraft's alternating side index with PdfCraft's outer and inner pairs before removing blanks. All 33,280 slots agree, including 384 blanks. Exactly 382 sides have one blank, so the nonblank list alone cannot distinguish mirrored placement there. Reconstruct source order for both bindings and three face subsets, 1,536 cases. |
| Is the scan orientation reversible? | Local crop sizes 7×13, 12×5 and 8×8, origin (5, 7), all half-unit points including edges, scales 1, 1.5, 2 and 4 and four quarter turns. Forward rotation then scale and the corresponding inverse recovered 15,504 source points exactly. No font or OCR result is implied. |
| Is a projected reply still current? | Vary two values each for audience, mount, show, visit, reveal, visibility epoch and grant epoch on issue and return. Require equality, public audience and three conditions together, visible target, valid baseline and live binding. Of 131,072 combinations 64 qualify. Separately permute issue, reply, retry, blank, revisit and reveal with issue before reply before retry and blank before revisit. Of 42 orders with visible issue, 20 admit one reply. None commit twice. |
| Can a hidden recipient change guest data? | Cross four visible body versions, four visible recipient sets and four hidden variants. Compare all ordered pairs with identical visible fields. Of 256 pairs, 192 need different native envelope checks while retaining identical projected values. Still compare actual invalidations, counts and diagnostics in the host. |
| Can a third version be lost? | Permute two reads and their corresponding later conditional writes, an external body replacement, an ink change and relock. In 1,260 orders a complete generation check preserved every outside replacement and admitted at most one original writer. A control advancing its counter only on local writes lost 140 replacements. |
| Does interrupted recovery converge? | For five members independently old, new, foreign or unprovable and two durable decisions, apply the recorded direction twice to known versions only. All 2,048 cases were idempotent. 1,984 contained a foreign or unprovable member and require conflict handling. The model says nothing about filesystem atomicity. |
| Can a partial round pass? | Four required rules each absent, passed, failed, execution error, incomplete or canceled. Vary equality on roster, executable, settings, source, observation, modality, scope and authority. Only one of 331,776 cases qualifies. Even with all eight stamps equal, a control dropping absent rules and treating execution errors as passes accepted 80 nonempty combinations. |

During implementation test the actual guest boundary, command generation and refusal,
trusted UI and accessibility, cold reopen, undo, revocation, crash recovery and output
comparison on each pinned host. Recheck real dependency trees first. No arithmetic here
qualifies a renderer, storage engine, synchronization path or public API.
