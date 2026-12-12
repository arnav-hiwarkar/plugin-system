# Check of office-notes.md

12 December 2026 · Independent check of [office-notes.md](../office-notes.md) · Read-only, nothing built or run

## 1 Verdict on the research file

1. Trust the structure. The 36 teardowns, the 5/19/12 verdict count and the 500-row inventory are exact: §4 lists
   476 unique rows, none duplicated, none overlapping the 24 teardown rows, none missing (checked by script).
2. Trust the citations as pointers. All 50 cited chapter anchors resolve. No citation is wrong; five are weak and
   two gaps miss a section that already covers part of the need.
3. Trust most product facts. Of 22 claims checked, none was wrong, one was unsupported by the cited vendor page,
   one was outdated and one was incomplete.
4. Read the build sheets with care. Five sheets declare more authority than the kind needs, so a plugin built from
   them would ask for edit or file rights the contract never requires (§3.3).
5. Six verdicts change. One moves to Blocked, two move from Blocked to a named loss and three move from
   Buildable to a named loss. The corrected check totals are 2 / 23 / 11.
6. G-OFN-02 is real but misframed: the design already promises `table.fork`; the gap is a missing contract, not a
   missing idea. It also needs batching, because the job call budget cannot carry one host call per trial.
7. G-OFN-05 is overstated: a plugin can keep its own notebook index through the document watch. Only an inline,
   live query element is missing.
8. G-OFN-13 mixes two things: browser capture is outside the system, and service upload is a broker size limit.
9. The researcher's chapter mismatches hold, except the H33 item, which is stale research input, not a chapter.
10. Use the file as a map of needs; use §5 below as the gap list.

## 2 Product facts checked

Each row was checked on 12 December 2026 against the vendor page or the best public primary source found. "File"
gives the section of office-notes.md. Sources are numbered in §7.

| # | Claim in the file | File | Verdict | Note | Source |
|---|---|---|---|---|---|
| F1 | Grammarly needs internet for its branded checker | W1 | Confirmed | Support page calls it an online application that needs a stable connection | [1] |
| F2 | The Word-specific Grammarly add-in is retiring; the desktop app replaces it | W1, §2 | Confirmed | Grammarly for Windows supports Office 2016+ on Windows 10/11; the Mac Word add-in is discontinued separately | [2] |
| F3 | Payload and batching cadence are unpublished | W1 | Incomplete | Payload is unpublished, but the transport is documented: checking runs over WebSocket endpoints such as `wss://capi.grammarly.com/fpws`. This is a persistent stream, which matters for G-OFN-03 | [3] |
| F4 | LanguageTool documents a separately installed local server used by the browser integration | W2 | Confirmed | Default `localhost:8081`, plain HTTP, `--allow-origin` for the browser add-on. No pairing or peer authentication is documented | [4] |
| F5 | Unlinking Zotero citations leaves formatted text; lost fields cannot be found from text | W3 | Confirmed | Zotero also documents that opening a Word document in another editor (Google Docs) breaks the fields, which supports G-OFN-04 | [5] |
| F6 | Mendeley Cite needs connectivity, including first sign-in; the answer dates from 2021 | W4 | Outdated | A newer Elsevier guide says Cite needs a connection to launch and load the library each session; offline use lasts only until the document closes | [6], [7] |
| F7 | MathType for Microsoft 365 has documented service activation that needs connectivity | W5 | Unsupported | The Wiris activation page describes product key and Microsoft-account activation but does not state a network need. The conclusion still holds for a stronger reason: it is an Office web add-in (F24) | [8] |
| F8 | Solver offers Simplex LP, GRG Nonlinear and Evolutionary, up to 200 variable cells | G3 | Confirmed | Microsoft states the 200-cell limit; a 100-constraint limit appears only in third-party pages | [9] |
| F9 | @RISK reproducibility needs seed, sampling algorithm and model snapshot | G5 | Confirmed | Also: per-distribution `RiskSeed` overrides the initial seed, and Excel `RAND` stays non-reproducible. One seed per recalculation does not model this | [10], [11] |
| F10 | BDP is a data point, BDH history, BDS bulk data | G6 | Confirmed (secondary) | University guides only; the vendor's own reference is inside the Terminal | [12] |
| F11 | Power Query privacy levels govern combination; folding can send values from one source to another | G7 | Confirmed | A Private source cannot fold into any other source; "Fast Combine" ignores levels | [13], [14] |
| F12 | PyXLL async finishes once; RTD publishes values independently of recalculation | G10 | Confirmed | Since 5.9 an async result may land in the next calculation phase | [15], [16] |
| F13 | HubSpot open tracking relies on the recipient loading a remote image; logging is separate | M1 | Confirmed | A one-pixel image is inserted after send; logged mail carries no open data. The desktop add-in is in maintenance mode | [17], [18] |
| F14 | DeepL whole-file translation submits document bytes; sign-in and plan affect paths | W8 | Confirmed | File translation through the Word add-in consumes the account's monthly file quota | [19] |
| F15 | Virtru documents an Outlook variant with client-side encryption disabled | M4 | Confirmed | Admin-only and org-wide; encryption moves to the Virtru Gateway, so the message leaves the client before it is encrypted | [20] |
| F16 | Web Clipper Interpreter sends context (default full HTML) and all prompts in one call per action | N9 | Confirmed | Local models through Ollama keep it on the device | [21] |
| F17 | Templater user functions include JavaScript and system commands | N2 | Confirmed | System commands are off by default, with a 5 s default timeout and a warning about untrusted sources. Desktop-only status not confirmed | [22] |
| F18 | Directory downloads: Templater 6.3 M, Dataview 5.4 M, Tasks 4.7 M | §2 | Confirmed | Read from the directory's stats file: 6,383,687 · 5,489,529 · 4,766,636. Excalidraw has 9,345,216, more than any of the three, so "user reports also mention Excalidraw" understates it | [23] |
| F19 | The Kanban plugin has an archived maintainer history | N4, §2 | Confirmed | The plugin moved to the community archive, which seeks new maintainers | [24], [25] |
| F20 | Copilot inbox prioritization evaluates eligible incoming mail as it arrives | M6 | Confirmed | Only mail received after the user turns it on; uses participants, job titles and content | [26] |
| F21 | Obsidian Copilot can send indexed chunks to a hosted embedding provider; local models are possible | N10 | Confirmed (project README) | Vault QA keeps the vector index local; embeddings come from OpenAI or Ollama by setting | [27] |
| F22 | Kutools activation, update and AI payloads are unverified | G1 | Confirmed as stated | The vendor advertises 300+ tools and AI features, so an egress path exists; its payload stays unverified | [28] |

