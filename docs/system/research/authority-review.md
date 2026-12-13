# Isolation and consent across a run

12 December 2026 UTC · Pass 14 · Local design through [D152–158](../decisions.md)

**Keep the authority that admitted the work attached to every result.** For example, a
panel can request an export. Granting that panel access to a selection cannot let it run
a whole-document export in the background. Even a refused export can disclose a private
item if a sibling sees the failed receipt or a change in the number of pages.

Started from `8e346ac` through D151. Three independent readings covered resource handoffs,
helper lifetime and diagnostic privacy. The checks below compare proposed rules and weaker
alternatives. No guest, helper, broker, editor or real document participated. The
[earlier isolation study](entry-isolation.md) explains why a shared mailbox needs separate
instances. This review follows what can still cross through ordinary host operations.

## What changed

| At the earlier revision | Required behavior now | Cost and scope |
|---|---|---|
| SDK §§5.10 and 6.6 offered a common Job start and applied the Job's grants alone. Permissions §11 checked two entries despite allowing longer paths. | [D152](../permissions.md#starting-a-job) limits delegated starts to a Command or View. Intersect rights along the whole path. Give each resource a named recipient. A broader run needs a new verified host action. | Validate static edges once at bind. Charge all expansions, retain generations through commit and refuse unknown routes. No generic guest command dispatcher is promised. |
| D75 and SDK §5.11 exposed a package's file receipts. A filter or unrelated panel could learn another entry's destination. | [D153](../permissions.md#who-can-observe-a-result) separates the host journal from each entry's projection. The host reconciles missing acknowledgments. | Index by owner and run. Page after filtering. Never scan unrelated history or derive a global page count for a guest. |
| Engine §11.5 kept the heap across checkpoints. The cursor had a size limit but no general retention test. | [D154](../permissions.md#job-units-pause-and-resume) checks every inherited source before saving. Serialize the decision with cancellation. A committed unit survives a lost reply. | Keep a deduplicated set of source dependencies under existing budgets. A one-time input can prevent a resumable run. Report that at admission when known. |
| Engine §§4 and 12 could move session bytes to a narrower build and make a prepared module own a live process. Tooling moved cursors and kept keyed memo. | [D155](../engine.md#44-hot-reload-in-developer-mode) preserves pins and standing refusals. Use fresh bindings. [Load native code](../native.md#supervisor) only on authorized demand. | Include fresh instantiation, remount, cold launch and private transport copies in measurements. Keep retiring workers charged through reap. |
| SDK §7.8 and permissions §5 disagreed about expired file handles. Tooling §§5–7 expected one denial shape and could record every reply on trap. | [D156](../permissions.md#denial-visible-to-the-caller) separates admission, stale resources and stopped delivery. [Raw debugging](../permissions.md#diagnostics-and-replay) requires an isolated synthetic fixture. | Filter before formatting or queueing. A failure on real content may require a separate synthetic reproduction. |
| Macro steps could use recorded answers as if newly supplied. A caller or hook could name an unspecified endpoint. | [D157](../sdk.md#31-the-plugin-builder) declares start targets and render submitters. [Replay](../permissions.md#commands-and-batches) checks the current origin even on conditions. | Validate local IDs and kinds at pack and bind. Include new recipients in the update comparison. Reacquire live resources. |
| The SDK exposed exact free space on failure. Checking only package and scope before key lookup could merge private namespaces. | [D158](../permissions.md#package-resources-settings-and-store) binds keys to the authorized partition. [Limit reports](../limits.md#1-rules) keep shared amounts in trusted UI. | Multiple partitions can hold the same logical key. Charge both. A shared admission decision can still reveal pressure. |

## One selection and two destinations

Use a synthetic two-page document. Page A is selected. Page B has a different title.
Enable a selection-only panel, an export Job approved for both pages and a sibling status
panel without a document read. Have the first panel offer a selection-only Command.
Give this Command `.starts_jobs(&["export"])` and a disposable invocation for its picker.
Give both the Command and Job the required file operations. The picker can approve the
named run through publication, even after the Command returns. A grant ending with the
Command must fail Job admission.

1. In a verified picker approve a create-new destination for A and name the receiving Job.
   Ask for B through `cx.start_job`. No Job starts with the wider scope. Preserve the original
   selection and unspent destination. A separate host review can start a direct run for B
   only with the corresponding inputs and destination. A dismissed review does nothing.
2. Start A. Move the one-use destination to the run. A second submission through any alias
   yields no second writer. Change the selected occurrence while work is queued. Drop its
   stale delivery and stage. A newly picked destination with the same label is independent.
3. In a fresh run keep the selection stable through handoff, then close the panel. Preserve
   the committed file and trusted receipt. A delayed application acknowledgment can recover
   that outcome. The sibling sees the same receipt page, revision and wakeups as in a run
   with no export. The publisher sees its admitted display label. Neither gets a path.
4. Repeat as a direct host start. Close the launcher only. The Job can finish while its
   approved inputs remain live. Remove the saved root before handoff in a separate run.
   That closes publication even when the display label is immediately reused.
5. For queue output add a hook with `.render_sources(&["queue"])`. Verify one authorized
   notice with its original run stamp. Remove the source relationship, revoke its read or
   change profile between enqueue and delivery. No stale notice can reach the new observer.
   The host journal still distinguishes completed, failed and uncertain attempts.

## Paired host cases

Change only the named input between two trials. Compare the guest-visible result, UI and
accessibility tree, event stream, diagnostics, stored state and real sink effects separately.
The trusted host can know more than a guest. Keep that difference in the test oracle.

| Earlier workflow | Change between trials | Required observation |
|---|---|---|
| [MailCraft MA015 and MA049](../needs/checks/mailcraft-workflows.md) | Change only Bcc in native compose. Separately swap two visible recipient keys during local review. | No guest change for Bcc, including stamp, warning and print projection. [Native Send](../apps/mailcraft.md#local-drafts-and-sync) must revalidate the actual envelope. A visible swap rejects all local drafts. Neither action grants sync. |
| [DeckCraft DK095](../needs/checks/deckcraft-workflows.md) | Change speaker notes, then switch an output from private to public on a second visit to the same slide. | Public pixels, access tree and event counts ignore notes. Blank during transition, then use a fresh [public frame](../apps/deckcraft.md#show-identity-and-reuse). No guest display control. |
| [NoteCraft NC007](../needs/checks/notecraft-workflows.md) | Relock a section after a title search, before the next page and while a diagnostic is queued. | Retire title, index results, progress, accessible labels, cursor and pending diagnostic. Unlocking requires fresh admission. Preserve an unrelated [notebook](../apps/notecraft.md#page-identity-and-study-records). |
| [Craft Anything CA001](../needs/checks/craft-anything-workflows.md) | Change an admitted ancestor setting or remove a required check between review and acceptance. | Mark stale or incomplete in [host evidence](../apps/craft-anything.md#check-coverage-and-reuse). Never expose a hidden parent or publish a patch under a workspace read. |
| [PdfCraft PD005 and PD015](../needs/checks/pdfcraft-workflows.md) | Vary image coverage or crop after marking. Then compare a separately verified derivative with the original. | Refuse missing evidence or shifted marks. [Native release](../apps/pdfcraft.md#recognition-and-release) alone may publish the reviewed bytes. Keep original, sidecar and signing decision separate. |
| [EffectCraft EC026](../apps/effectcraft.md) | Pause a bound analysis, stage a new digest and reopen. Separately cancel just after a commit. | Only a user-authorized resume on the eligible old pin reads the cursor. Cancel retains committed results without a restart. No placement changes digest automatically. |
| [LightCraft LC078 and LC100](../apps/lightcraft.md) | Revoke library access after an early scan unit. Replace an existing mirror target with an unrelated file of the same name. | Retire affected index and recovery bytes. Refuse replacement without a current ledger identity. A historical receipt cannot restore a write grant. |

## Bounded calculations

Enumerated these finite inputs in memory. Counts describe the simplified relations below.
The controls deliberately omit one check. They are illustrative alternatives, never measured
incident rates. The dimensions and observations below allow independent reproduction.

| Relation | Enumeration | Result |
|---|---|---|
| Nested scope | Three independent subsets of four operations, three live bits and one requested operation. Compare successive intersections with testing membership and liveness at each hop. | 131,072 cases. 2,048 allowed. Checking only endpoints admitted 6,144 extra cases. |
| Destination move | Permute move, sender use, sender alias, Job use, Job retry and stop. Try eligible and ineligible moves. A premature attempt consumes nothing. Compare the first valid use before stop against a single owner that changes on move. | 1,440 orders. 944 published once. None published twice. Copying the right to the Job left two successful uses in 84 orders. |
| Visible pages | Eight ordered positions each absent, visible or private. Page widths one through four. Compare pages against deleting all private positions before querying. | 26,244 comparisons. Paging first and then removing hidden rows, retaining page boundaries, differed 22,802 times. |
| Recovery | Permute check, commit, acknowledgment attempt, pause and stop. Keep the first three ordered. Inspect after all events. Stop is cancel, revoke or crash. Vary inherited and current source masks, durable rights over two sources and matching or changed pin. | 7,680 cases. 1,500 commits and 250 eligible resumes. Checking only the last unit admitted 660 extra commits. Checking stop only at validation admitted 750 extra commits. |
| Update | Previous declaration covers three operations. Vary its approved subset, new absent/optional/required status per operation, Active/Off/Suspended and five booleans for continuity, matching native scope, no new reader, fresh comparison and undecided target. | 20,736 combinations. Exactly 125 allowed automatic activation. No carried bit exceeded either the approval or the new declaration. |
| Helper retirement | Order demand, load release, Ready, input exposure, reply and publication attempts. Insert close then reap after demand. Place a competing request at each of nine boundaries. Model one exclusive slot. | 189 orders. 135 reached load release and nine reached publication. Relying on Ready alone allowed 81 extra publications. No competing request could take the slot before reap. |
| Profile return | Three successive Personal or Development bindings. Change generation at each switch and independently choose a restart at either boundary. Queue one reply per binding for final delivery. | 96 reply comparisons. 42 current. Comparing profile names alone accepted 22 stale replies, including returns to the original profile. |
| Diagnostic audience | Vary developer mode, synthetic source, explicit request, live session, owner, allowed audience, rebinding and a later private input. Vary the fixture text across activity, badge, guest log, capture, attributed view and progress. | 1,536 pairs. Only two raw diagnostic pairs may differ, one each for an explicitly authorized synthetic log and capture. Attributed live content can differ within its audience. Checking developer mode and request alone exposed 126 additional raw pairs. |
| Store identity | Permute two distinct writes and one removal per partition for A and B at one key. After every operation compare both readers with the last operation in their own history. Assume capacity available. | 720 orders. No cross-partition change. Using only the shared logical key gave a wrong observation in every order. |
| Shared capacity | Eight units of capacity. Vary own occupancy from zero through eight, two different other occupancies within remaining capacity in increasing order and requests from one through nine. Compare replies to the same request. | 1,080 pairs. Both failed in 540. Exact free space distinguished all 540. With the public refusal none differed there. In 330 other pairs the outcome itself differed. |

The checkpoint calculation tests the gate on arbitrary candidate inputs. Some candidates
would already have failed an earlier check. It does not assume an ineligible prior checkpoint
could have succeeded. A winning edit and cursor are recorded together. Cancel and
revoke invalidate recovery. A crash leaves a committed eligible record. A pause can only
request a checkpoint. The calculation does not model disk durability. In the helper calculation
each attempt after closure must be inert, including any late reply after reap. The order
does not predict how long retirement takes.

The capacity result sets a limit on the claim. If one request can succeed and the other
must fail, omitting numbers leaves the difference observable. A host requiring independent
outcomes has to reserve separate capacity and isolate eviction or decline that combination.
Repeat with real allocator pressure, pinned storage, cache churn and recovery in the host.

## Primary checks and outstanding proof

- [NIST SP 800-53 Rev. 5](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-53r5.pdf),
  AC-3(8), AC-4 and SC-39 distinguish withdrawal timing, authorized flows and process
  isolation. Craft chooses the first observable handoff as the ordering point. A separate
  process still needs an exact admitted scope.
- The same [control catalogue](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-53r5.pdf)
  covers limiting personal data in audit records in AU-3(3) and consent at use and
  withdrawal in PT-4(2–3). The fixture-only capture rule is a local design choice.
- [W3C WebAssembly Core 1 §§4.2.8 and 4.2.11](https://www.w3.org/TR/wasm-core-1/)
  describe mutable memory instances and addresses of external values in a store.
  A fresh entry name alone gives no evidence of a fresh memory instance. Verify the
  actual instance, imports and retained state independently.

These references do not certify a Craft implementation. Require barrier-controlled host
tests at admission, first input exposure, queued reply, commit and cleanup. Inspect old
and new profiles, service counts, stage identities, journal recovery, access trees and
outstanding reservations. Test a lost peer during removal and a late helper exit. Measure
the added work separately. Timing channels, platform containment, atomic storage and
real input provenance remain unproved. See the [platform review](platform-review.md)
and [required host evidence](../roadmap.md#evidence-required-to-advance).
