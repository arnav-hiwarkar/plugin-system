# Plugin ecosystem failures · independent check

13 December 2026 · [Study](../ecosystem-failures.md) · [Spine](../../00-spine.md)

This is a check of research, not a plan of record.

I checked all 55 entries against their 59 cited pages. **52 Confirmed, 0 Wrong, 3 Unsupported, 0 Unreachable.**
All 17 grades stand within the stated boundaries. Of the 15 fixes, keep 2, amend 12 and drop 1 as a new rule.
The design is on paper. I ran no host, plugin, sample or benchmark. The tests below are proposed challenges.

## Source checks

Each ID points to the evidence in the linked census section. Confirmed covers the reported event or documented
behavior. Wrong needs a contradiction. Unsupported identifies a material detail missing from those citations.
Unreachable means the cited page could not be read. I recovered OF05 from the public HTML and DO02 from the
indexed copy of the cited PDF, page 11. Counts below describe the source's unit. They supply no failure rates.

### [Audio](../ecosystem-failures.md#audio-hosts)

- AU01 Confirmed. Live can scan unrelated DLLs. Skipping the scan also leaves wanted devices unavailable.
- AU02 Confirmed. Steinberg identifies slow file access even with a cache. It reports no startup distribution.
- AU03 Confirmed. Bitwig separates engine, grouped and individual failure domains. Reload is explicit.
- AU04 Confirmed. Cubase lists unstable binaries and allows the user to make a blocked one available again.
- AU05 Confirmed. Both guides support the buffer tradeoff. The manual covers recording gaps and frozen tracks.
- AU06 Unsupported. CDM reports a server fault, activation and transfer failures and trouble after a resync fix.
  It gives no basis for attributing the fault to a migration. Say “iLok service disruption in June 2013”.
- AU07 Confirmed. Waves reversed the sales change and restored the update route for perpetual owners.
- AU08 Confirmed. Intel VST availability differs from Audio Units under native Live. Rosetta is a separate route.

### [Video and motion](../ecosystem-failures.md#video-and-motion-hosts)

- VI01 Confirmed. Adobe covers launch and project open, disabling all third parties and isolating one provider.
- VI02 Confirmed. Removing a transition or plugin is one diagnostic step among several possible export causes.
- VI03 Confirmed. The fixed scene lacked rendering layers below the adjustment. Fault ownership is unknown.
- VI04 Confirmed. Adobe names both accelerated effects and the panel setting. It identifies no driver defect.
- VI05 Confirmed. Updates addressed reuse of stale cached frames. The report establishes no corrupt saved project.
- VI06 Confirmed. Adobe flags unsupported effects and offers relative cost inspection. Speed depends on the mix.
- VI07 Confirmed. The 2027.1.0 notes name incorrect Tao output through Media Encoder. No root cause is given.
- VI08 Confirmed. Workers need matching dependencies and enough licences. Collecting assets alone is insufficient.
- VI09 Confirmed. Adobe lists intermittent crashes and data loss among compatibility risks. No plugin is named.

### [Image and design](../ecosystem-failures.md#image-and-design-hosts)

- IM01 Confirmed. Adobe distinguishes delays at launch and during editing and tests with optional plugins skipped.
- IM02 Confirmed. Adobe requires Rosetta for CEP panels and suggests compatible replacements.
- IM03 Confirmed. Temporary suppression affects other plugins too. The guide then isolates the suspect.
- IM04 Confirmed. Figma stopped new releases and updates, changed runtimes and found no abuse in its audit.
- IM05 Confirmed. The site in a frame can load resources beyond the domains shown for the plugin itself.
- IM06 Confirmed. Selected data leaves on export. The temporary cache lasts **up to** 24 hours and clears on use.
  Publicly readable images and saved pages have separate lifetimes. The disclosure establishes no misuse.
- IM07 Confirmed. GitHub names an npm dependency and advises removal and key rotation. No editor listing follows.
- IM08 Confirmed. The publisher identifies three bad releases and clean 2.0.8. Bubble users discuss wallet prompts
  and both plugin and HTML references. This evidence concerns the player distributed through npm.

### [Office](../ecosystem-failures.md#office-add-ins-and-macros)