Facts added by this check, used below:

| # | Fact | Why it matters | Source |
|---|---|---|---|
| F23 | Obsidian Git runs the installed `git` binary on desktop and isomorphic-git on mobile | Confirms N7 needs a host service or a subprocess; neither is a guest right | [29] |
| F24 | Office web add-ins are web pages served from the vendor's HTTPS origin, with a declared document permission level (`ReadDocument`, `ReadWriteDocument`) | For W2, W4, W5, W8, M1–M5 the add-in's own script decides what leaves the machine, bounded only by that level. Our broker builds the payload itself. "Exactly what data leaves" is therefore unknowable from vendor docs and the file is right to mark it unverified | [30] |
| F25 | Frontline's Polymorphic Spreadsheet Interpreter evaluates Excel models without Excel's recalculator; the vendor notes values may differ from Excel's | A precedent for rescuing G3/G5 with a guest formula evaluator (§4) | [31] |

Not checked: Litera, HotDocs, think-cell, PerfectXL, XLSTAT, Calendly, Zoom, Mailmeteor, Docusign, Copilot in Word,
Dataview, Tasks, Calendar, Spaced Repetition and Excalidraw facts. Treat them as the researcher left them.

**Which products cannot work without the network, and what leaves.** From the facts above:

| Product | Works offline? | What leaves, per primary sources |
|---|---|---|
| Grammarly (W1) | No | Editable text over a persistent WebSocket; payload unpublished |
| Mendeley Cite (W4) | No: needs a connection at each launch | Library metadata loads down; document metadata sent is unpublished |
| DeepL (W8) | No | Selected text per request; whole document bytes for file translation |
| Copilot in Word and Outlook (W10, M6) | No | Prompt plus grounding; for prioritization, each new message's content |
| HubSpot, Calendly, Zoom, Mailmeteor, Virtru (M1–M5) | No for their service steps | Recipients, subject and body for logging; calendar intervals; campaign payloads; in Gateway mode Virtru receives unencrypted mail |
| Bloomberg (G6) | No for new data | Tickers, fields, dates and overrides, which can reveal holdings |
| Office web add-ins in general (F24) | No: the add-in page itself loads from the vendor | Whatever the add-in script reads within its declared document permission |
| LanguageTool local server, Zotero, Obsidian plugins, Solver, @RISK, XLSTAT, Kutools core | Yes for the local paths | Nothing inherent; optional sync, AI or licence traffic unverified |

## 3 Design citations checked

### 3.1 "Our design provides this" claims

C = confirmed as a contract, W = only mentions it, M = missed a section that provides it. No citation was wrong.

