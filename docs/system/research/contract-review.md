# Where the contracts disagreed

Pass 21 · 12 December 2026 UTC · Input `7db7c83` · [Decisions D183–189](../decisions.md)

Three independent Codex reviews examined public calls, resource accounting and host behavior.
I checked the disputed points against the owning chapters, the [coverage audit](../needs/checks/coverage.md)
and affected callers. The examples below distinguish observations about the design from checks a
shipping host still owes. No API 4 guest, adapter, device or file backend ran.

## Findings and dispositions

| Decision | Counterexample at input | Resolution and test to retain |
|---|---|---|
| D183 · `71e791b` | A page waiting for one last guest turn to cancel could lose its authority before that turn. A document watch could wake on a hidden edit. | The [host settles the page](../ui.md#81-pages-bound-to-a-placement-or-a-commands-draft). Remove either party’s authority after handoff and expect no commit. Filter before waking a [watch](../document-api.md#4-watch-committed-changes). Switching focus cannot redirect it. |
| D183 | A whole styled fragment can carry paragraph attributes. A [range patch](../document-api.md#75-text) cannot set them. Some plans also treated graph shorthand as extra SDK methods. | Preserve omitted run properties. Allow face, size, fill and tracking on the range, including proposals. Motion T03 stays partial and design A51–52 stay missing. Resolve graph calls against the [SDK](../sdk.md) and require the extension handle where applicable. |
| D184 · `5828c68` | Seventeen independent reads fit one crossing. A check with little guest work could arrive after the event closed. | [Reserve every ticket](../engine.md#93-batching) before service. Return ordinary refusals in position. Count mailbox time through validation against the [outer deadlines](../limits.md#3-one-call-by-shape). A Job without a checkpoint still has a bounded final unit. |
| D185 · `348b01c` | Late checkout could reinterpret a filled input. The archive allowance admitted a 262,145-byte decoded shader that the shader profile rejected. | [Seal the layout](../engine.md#84-host-side-borrow-types) and maximum reply first. Count transport separately. Apply `shader.module` to each decoded member at every admission path. `package.shaders` counts members. |
| D186 · `9f2dad4` | A guest could seal a writer and then trap. An outside replacement could have the same digest. A failed run could have no file to name. | A [submission key](../sdk.md#file-outcomes) cannot attest delivery. Recover by staged object identity. Keep a stamped terminal notice even with zero files. Page publisher receipts and queue outcomes under independent authority. |
| D187 · `93b4617` | An offer digest stays identical when local evidence for the only export path is lost. | [Remove the route](../adapter.md#61-what-an-app-publishes) before local binding. If mandatory, drop its slot and recompute the level. Preserve independent assets. Restore evidence from the wrong build and require continued refusal. |
| D188 · `239ccfb` | [Permission case 74](../permissions.md#14-negative-relations-required-in-ci) demanded a saved write grant. A saved name could be supplied without the matching operation marker. The request also had no separate choice for frame production. | Require both markers on [enqueue](../sdk.md#710-the-render-queue). Check the live grant regardless of guest language. Use distinct references for the [two preset classes](../document-api.md#motion-host-operations) already required by motion Q06–07. Swap the classes or change a selected revision before commit and expect no row. |
| D189 · `7143cc5` | The driver could double an app override and exceed the slot cap. A proposed instance raise could never resolve pool exhaustion. | Apply [Larger offline](../limits.md#3-one-call-by-shape) once to the row defaults. Clamp to the slot and user ceilings. Retain outer deadlines. Offer a remedy for the resource that failed. |

## Checks run

These are bounded calculations and syntax checks. The counts below describe the chosen inputs.
They estimate neither frequency nor production performance.

- **Author types.** A scratch Rust 2024 model used leaf, left and right index witnesses for
  [tuple membership](../sdk.md#76-typed-access). A nested read and edit set admitted translation.
  Reads alone failed with E0277 and two paths to translation failed with E0283. A second probe
  used the revised enqueue signature with stand-in request fields and traits. Nested and reversed
  marker pairs compiled. Each single omission and both omissions failed with E0277, a duplicate
  with E0283 and swapped preset types with E0308. Ambiguity at a call cannot check unused declarations.
  Require descriptor validation too. Rustfmt parsed all ten changed Rust blocks in the chapters and
  plans. It did not type-check the proposed SDK or its generated bindings.
- **Reads.** Cross 0–16 calls already spent with 1–65 requested reads. Compare preflight against
  consuming the remaining budget item by item in a model. Of 1,105 pairs, 136 fit. In the real
  protocol an oversized batch must have no observable prefix.
- **Check deadlines.** In milliseconds vary dispatch at 0, 1749, 1750, 1751, 1999 or 2000,
  queue delay at 0, 1, 230, 249, 250 or 251, work at 0, 1, 19, 20, 249 or 250 and validation
  at 0, 1 or 2. Require finish strictly before both dispatch plus 250 and event start plus 2000.
  Of 648 schedules, 260 would slip through a check that only tests dispatch before closure
  and work plus validation below 250.
- **Offline choice.** For each work and elapsed default of the offline Processor and Job rows, try
  the two user choices. For each independent slot and user cap try absent, one second below the
  default, the default, one above, one below twice the default, and twice the default. Compare
  the clamped choice to the greatest permitted whole second. All 288 cases agreed. Treating a
  slot cap as the base before applying the choice exceeded the permitted value in 108 cases.
- **Transport.** Pack and unpack the [48-byte header](../native.md#control) for tags 1–10.
  Vary reference count over 0, 1, 8, 9, 64 and 65. After the 32-byte references and Call-only
  eight-byte hint, try one byte below, at and above both zero and `wire.frame`. Vary actual
  length by −1, 0 or 1 and omit negative declared bodies. Of 1,053 combinations, 64 satisfy
  the length and count checks alone. Full Call and HostCall envelopes top out at 264,248 and
  262,448 bytes. This does not exercise a decoder, message state or reference ownership.
- **Reservations.** For View replies of 16, 24, 1,024 and 262,144 bytes, try output totals of
  zero, one, the remaining allowance and its two neighbors, and the full 2 MiB. Split each
  at zero, halfway and the end. All 72 sums agree with subtracting the reply first. At the
  [blob ceiling](../persistence.md#named-placement-blobs), 4,096 pages of 1 MiB cost 4,098
  calls with individual flushes or 130 with groups of 32 including open and finish. The latter
  fits the Job call count before draft and checkpoint. The default document quota alone still
  rules out that blob. Memory, disk, time and remaining calls must also fit.
- **Delivery.** Assign each of four files one of durable, aborted, replaced outside with identical
  bytes, switched without confirmed durability, or unknown. Try one set and two consecutive pairs,
  stopping at the first incomplete set. Compare the confirmed groups with the initial durable
  prefix rounded down to a group boundary. In 228 of 1,250 cases, reporting successes file by
  file overstates delivery. In 936 the first interruption requires [reconciliation](../permissions.md#output).
  This is a sequential example. A later independent item need not share an earlier item’s outcome.
- **Ordering and observation.** Of 20 orders preserving seal before acceptance before switch,
  interleaved with one trap and one lost reply, ten reached the switch in a model where
  acceptance survives reply loss. With two runs, two outputs each, 0–3 files per output
  chosen independently per run and both run orders, dropping the run identity caused collisions
  in 18 of 32 cases. Across 32 combinations of publisher, queue, notice, second-file visibility
  and current admission flags, inserting a hidden row did not change the modeled projections.
  The real gate must still prove absence of hidden counts, cursor changes and wakeups.
- **Qualification.** Hold one L0 asset fixed. For the only L1 slot, vary evidence and availability
  independently for preview and export, then vary build match and authorization. Of 64 combinations,
  two retained L1 and only one also had authority. The static offer stayed identical throughout.
- **Traceability.** Compared the product sections in all 22 plans against the input, isolating
  EffectCraft’s checked rows from its inventory prose. No grade changed. Rejoined the 23 inventory
  tables to the individual workflow rows plus the audio study’s headings and ranges. The multisets
  agree on 2,300 unique IDs. Checked 14 obsolete patterns across 16 contract and example files
  and 22 plans. All 11 explicitly referenced `Topic::` variants occur in the SDK table.
  The historical revision brief and superseded decisions are evidence only.

## What remains open

Keep the [18 product choices](../decisions.md#left-for-the-owner) provisional. No additional owner
decision is needed to describe the first proofs. The [coverage totals](../needs/checks/coverage.md)
remain design judgments. At pass 21 the [workflow join](../needs/workflows.md) had 2,000 individual checks,
34 direct audio tags and 266 grouped audio IDs. No new operation count or product grade follows
from the calculations above.

Require the [target record](../roadmap.md#evidence-required-to-advance) before crediting a route.
LoopCraft source, LightCraft’s unified build ([source follow-up](delivery-review.md#recovering-the-locked-ui-files)), the absent Craft Anything study, actual typed
bindings, target-specific containment and storage recovery, and measured live budgets remain open.
For delivery, name the repository and reviewer for each proof. Retain the negative control beside
the successful fixture so a missing route cannot silently improve a result.