- OF01 Confirmed. Microsoft tests both COM and Excel add-ins among several causes of a blank window.
- OF02 Confirmed. The example records a slow shutdown, automatic disablement and a persistent user override.
- OF03 Confirmed. Microsoft observed deceptive prompts to enable macros and describes the Excel 4.0 default.
- OF04 Confirmed. Internet marking matters on covered Windows apps. Publisher and location trust remain distinct.
- OF05 Confirmed. Microsoft describes pressure to enable downloaded XLLs, default refusal and location exceptions.
- OF06 Confirmed. At five minutes prompt mode offers a choice. Blocking modes require another attempt.
  The guide distinguishes an offline start from switching the client to Work Offline.

### [Code editors](../ecosystem-failures.md#code-editors)

- ED01 Confirmed. The guide profiles extension work and narrows a reproducible slowdown across window reloads.
- ED02 Confirmed. Checkmarx saw six downloads and three installs before removal within four hours of publication.
- ED03 Confirmed. The two listings totaled 17,000 downloads. One sent source, another mined. Both remained
  available on the second registry when reported.
- ED04 Confirmed. The reporter verified removal of 19 extensions with altered bundled dependencies.
- ED05 Confirmed. Two reinstated themes had over nine million combined installs. The publisher was restored too.
- ED06 Confirmed. Eclipse disputed equating 35,800 downloads with users and disputed autonomous spread.
  It reported removals, token changes and closure on 21 October 2025.
- ED07 Confirmed. Removal freed the name. Unpublishing did not. A different publisher has a different full ID.

### [Browsers](../ecosystem-failures.md#browser-extensions)

- BR01 Confirmed. Ars reports over 300,000 active users. The former owner estimates about 300,000 installs.
  The two products often coexisted. Avoid inferring distinct people from the installation sum.
- BR02 Confirmed. Up to 4.1 million users were in scope. URLs alone exposed material. Removal could leave
  collection running on a test machine, which directly supports checking already installed copies in fix 2.