| # | File claim | Cited section | Verdict | Evidence (chapter:line) |
|---|---|---|---|---|
| D1 | Checker fixes are proposals the host applies after rechecking evidence | Document API §6 | C | document-api.md:589–606, kinds.md:1003–1006 (D30) |
| D2 | Checker scope beyond the paragraph needs a whole-document grant | Kinds §2.6 | C | kinds.md:1007–1008 "only with `workspace@1` or a whole-document scope" |
| D3 | 150 ms debounce and 50 ms foreground cap | WordCraft §4 | C | wordcraft.md:217, :223. Note kinds.md:211 sets K at ≤ 20 ms per paragraph call; WordCraft says the stricter ceiling prevails |
| D4 | Inline completion has a 150 ms first-token ceiling | Kinds §2.6 | C | kinds.md:1055 |
| D5 | Network requests fail before lookup in core | Permissions §9 | C | permissions.md:833–836 |
| D6 | Broker caps requests at 256 KiB and replies at 2 MiB | Permissions §9 | C | permissions.md:882–883 |
| D7 | Every request, including a lookup, needs a one-use review | Permissions §9 | C | permissions.md:852–853 |
| D8 | Possible delivery is receipted and reconciled | Permissions §9 | C | permissions.md:879, :886–887 |
| D9 | Credentials stay with the host | Permissions §9 | C | permissions.md:891–899 |
| D10 | A local server needs a separate `local-service` approval | Permissions §§2, 9 | W | permissions.md:913–921: an unpaired service is refused and "loopback does not authenticate the peer". LanguageTool (F4) and similar local servers document no pairing, so approval alone cannot reach them |
| D11 | Citations are `element.field` clusters refreshed by the host | Kinds §§2.6, 2.12 | C | kinds.md:1105–1123, :1709–1727 |
| D12 | Citation fallback keeps saved text and blocks refresh without a source | Persistence §4 | C | persistence.md:528, :550 |
| D13 | Imported ADDIN fields stay inert; conversion is explicit | WordCraft §4 | C | wordcraft.md:356–359 |
| D14 | Inline math uses `baseline@1` | Kinds §3.2 | C | kinds.md:1879 |
| D15 | Host fonts and outline renditions support math layout | Compute §9 | W | compute.md:1004 `shape` pins fonts and returns advances; nothing provides math layout (stretchy operators, a math constants table) |
| D16 | Whole-document contract checks and anchored findings | Kinds §2.6, Document API §7.5 | C | kinds.md:1066–1071, document-api.md:761–820 |
| D17 | Templates and staged output publication | Kinds §§2.10, 2.13, Document API §5 | C | kinds.md:1526–1530, :1786; document-api.md:532–538 (D26) |
| D18 | Range commands with a cancellable preview | Kinds §2.7, §3.2 | C | kinds.md:1870 `preview@1` |
| D19 | Typed cell values, spill claims and pure functions | Document API §7.6 | C | document-api.md:821–858 |
| D20 | Volatile calls get recalc instant and seed as inputs | Kinds §2.4, GridCraft §4 | C | kinds.md:831–832; gridcraft.md:191–193 |
| D21 | `async@1` completes once and drops retired generations | Kinds §2.4, GridCraft §4 | C | kinds.md:843; gridcraft.md:200–203 |
| D22 | Streams are not offered; a native stream needs new broker semantics | GridCraft §4 | C | gridcraft.md:208–216 |
| D23 | Private trial seam for Solver | GridCraft §4 | W | gridcraft.md:232–236 names an app seam (`Trial::new`) and says what to expose, but gives no guest operation, quotas or close semantics |
| D24 | `table.fork` exists as a name | Kinds §3.2 | W | kinds.md:1898 lists it as a Document API feature; document-api.md has no such operation; kinds.md:2031 still marks K80 "Covered" |
| D25 | Connector snapshots, row keys and atomic load | Kinds §2.6 | C | kinds.md:1143–1162 |
| D26 | Charts keep series identity, editable marks and last-good data | Kinds §2.12 | C | kinds.md:1747–1769 |
| D27 | One-shot typed transfer between apps | Document API §11, Permissions §2 | C | document-api.md:1239–1244; permissions.md:202–212 |
| D28 | Formula audit as `doc.checker` with withheld edges | GridCraft §4 | C | gridcraft.md:238–242 |
| D29 | MailCraft offers no tracking pixels | MailCraft §3 | C | mailcraft.md:54, :220 |
| D30 | A check before Send is advisory with no confirmation route | Kinds §2.11 | C | kinds.md:1618–1622 (D19) |
| D31 | Notebook live queries need a host index (G-OFN-05) | NoteCraft §§2–4 | M | document-api.md:403–457: a `Watch` subscription with initial projection and coalesced invalidations, plus whole-notebook `document.read` (notecraft.md:100 "no whole-notebook proofing unless explicitly granted") lets a plugin keep its own index for a panel |
| D32 | Scripts run in a post-core interpreter | Kinds §3.2, O4 | W | kinds.md:1874: `scripts@1` applies to `command`, `note.effect`, `hook.event`, first hosts GC, CA, CC, SC, LP. NoteCraft is not a host and does not list it (notecraft.md:28–56) |
| D33 | Workbook structure operations are missing (G-OFN-15) | Document API §7.6 | M | gridcraft.md:99–103 already lists typed insert/delete rows and columns, sort, filter, names, validation and comments; only the Rust surface in document-api.md:836–842 lacks them, and sheet create/rename/reorder are absent from both |
| D34 | Web clip import of picked sanitized HTML | NoteCraft §4 | C | notecraft.md:138–142 |
| D35 | Local inference supports a narrow model set | Compute §9 | C | compute.md:1020–1022: Conv, Add, Mul, Relu, Clip, Concat, Reshape, Transpose, MaxPool, MatMul, Resize; no Softmax, normalization, Gather or decode loop |
| D36 | Folder grants and picked files | Permissions §§2, 6 | C | permissions.md:163–170: a folder grant states list, read or create. There is no overwrite, which the file does not mention but which decides N7 |

Totals: 36 citations checked. 27 confirmed, 5 weak (D10, D15, D23, D24, D32), 2 missed (D31, D33), 0 wrong.
Two more counted as confirmed carry notes (D3, D36).

### 3.2 Gap citations

| Gap | Cited sections | Verdict |
|---|---|---|
| G-OFN-01 | Permissions §§4, 8–9 | Confirmed: designed in full, refused until the post-core phase |
| G-OFN-02 | Document API §7.6, GridCraft §4 | Confirmed absent from §7.6; promised by kinds §3.2 and §5 (D24) |
| G-OFN-03 | Permissions §9, O1 | Confirmed: "A service that requires silent continuous transmission has no binding" (wordcraft.md:678–679) |
| G-OFN-04 | Document API §7.5, Persistence §§4, 11, 14 | Confirmed; WordCraft §4 already sets the inert-retention rule, so the gap is conversion and round-trip proof |
| G-OFN-05 | NoteCraft §§3–4, Document API §§3–4 | Missed (D31): the cited §4 provides the watch; the gap shrinks |
| G-OFN-06 | GridCraft §4, Permissions §9 | Confirmed (D22) |
| G-OFN-07 | MailCraft §§3–4, Permissions §8 | Confirmed |
| G-OFN-08 | Kinds §3.2, O4 | Confirmed, with D32's host mismatch |
| G-OFN-09 | Document API §11, Persistence §13, NoteCraft §4 | Confirmed; see contradiction X3 |
| G-OFN-10 | GridCraft §4, Permissions §9 | Confirmed |
| G-OFN-11 | Compute §9, UI §11, Persistence §4 | Confirmed (D15); requirements.md:1334 records package fonts as refused |
| G-OFN-12 | Kinds §§2.7, 2.13, WordCraft §4 | Confirmed: `asset.template` slots are "text, colour, media, choice" only (kinds.md:1786) |
| G-OFN-13 | Permissions §§6, 9, Document API §10 | Partly confirmed: the 256 KiB cap (D6) blocks document upload; browser capture is not a design gap (§5) |
| G-OFN-14 | Compute §9, Permissions §2 | Confirmed (D35) |
| G-OFN-15 | Document API §7.6, GridCraft §§3–4 | Missed (D33): partly covered by GridCraft §3 |
| G-OFN-16 | Permissions §9 | Confirmed, but understated (D10) |

### 3.3 Permissions that must be enforced exactly as declared

These are correctness findings: where a build sheet asks for more than the kind contract needs, the gate would
still enforce what is declared, so the extra grant would be real authority the product does not need.

1. **W3, W4 citation refresh.** The sheets give a refresh/unlink `command@1` `document.read` and `document.edit`.
   The kind says the host writes clusters and "refreshes all of them in one transaction" (kinds.md:1112–1113), and
   `element.field` needs no permission (kinds.md:1721). The `cite.source` entry must hold only `files` (and later
   `network`). A refresh command with `document.edit` would hold write access to all story text. Unlink is a host
   action. Enforce: `cite.source` entries never receive an edit transaction.
2. **N9 importer.** The sheet gives `files` and `document.edit`. `io.importer` needs none: the host passes the
   picked file and the user confirms the staged draft (kinds.md:1177–1178). Enforce: the importer reads only its
   source and returns a draft.
3. **G9, N6 exporters.** The sheets add picked `files` to `io.exporter`. The destination is the host's export pick
   (kinds.md:1206). Enforce: the exporter writes only to `Staged`.
4. **M6 unattended triage.** The sheet uses `doc.checker` or `ui.decorations` with `background`. Neither kind runs
   unattended on arrival. Classifying new mail with no view open is a `hook.event` on item-added with `background`
   and a `document.read` scope (document-api.md:434–435). Enforce: no provider runs because `background` is granted.
5. **N7 Git.** A folder grant allows list, read or create only (permissions.md:167–169). Updating `index` or a ref
   rewrites an existing file, so no guest can commit to a repository even with a folder grant. The sheet reaches
   the right verdict but should state that this is enforced, not merely advised.
6. **W2, W3, N10 local services.** `local-service` refuses an unpaired peer (permissions.md:913–921). LanguageTool's
   server, Zotero's local endpoints and local model servers document no pairing. Enforce the refusal even after the
   user approves; G-OFN-16 must define OS-level peer identity before these can bind.
7. **G6, G10 formulas.** `table.function` holds no permission and gets no service handle (document-api.md:853–856).
   The sheets respect this. A per-cell Bloomberg lookup would need one reviewed broker action per request
   (permissions.md:851–853), so live per-cell refresh is impossible by construction, as the file says.

## 4 Verdicts retested

### 4.1 Buildable and Buildable-with-loss verdicts