- BR03 Unsupported as a final disposition. February's FTC notice alleges sales to over 100 parties and proposes
  the $16.5 million order. Cite the
  [June final consent](https://www.ftc.gov/legal-library/browse/cases-proceedings/2023033-avast)
  for the binding outcome. The amount covers multiple products.
- BR04 Confirmed. Disabling the provider closed suspended tabs. History could recover some addresses.
- BR05 Confirmed. The alert estimates 2.6 million users across at least 36 extensions. TechCrunch records
  removal of Cyberhaven 24.10.4 and release of 24.10.5. Neither counts successful thefts.
- BR06 Confirmed. More than 1.7 million installs belong to the first 71. Google found over 430 more extensions.
- BR07 Confirmed. The abstract reports hundreds extracting content across a study of seven sites. Theft is uncounted.
- BR08 Confirmed. A new warning can disable an update. Some combinations suppress a warning. The page reports
  platform behavior and gives no example of an installed extension silently gaining a particular grant.

### [3D and CAD](../ecosystem-failures.md#3d-and-cad-hosts)

- CA01 Confirmed. Loading an affected scene can spread ALC and corrupt settings. Autodesk describes cleanup.
- CA02 Confirmed. Version 2.1.0 added MSCPROP removal. The stated data risks apply to the script group.
- CA03 Confirmed. Launching from a drawing folder can load neighboring code. Trusted paths constrain that path.
- CA04 Confirmed. The authoring application sets proxy edit limits. An enabler can restore selected operations.
- CA05 Confirmed. The report describes blocked campaigns via model markets. It establishes no registry compromise.

### [Active documents](../ecosystem-failures.md#active-document-formats-and-readers)

- DO01 Confirmed. Adobe reports exploitation against both families and points to both sets of updates.
- DO02 Confirmed. CISA names LokiBot, patching and disabling the component. It also notes a separate process.
  That last detail matters for fix 3. A process boundary alone supplies no restriction on what it can do.
- DO03 Confirmed. Microsoft ties the diagnostic handler to the calling application's privileges and Windows fixes.
- DO04 Unsupported in part. The two lists establish a sandbox bypass, upstream 10.03.1 and patched distribution
  builds. Neither specifies both filesystem and process powers. Stop at the demonstrated boundary failure.

## Grades under challenge

I used the [decisions](../../decisions.md) and the [plan summary](../../plan/README.md). X42, X43 and X46 remain
proposals. I checked measured claims against that summary only. It supports the timing objection and the 1.71×
comparison. It does not independently establish the draft's slot totals, halo error count or fuel delta.
The summary says missed *by* 2.87 ms. The study calls 2.87 ms the maximum duration. Those differ by the bound.
Keep elapsed time, excess over 100 µs and a 64-frame device period at 48 kHz (about 1.33 ms) separate.

- **C01 Prevented.** D24, [adapter §4](../../adapter.md#4-registration-and-lifecycle-from-the-apps-side),
  [persistence §1](../../persistence.md#1-the-rules-in-one-page) and [permissions §2](../../permissions.md)
  agree. Restore a workspace with a visible panel, enabled pinned effect, subscribed Opened hook, older schema
  and paused Job. Even a warm session must see zero guest calls through open and restore. Counting new instances
  alone misses a call to a resident hook. On fresh admitted demand observe the deferred event and eligible work.
  No automatic conversion or Resume. D168 protects reader admission. D24 supplies the execution boundary.
  This gives no promise of a second user click before ordinary evaluation.
- **C02 Contained.** [Engine §10.4](../../engine.md#104-interruption-and-retirement) closes delivery before
  unwind. [Native §4](../../native.md#failure-and-retirement) requires disposal before an eligible preview retry.
  A stuck worker still consumes its slot. Committed units survive and a failed export gets no automatic replay.
- **C03 Contained.** Engine §§4–6 separate activation, compilation and first call. [Limits §3](../../limits.md)
  includes mailbox waits in the 250 ms check and 2 s event deadlines. A required check can still hold delivery.
- **C04 Open.** D109, D120 and [engine §11.6](../../engine.md#116-live-audio-timing) distinguish a wall miss
  from a thread CPU stop. Aligned substitution can preserve sequence while losing a note. X41 leaves hard live open.
- **C05 Contained.** [Permissions §§2, 4](../../permissions.md#4-one-gate) check each effect, object, phase and
  generation through delivery. X42 concerns what authors can express. A valid broad read still reveals the data.
- **C06 Prevented.** [Permissions §10](../../permissions.md#10-identity-and-trust-without-a-marketplace) and
  [engine §4.3](../../engine.md#43-update) compare actual scope. Let the same signer keep the operation name
  while adding a recipient. A second older digest once had that recipient. Union is forbidden. Review is required.
  Now narrow instead, revoke between comparison and commit, then retry. The stale generation cannot activate it.
  Check a clean narrower update carries only the intersection and an existing target denial survives.
  A changed signer pin requires a trust decision even at the same slot. Same-scope abuse belongs to C08.
- **C07 Contained.** Permissions §§6, 8, 9 and 12 fence known sources and cached results. No guest transport.
  A person may still release an authorized image containing information the host cannot recognize.
- **C08 Open.** [Engine §3.5](../../engine.md#35-install-layout-and-the-local-store) drops revocation lists.
  Local withdrawal can fence a known digest. Nothing alerts other offline installations or detects malicious intent.
- **C09 Contained.** D25, D168, D170 and [persistence §§4, 7](../../persistence.md#4-fallbacks-by-kind)
  preserve ownership, opaque state and undo. Q16 shows a representation. It cannot restore a missing evaluator.
- **C10 Contained.** D191 and [adapter §5.8](../../adapter.md#what-reached-the-writer) bind consumption through
  drain. [Compute §12](../../compute.md#12-preview-and-final) allows qualified tolerances. A correct receipt
  cannot detect wrong math inside a transform. X3, X4, X10 and X23 constrain the comparison.
- **C11 Open.** Engine §§3, 5, 8 and persistence §§13–15 protect particular formats. [Adapter §7](../../adapter.md)
  tests carrier fidelity. I found no universal confinement requirement for a host thumbnailer or legacy parser.
- **C12 Contained.** [Native §§4, 6–7](../../native.md#7-containment-and-qualification) require controls before
  loading guest code and keep the device in the host.
  [Compute §5](../../compute.md#completion-loss-and-software-execution)
  retires a lost generation. A hung shared driver can still stop unrelated work. Only the helper path is isolated.
- **C13 Contained.** D166, engine §11 and limits §§4–10, 17–18 charge simultaneous allocations through disposal.
  Ready work ages and mounts share UI time. Promotion cannot free memory held by a retiring worker.
- **C14 Contained.** D195 and [permissions §10](../../permissions.md#licence-files) recheck signed features,
  inclusive UTC expiry and generation at handoff. [UI §9.5](../../ui.md) leaves behavior on None to the entry.
  A machine binding can fail after replacement. A valid offline proof gives no guarantee of vendor support.
- **C15 Contained.** D26, D169, D192, [save outcomes](../../persistence.md#save-outcomes) and
  [broker output](../../permissions.md#output) separate document commit, visible switch and durable success.
  Lost acknowledgements can leave disputed files and an unresolved outcome. Independent completed items stand.
- **C16 Contained.** [UI §§1.2, 5, 7, 11](../../ui.md#12-mount-lifecycle) already fence stale actions outside
  history and restore built-ins. Limits §3 bounds checks. Neither guarantees successful policy checks or IME parity.
- **C17 Contained.** [UI §10](../../ui.md#10-consent-sheets-and-trusted-ui) and X33 require exclusive input,
  fresh origin and a matching accessible surface. Plain author text can still mislead a person who approves it.

## Fixes in the study's rank order

Keep means the proposed change and test stand with the study's general positive control. Amend gives replacement
wording and the failure it must catch. Drop removes a duplicate requirement and preserves any useful test.
Incident IDs show the motivation. None establishes the ranking's likelihood score. Use the plan's native control
for measured claims. The proposed 1.10× ceiling and Rule K still need decisions.

1. **Amend · C15.** BR04 and CA01 show loss, with no evidence for a particular journal algorithm. Reuse adapter
   C9, C11 and C13. Test saves and broker sets separately. Fault each move, barrier and reply. A proved switch
   with a failed flush shows uncertain durability. Preserve both candidates on an unknown reply and block retry.
   Substitute a byte-identical outside file. Preserve it and refuse disputed cleanup. Resolve a clean interruption
   once. Keep prior PerItem results and the unrelated saved edit through Job undo. A blind rollback must fail.

2. **Amend · C08.** BR02, BR05 and ED05 support local withdrawal and correction. Engine §3.5 excludes a list.
   First test exact-digest withdrawal through existing host policy. Keep a signed offline notice as a separate
   owner decision. If adopted, reject a forged notice and replay across restart. Block new calls and undelivered
   hits for the named digest, preserve winning handoffs and pins, then accept a newer correction without reviving
   a revoked grant. An irreversible ban passes the original test.

3. **Amend · C11.** DO01–03 support confinement. Gate the risky reader before any format-specific work,
   including sniffing, thumbnail and preview. Require an inert bounded result and deny external actions.
   Reject a fault, stall and invalid reply without changing the current revision. Import a valid passive sibling
   through the same route. A host that disables every import passes the original negative cases.

4. **Amend · C07.** IM05–06 and BR02 support tracking releases. Permissions §6 already covers store values,
   session records and declared people data. Carry known source restrictions through remaining scratch-to-sink
   paths. Test the same marker through a delayed hit, file, clipboard and transfer. Approve one recipient only.
   Reject the others and revoke before a second hit. Never admit a forbidden retained fallback even after review.
   A clean export alone cannot show that an approved sensitive release works.

5. **Amend · C10.** VI05, VI07 and VI08 justify enforcing D191 at each real writer. Refuse incompatible workers
   and missing coverage before handoff. Allow a qualified software device. In conformance, decode distinct time,
   alpha and plane marks and compare a seam against an independent full-frame result. Use a faulty implementation
   of halo derivation as the negative control. X23 leaves authors no halo knob. A complete receipt with wrong
   pixels must fail qualification. Do not assume a reference image exists for every production export.

6. **Amend · C03.** AU02 and IM01 justify measuring usability. Engine §5 already schedules active entries at
   startup. Measure before changing that policy. Hold one mount reply, commit a visible native edit, then release
   the reply and require a working panel. Compare cold runs to the same host with an agreed bound and package set.
   A host that never starts panels passes the original ordering check. Cold module cost alone cannot set the bound.

7. **Amend · C13.** AU05 and ED01 show contention without proving a need for fixed reservations. First exercise
   D166 with several installations, one held retirement and one independent release. Check caps, an eligible
   foreground edit and eventual background progress after release. Refuse impossible demand. A host that rejects
   all background work must fail. Reserve more only for a measured shortfall within existing limits.

8. **Amend · C09.** CA04 and BR04 support adapter P3 and C9. Require an independent reopen and compare exact
   opaque bytes, persistent identity, order, keys and detached asset contents. Reinstall the old digest and
   produce the expected output. Check old-reader refusal before cleanup. A digest without its asset could pass
   the draft. Test panel layout separately. Missing-provider preservation is due before L0, even if conversion
   is never offered.

9. **Keep · C05.** ED02–04 motivate limiting authority indirectly. X42 supplies the specific type failures.
   One registry addresses drift. Require matching well-typed calls to work, both invalid forms to fail for the
   expected reason and equivalent bad wire calls to leave reads and edits at zero. A type-only fix fails.

10. **Keep · C04.** AU05 and X41 justify a separate device gate under D109 and D120. Pair a missed helper slot
    with a valid late result in an open slot and a CPU stop. Record actual samples, notes and bypass state.
    Check callback allocations and blocking operations as well as underruns. Always substituting dry audio fails.
    A clean run qualifies only the tested conditions. Offline output still has to pass independently.

11. **Amend · C12.** VI04 and VI09 motivate device tests. Compute §5 already defines loss handling. Invalidate
    pending work, delay its fence and forbid stale publication or early reuse. Require save and cancel, then
    render a known frame on a fresh qualified generation. Report a stalled driver separately. A simulated loss
    cannot prove a hard stop for submitted work. Keep native bootstrap in native §7's own denial and success tests.

12. **Amend · C02.** AU03–04 support selective recovery. Distinguish a single recoverable compute trap from a worker
    that never unwinds. Exercise Stop and an explicit safe reopen for the stalled domain. Retain charges until
    disposal, preserve committed work and restore healthy entries on demand. Check no duplicate side effect after
    retry. Adapter §4 keeps the crash Off rule. Reject blanket suspension after one compute trap.

13. **Amend · C14.** AU06 and VI08 support reporting per-worker entitlement. UI §9.5 leaves feature behavior
    to the entry. Show exact names and term. Expire a trial during queued work and fence the stale result under
    D195. On explicit retry test both a provider refusing the feature and one producing a valid free result.
    Retain a completed item. A universal host block would wrongly pass the draft. Test a rendition independently.

14. **Amend · C17.** OF03 and ED02 motivate deceptive copy. X33 already covers exclusive input. Assert order in
    visible and accessible content, accurate recipient and optional scope choice. Reject a replayed guest action.
    Approve the smaller valid choice once through trusted input and inspect the resulting grant. A host that
    ignores the choice or never approves must fail. Human comprehension needs a separate test.

15. **Drop · C16 as a new rule.** OF01 and ED01 show interference, with no delayed IME incident. UI §1.2
    already mandates the independent generation. Keep the undo and redo challenge under X43. Show one fresh
    composition commits exactly once, stale preedit commits nothing and host undo runs once. A disabled field
    earns no pass. Test composition through the host control without assuming adoption of Rule K.

## Blocked workflows

- **Stock search.** The Unsplash page supports search and insertion. O1, O12 and X36 block guest requests.
  A picker forwarding guest terms would recreate the missing network broker. Use a separate user-driven host
  search only where independently authorized. The user supplies the query and chooses the asset. Return only
  checked local data. Otherwise use an explicit local pick. Continuous sync stays unavailable.
- **Music recall.** D163 forbids foreign scans, wrappers and execution. X41 limits live claims. Preserve foreign
  records inertly. Only existing compatible pins can run. Import independently rendered wet and dry stems and
  MIDI as data. Check alignment and range. This loses patch editing and live monitoring through that binary.
  Ableton's guide supports audio commitment. The cited regional Logic page failed to open.
- **Commercial authorization.** Permissions §9 and native §2 exclude guest daemons, dongles and activation.
  A publisher may issue a signed unbound file. Verify it locally per installation. A farm account or project
  cannot supply authority. A covered rendition may travel as permitted media. A lost purchase still needs help.
- **Active templates.** D24 blocks startup execution. Passive lanes and proxies are safe with checked readers.
  A separate user command or reviewed Job must bind the current document and grants. A deferred Opened hook
  cannot borrow that gesture. Neither a trusted folder nor a missing object should trigger installation.
- **Shader farms.** Only workers lacking a qualified path are blocked. Check profile, inputs, range and provenance
  on software too. Bake on a capable station only when it can actually obtain all inputs. X39 leaves live scene
  reads unavailable. Importing a prepared result cannot restore editable camera or lighting dependencies.

## Missing class · shared verification outage

[Mozilla's May 2019 account](https://hacks.mozilla.org/2019/05/technical-details-on-the-recent-firefox-add-on-outage/)
describes an expired intermediate certificate disabling most Firefox add-ons. Some users lost stored data.
The common failure was verifier infrastructure across unrelated publishers. C08 covers a harmful release and
C14 a commercial term. Neither captures this failure. The current local design need not share that certificate
model. If fix 2 adds a common trust root, test renewal across an offline interval. Preserve state and denials,
reject unverified changes, then recover valid installations without restoring withdrawn permissions.