| Product | File | Attempt to break | Result |
|---|---|---|---|
| W2 LanguageTool | L | Local server is refused unpaired (D10); hosted is post-core | Holds as L. The vendor owns its rule data and could port it as package resources; the loss is premium and hosted checks |
| W3 Zotero | L | Refresh after a library edit needs a fresh export and pick: a picked file authorizes only captured bytes (permissions.md:167–168) | Holds as L; the loss is larger than stated (no live library) |
| W4 Mendeley Cite | L | The product needs a connection to launch at all (F6); without its cloud library nothing distinctive remains | **Changed to X**, by the file's own W1 rule: branded behaviour that needs the network is blocked; the local path is a generic `cite.source` |
| W5 MathType | L | No math layout service (D15); packages cannot carry fonts | Holds as L |
| W6 Litera | B | Cross-reference checks compare references against computed list labels ("Section 3.2(a)"). WordCraft projects list level and numbering settings (wordcraft.md:121), not the rendered label; Document API §7.5 reads have no label | **Changed to L**: the checker must re-derive Word numbering or lose those checks |
| W7 HotDocs | L | Branching interviews need logic `asset.template` lacks | Holds as L |
| G1 Kutools | L | Sheet create/rename absent (D33) | Holds as L |
| G2 ASAP | L | Same | Holds as L |
| G4 XLSTAT | B | XLSTAT writes reports to a new worksheet by default; no family or app operation creates a sheet (document-api.md:836–842, gridcraft.md:99–103) | **Changed to L**: output only into an existing range |
| G7 Power Query | L | Folder refresh needs a live folder grant that expires with the document | Holds as L |
| G8 think-cell | L | Kinds promises transfer-link refresh that permissions forbid (X3) | Holds as L |
| G9 PerfectXL | L | Withheld edges limit coverage, as stated | Holds as L |
| G10 PyXLL | L | RTD-style pushes have no contract | Holds as L |
| M3 Mailmeteor | L | Drafts only | Holds as L |
| N1 Dataview | L | Panel queries work with a plugin index (D31); inline live blocks do not | Holds as L, with a smaller loss |
| N2 Templater | L | NoteCraft does not offer `scripts@1` (D32) | Holds as L |
| N3 Tasks | L | Stable paragraph anchors exist (notecraft.md:68); a panel query works via the watch | Holds as L |
| N4 Kanban | B | The plugin replaces the note's editor with a board. NoteCraft offers no per-page view slot or `workspace` slot (notecraft.md:28–56); `ui.replace` replaces built-in panels only (permissions.md:226–233) | **Changed to L**: the board is a side panel beside the Markdown |
| N5 Calendar | B | Daily-note settings (folder, format, template) are app settings with no read contract | Could not break it: the plugin can keep its own settings. Holds as B |
| N6 Excalidraw | L | Holds | Holds as L |
| N7 Git | L | Folder grants cannot overwrite (§3.3 item 5) | Holds as L (read-only history only) |
| N8 Spaced Repetition | B | Review state in private settings does not sync with the notebook; writing it into notes needs `document.edit` per review | Could not break it: both routes are offered. Holds as B |
| N9 Web Clipper | L | Holds | Holds as L |
| N10 Copilot | L | Local generation impossible with the op set (D35) | Holds as L, loss is near total for chat |

### 4.2 Blocked verdicts: rescue attempts

| Product | Rescue attempt | Result |
|---|---|---|
| W1 Grammarly | Local rules only; the service is a persistent socket (F3) | Stays X |
| W8 DeepL | Local model impossible with the op set; uploads exceed 256 KiB | Stays X |
| W9 Docusign | Local preparation only | Stays X |
| W10 Copilot in Word | Same as N10 | Stays X |
| G3 Solver | A `job` with whole-model `document.read` can read formula syntax trees and the dependency graph (gridcraft.md:238–239, document-api.md:833) and evaluate the closure with its own interpreter, as Frontline's interpreter does (F25). Trials never touch the document; the accepted values commit as one native edit, and native recalculation then shows the true result | **Rescued to L**: models whose formulas the guest evaluator implements; no other packages' functions; numeric parity risk, checked at accept |
| G5 @RISK | Same evaluator, with seeded sampling inside the job and `random(seed, stream, index)`-style counter streams per distribution (compute.md:1009, :1029–1034) | **Rescued to L**, heavier loss: the product's promise is "any workbook" |
| G6 Bloomberg | Picked licensed snapshot only | Stays X |
| M1 HubSpot, M2 Calendly, M4 Virtru, M5 Zoom, M6 Copilot | No offline core in any of them | Stay X |

Other routes for G3/G5 do not work: a transaction's reads see the original snapshot, not the draft
(document-api.md:507), and `preview` returns a host token the guest cannot read (document-api.md:553–554); a job
has one final transaction (kinds.md:1528); a second open copy gives one write destination per command
(document-api.md:1233–1235). `table.function` alone cannot drive repeated whole-workbook recalculation.

### 4.3 Corrected verdict table

| | File | Corrected |
|---|---:|---:|
| Buildable | 5 | 2 (N5, N8) |
| Buildable with a named loss | 19 | 23 |
| Blocked | 12 | 11 |

The [pass 20 recount](coverage.md#product-join) corrects the earlier 2/22/12 summary.
Only W4 moves to Blocked. The six individual findings stand. These are the original check's
grades. See the [app index](../../apps/README.md#checked-product-workflows) for later changes.

Changes: toward Blocked 1 (W4); from Blocked to Buildable with loss 2 (G3, G5); from Buildable to Buildable with
loss 3 (W6, G4, N4). Six verdicts changed.

§4 inventory rows inherit the same corrections: GC020 and GC022–029 move from X to L under the evaluator rescue,
which also matches GridCraft §8, which already grades GC022, GC026 and GC027 as L2 (gridcraft.md:382–384).

## 5 Gaps: confirmed, corrected, rejected, added

### 5.1 The researcher's gaps

| Gap | Real? | Precise? | Smallest change? | Conflicts | Owner decision |
|---|---|---|---|---|---|
| G-OFN-01 broker | Yes | Yes | It is a phase, not a change: the broker is designed (permissions.md:844–887). Add one item: a staged-artifact upload operation, since 256 KiB rules out document upload | None if it stays post-core (spine rule) | Yes |
| G-OFN-02 trials | Yes | No: misses the call budget. A job has 256 host calls per unit and 4,096 in total (permissions.md:1041, :1050). A @RISK run of 10,000 trials needs batches of trials per call. Also misses per-distribution seeds (F9) | Specify `table.fork` in Document API §7.6 as a job-only, batched operation: inputs matrix in, outputs matrix out, per-trial stream id, closed on job end | None: pure, offline, through the gate | No: kinds already promises it |
| G-OFN-03 live outbound | Yes | Add that the reference product uses a persistent socket (F3); the broker has no stream | Keep off under O1 | Network rule | Yes (O1) |
| G-OFN-04 foreign fields | Yes | Narrow it to explicit conversion of Zotero/Mendeley ADDIN fields and MathType equations, plus round-trip fixtures; retention is already decided (D13) | Persistence §14 and WordCraft format work | "Opening runs nothing": conversion must stay a user action | No |
| G-OFN-05 notebook index | Partly | Overstated (D31) | Restate as: an element whose rendition depends on a host-evaluated query over the notebook, refreshed without a transaction per change | None | No |
| G-OFN-06 subscriptions | Yes | Yes | Keep off under O1 | Network rule | Yes (O1) |
| G-OFN-07 mail send | Yes | Yes | As stated | None if host-owned | Yes |
| G-OFN-08 scripts | Yes | Add that NoteCraft does not host `scripts@1` and no extension covers `job` or element code; JavaScript compatibility is out regardless of O4 | Add NC to `scripts@1` offers when O4 is decided | None: the interpreter is guest code | Yes (O4) |
| G-OFN-09 live links and sync | Yes | Too broad. Fix contradiction X3 first; state the folder-overwrite limit for N7 separately | Split into a cross-app link lease and a host repository service | None | Yes |
| G-OFN-10 databases | Yes | Yes. File databases already work through `files` | Post-core | Network rule | Yes |
| G-OFN-11 math fonts | Yes | Add math layout as a host service, not only fonts | Compute §9 service plus a font asset decision | None | Yes (package fonts were refused) |
| G-OFN-12 template logic | Yes | Yes | An extension on `asset.template` per D4/D31 | None | No |
| G-OFN-13 artifact handoff | Partly | Mixed | Reject the browser part: a browser extension is not a Craft plugin, and a picked capture file already imports (notecraft.md:138–142). Merge the upload part into G-OFN-01 | — | — |
| G-OFN-14 models | Yes | Add the missing ops (D35) and the decode loop | Compute §9 | None | Yes |
| G-OFN-15 workbook structure | Partly | GridCraft §3 already lists most edits (D33); sheet create/rename/reorder are missing in both | Align Document API §7.6 with GridCraft §3 and add sheet operations | None | No |
| G-OFN-16 local services | Yes | Understated: unpaired services are refused, and the reference services cannot pair | Define an OS-authenticated peer check per platform | Network rule (post-core) | Yes |

### 5.2 Gaps the researcher missed

| Id | Gap | Products |
|---|---|---|
| A1 | Text projection lacks computed list and heading labels | W6, cross-reference checkers in WC037–048 |
| A2 | NoteCraft offers no per-page view slot, so a plugin cannot present a note as a board or canvas | N4, N6 |
| A3 | Element rendition cannot depend on a query result (same need as the restated G-OFN-05; merged there) | N1, N3 |
| A4 | Build sheets over-declare authority (§3.3). Whether `craft-ext check` warns when an entry declares more than its kind's listed permissions is not stated in the chapters I read; unverified | W3, W4, N9, G9, N6 |

### 5.3 The gap list I stand behind

| Rank | Id | Statement | Products blocked or reduced | Proposed change | Chapter | Size | Owner |
|---:|---|---|---|---|---|---|---|
| 1 | G-OFN-02 | `table.fork` is promised but has no contract, so workbook trials need a guest evaluator | G3, G5, GC020–029 | Batched job-only fork in Document API §7.6: frozen generation, variables, outputs, per-trial stream ids, quotas, cancel, close | document-api.md §7.6, gridcraft.md §4 | M | No |
| 2 | G-OFN-01 | No guest can reach a service until the broker phase; documents above 256 KiB cannot be sent even then | W1, W4, W8–10, G6–7, M1–6, N7, N9–10 | Ship the designed broker post-core; add a staged-artifact upload operation | permissions.md §9 | L | Yes |
| 3 | G-OFN-04 | Foreign citation and equation fields need explicit conversion and round-trip proof | W3, W4, W5, WC023–036 | Converters for ADDIN citation fields and equations, with fixtures | persistence.md §14, wordcraft.md §4 | L | No |
| 4 | G-OFN-15 | Document API §7.6 lacks the structure edits GridCraft §3 offers, and both lack sheet create/rename/reorder | G1, G2, G4, G9 | Align the surface; add sheet operations | document-api.md §7.6 | M | No |
| 5 | G-OFN-05 | No element can render a live query over the notebook | N1, N3, N8 | Host-evaluated query reference for elements | notecraft.md §4, kinds.md §2.12 | M | No |
| 6 | A1 | No computed list labels in the text projection | W6, WC037–048 | Add a label field to the §7.5 window | document-api.md §7.5 | S | No |
| 7 | A2 | No per-page view slot in NoteCraft | N4, N6 | Offer the `workspace` slot bound to a page | notecraft.md §2 | S | Yes (UX) |
| 8 | G-OFN-07 | Plugin mail workflows cannot reach host-owned send, protection or scheduling | M1–M5 | Reviewed native operations on a frozen draft | mailcraft.md §§3–4 | L | Yes |
| 9 | G-OFN-14 | The inference op set cannot run text models | W1, W8, W10, M6, N10 | Add the ops and a bounded decode loop, or rule text generation out | compute.md §9 | L | Yes |
| 10 | G-OFN-16 | Local services cannot pair, so they are always refused | W2, W3, N10 | OS-authenticated peer identity | permissions.md §9 | M | Yes |
| 11 | G-OFN-08 | No interpreter for user scripts, and NoteCraft does not host `scripts@1` | G10, N1, N2 | Decide O4; add NC to the offer | kinds.md §3.2 | M | Yes (O4) |
| 12 | G-OFN-12 | Templates have no conditions or repeats | W7, N2, WC061–067 | Template-logic extension | kinds.md §2.13 | M | No |
| 13 | G-OFN-09 | No live cross-app link; no guest can update existing files in a folder | G8, N6, N7 | Fix X3, then a link lease; a host repository service | document-api.md §11, permissions.md §6 | L | Yes |
| 14 | G-OFN-03 | No continuous outbound mode | W1, W2, M6 | Stays off under O1 | permissions.md §9 | L | Yes (O1) |
| 15 | G-OFN-06 | No inbound subscriptions | G6, G10 | Stays off under O1 | gridcraft.md §4 | L | Yes (O1) |
| 16 | G-OFN-10 | No server database connectors | G7, GC046–060 | Post-core host database service | gridcraft.md §4 | L | Yes |
| 17 | G-OFN-11 | No math layout service or package fonts | W5 | Host math layout service; font asset decision | compute.md §9 | M | Yes |

Rejected: G-OFN-13 browser capture (outside the system). Merged: G-OFN-13 upload into G-OFN-01; A3 into G-OFN-05.

## 6 Confirmed contradictions between chapters

| # | Files and sections | What each says |
|---|---|---|
| X1 | kinds.md §2.4 vs apps/notecraft.md §2 | Kinds lists "NC tables" as a `table.function` host (kinds.md:828). NoteCraft has "No L1 Processor" and puts formula Processors "outside the offer" (notecraft.md:54–56) |
| X2 | kinds.md §3.2 and §5 vs document-api.md §7.6 | Kinds lists "forked recalculation for `job` in GC (`table.fork`)" as a Document API feature (kinds.md:1898) and marks K80 "Covered" (kinds.md:2031). Document API §7.6 has no fork operation |
| X3 | kinds.md §2.12 vs permissions.md §2 and document-api.md §11 | `element.chart` refreshes "across apps through a `transfer` link" (kinds.md:1758). A transfer is asked "Each transfer", one value, "Consumption is once" (permissions.md:83, :202–212; document-api.md:1239–1244) |
| X4 | kinds.md §§2.7, 3.1, 3.2 vs decisions.md D45 | Kinds makes choice and node the core questions and point and distance the `prompts@1` set (kinds.md:1320–1324, :1823, :1872). D45 adds text and number to core and angle to `prompts@1`. Listed as a pending fix in decisions.md |
| X5 | kinds.md §3.2 vs decisions.md D43 | D43 puts `anim@1` in the extension list; kinds.md has no `anim@1` row. Pending fix |
| X6 | document-api.md §7.6 vs apps/gridcraft.md §3 | GridCraft offers typed delete rows and columns, sort, filter, names, validation and comments (gridcraft.md:99–103); the family's Rust surface offers write, fill, format, insert rows and recalculate only (document-api.md:836–842). May be closed by app commands; not stated |

Tension, not contradiction: kinds.md:211 sets the K budget at ≤ 20 ms per paragraph call; wordcraft.md:223 caps a
foreground proofing call (up to eight windows) at 50 ms and says the stricter ceiling prevails.

Not a contradiction: the file's H33 item. research/requirements.md is pre-design input, not a chapter; kinds §3.2
`baseline@1` supersedes its "not specified" line. The font refusal there (requirements.md:1334) still stands.

## 7 Sources

All read on 12 December 2026. Where only a search summary of the vendor page was available, the row in §2 says
so by its verdict.

1. Grammarly Support, Can I use Grammarly offline? https://support.grammarly.com/hc/en-us/articles/115000091011-Can-I-use-Grammarly-offline
2. Grammarly Support, Grammarly for Microsoft Office retirement and replacement https://support.grammarly.com/hc/en-us/articles/115000090512
3. Grammarly Support, WebSockets Support Q&A for System Administrators https://support.grammarly.com/hc/en-us/articles/115000090311-WebSockets-Support-Q-A-for-System-Administrators
4. LanguageTool, Embedded HTTP Server https://dev.languagetool.org/http-server.html
5. Zotero Documentation, Why isn't Zotero detecting my existing citations? https://www.zotero.org/support/kb/existing_citations_not_detected
6. Mendeley Support Center, Does Mendeley Cite work offline? https://www.elsevier.support/mendeley/answer/does-mendeley-cite-work-offline
7. Mendeley Support Center, How do I migrate from Mendeley Desktop to Mendeley Reference Manager? https://www.elsevier.support/mendeley/news/how-do-i-migrate-from-the-original-mendeley-desktop-to-mendeley-reference-manager
8. Wiris, Activate the MathType add-in for Microsoft 365 https://docs.wiris.com/mathtype-for-microsoft-365/activate-the-mathtype-add-in-for-microsoft-365
9. Microsoft Support, Define and solve a problem by using Solver https://support.microsoft.com/en-us/excel/define-and-solve-a-problem-by-using-solver
10. Lumivero, @RISK Reproducibility https://help.palisade.com/v8/en/@RISK/Simulation-Process/Reproducibility.htm
11. Lumivero, @RISK RiskSeed https://help-risk.lumivero.com/v8/en/@RISK/Function/5-Property/RiskSeed.htm
12. University of Pennsylvania Libraries, Bloomberg Excel add-in guide https://guides.library.upenn.edu/bloomberg/excel
13. Microsoft Learn, Privacy levels (Power Query) https://learn.microsoft.com/en-us/power-query/privacy-levels
14. Microsoft Learn, Query folding https://learn.microsoft.com/en-us/power-query/power-query-folding
15. PyXLL User Guide, Asynchronous Functions https://www.pyxll.com/docs/userguide/udfs/asyncfuncs.html
16. PyXLL User Guide, Real Time Data https://www.pyxll.com/docs/userguide/rtd.html
17. HubSpot Knowledge Base, Track and log emails with the HubSpot Sales Office 365 add-in https://knowledge.hubspot.com/connected-email/track-and-log-emails-with-the-hubspot-sales-office-365-add-in
18. HubSpot Knowledge Base, How HubSpot email open tracking works https://knowledge.hubspot.com/email-tracking/how-hubspot-email-open-tracking-works
19. DeepL Help Center, Get started: DeepL for Microsoft Word https://support.deepl.com/hc/en-us/articles/9851524013468-Get-started-DeepL-for-Microsoft-Word
20. Virtru Support, Disabling client-side scanning and encryption in Virtru for Outlook https://support.virtru.com/hc/en-us/articles/26428470931735
21. Obsidian Help, Interpreter https://obsidian.md/help/web-clipper/interpreter
22. Templater, System Command User Functions https://silentvoid13.github.io/Templater/user-functions/system-user-functions.html
23. Obsidian community plugin stats file https://raw.githubusercontent.com/obsidianmd/obsidian-releases/master/community-plugin-stats.json
24. Obsidian directory, Kanban https://community.obsidian.md/plugins/obsidian-kanban
25. Obsidian directory, Community Archive https://community.obsidian.md/users/community-archive
26. Microsoft Support, Prioritize my inbox https://support.microsoft.com/en-us/outlook/copilot-outlook/prioritize-my-inbox
27. Copilot for Obsidian project README https://github.com/logancyang/obsidian-copilot
28. ExtendOffice, Kutools for Excel https://www.extendoffice.com/product/kutools-for-excel
29. Obsidian directory, Git https://community.obsidian.md/plugins/obsidian-git
30. Microsoft Learn, Requesting permissions for API use in add-ins https://learn.microsoft.com/en-us/office/dev/add-ins/develop/requesting-permissions-for-api-use-in-content-and-task-pane-add-ins
31. Frontline Systems, Polymorphic Spreadsheet Interpreter https://www.solver.com/node/281
