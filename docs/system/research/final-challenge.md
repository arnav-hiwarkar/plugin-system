# Seven ways a successful check can still give the wrong result

Pass 23 · Input `760e483` · [D190–196](../decisions.md) · [Delivery tests](../roadmap.md#cases-the-caller-must-exercise)

Three independent Codex reviews challenged the author and UI paths, the render pair,
and document authority and recovery. I checked their examples against the contracts,
traced two more cases through offline licensing and host qualification, and reran the
calculations below. These are counterexamples to the proposal. **No API 4 host ran.**

## What to break first

| Host or caller | Change one thing | Required observation |
|---|---|---|
| [WC001 and WC002](../needs/checks/wordcraft-workflows.md) · D190 `127aa1c` | Compare a whole paragraph “the the” with the first seven bytes of “the theater”. Then change the selection away and back during lazy resolution. | Only the complete pair qualifies. Old fixes expire even at identical offsets and revision. Repeat through a DesignCraft frame split. The small rule covers only one part of either workflow. |
| [EC006 and EC068](../needs/checks/effectcraft-workflows.md), [FC064 and FC082](../needs/checks/filmcraft-workflows.md) · D191 `cd54764` | Render two effects correctly. Pass only the first output to a direct writer. | [Guarded delivery](../adapter.md#what-reached-the-writer) refuses the wrong plane even if the dispatch trace is complete. Restore the correct input and decode the actual result from both cold and warm runs. |
| [Video writers](../roadmap.md#what-the-video-comparison-must-show) · D192 `f7db996` | Revoke between an image move and its sidecar. Uninstall and interrupt recovery. | The [broker](../permissions.md#output) retains the admitted set. Reconcile it under its original guards. Preserve a competing file even with identical bytes. No resumed guest, later item or unearned success. |
| [FC076](../needs/checks/filmcraft-workflows.md) and [DC085](../needs/checks/designcraft-workflows.md) · D193 `631350e` | Change the monitor during a transition preview. In the guide panel stage B after A and deliver Apply for A. | Keep both chosen cut inputs or invalidate the preview. The surviving panel wakes on [Pending](../ui.md#82-staged-preview-in-a-panel) alone. No stale commit. Resize the spread or revoke during Stage and verify no guide or undo item. |
| [LC016](../needs/checks/lightcraft-workflows.md) · D194 `993d596` | Start debugger output at an uninterrupted unit whose first lookup occurred earlier. | [Replay](../tooling.md#7-debugging) reconstructs the segment. Missing input or an altered prefix fails. A separately recorded Resume can repeat the lookup. Compare results and undo independently. |
| [U24](../needs/photo-ops.md), [E126 and W105](../needs/office-ops.md) · D195 `a01febc` | Swap two trials with equal end dates and different features. Repeat between plan and export, or audio preparation and playback. | Inspect, Plugins and the [SDK](../sdk.md#87-entitlement) agree on the exact names. No stale handoff. Test the final UTC day and the day after. No hosted activation claim. |
| [Host offers](../adapter.md#61-what-an-app-publishes) · D196 `65a985b` | Give Wasm only preview evidence and native only export evidence. Leave the offer bytes unchanged. | Neither implementation qualifies for a placement requiring both. Restore one complete variant. Keep the other refused and its optional capabilities unavailable. A saved pin cannot silently switch. |

## How the counterexamples were checked

### A word at a cut

The [earlier scan](delivery-review.md#what-the-second-pair-should-report) tested supplied
strings. It could not distinguish clipped tokens. At WordCraft `286aa1442625`,
`crates/layout/src/para/proof.rs:21–24,102–130` resolves native runs and preserves
byte offsets across excluded content. Keep that representation private. Use
[admitted paragraph roles](../document-api.md#75-text) for the two new booleans.

In isolated Rust 2024 I compared the [example's scan](../sdk-examples.md#f-doubled-words-a-textchecker-with-a-fix)
with whole-paragraph findings at the same byte positions. Take every nonempty slice
on UTF-8 character boundaries of the following eleven strings. The last two include
a trailing space.

```text
"the the"  "the theater"  "breathe the"  "breathe theater"  "the the the"
"été été"  "été étéra"  "🙂 the the"  "the the."  "THE the "  " the the "
```

Across 581 slices the old rule proposed 26 deletions, five absent from the full scan.
Requiring whitespace inside the slice or a proven paragraph edge on each side kept
14 with no mismatches. This deliberately misses seven genuine occurrences when
context is insufficient. Withholding either permitted edge produced no new false
match. Character boundaries here do not prove grapheme or native caret handling.

A separate model ordered dispatch, completion and Apply around selection and read
grant changes away and back. Treat each round trip as one generation change.
Vary four initial conditions independently, namely nonempty selection, read, proposal
and valid occurrence. Of 320 traces six allowed Apply. Fourteen more initially valid
requests became stale. A hidden edit may void host acceptance without waking a guest.

### What an encoder received

At FilmCraft `05825bc05f5a`, `crates/export/src/pipeline.rs:295–320` can return
direct RGBA8 after dimensions, length and limiter handling. At EffectCraft
`c365cc90aa69`, the same path at lines 889–944 checks YUV plane length and sends
the result to a callback. These branches motivate the controls. They do not implement
the proposed driver. A byte count cannot distinguish the two same-sized results.

Model two times and two disjoint regions, each requiring A then B. Each of four
completion events chooses any of the four keys and one of five states. Use valid,
A only, stale generation, draft, or a current A→B trace detached from actual A pixels.
All 160,000 sequences can report four healthy dispatches. Requiring distinct keys
and a full reported chain leaves 6,144. Rejecting stale and draft results leaves
384. Binding the consumed buffer leaves 24, exactly the orders of the four correct
results. This checks evidence, not encoder math, GPU lifetimes or file delivery.

For [FC054](../needs/checks/filmcraft-workflows.md), see FilmCraft
`crates/project/src/track.rs:194–220`. In units of 360 native ticks choose clip start
zero, source In 6, speed ½ and sequence instant 16. Without reverse or hold the exact
source instant is 14. Mapping twice gives 13. Between timestamps 11 and 17 the later
weight changes from ½ to ⅓. Fetching the [resolved sample](../compute.md#time-dependencies)
must preserve the stage as well as the weight.

### Custody, UI and replay

- **Publication.** Enumerated 60 orders of handoff before image before sidecar,
  revoke before uninstall and one interruption. Treat an interruption before handoff
  as cancellation. Assume unchanged objects, a recoverable backend and successful
  moves on recovery. Thirty sets won handoff. In seven orders a cleanup rule that
  drops all remaining stages on revoke strands a single moved member at interruption.
  Keeping custody for the winning unit completes both members in all 30. Actual failed
  barriers and outside replacements still need [case 66](../permissions.md#14-negative-relations-required-in-ci).
- **Panel.** Interleave Stage A before Stage B, Apply A after Stage A, close and
  revoke. Of 40 orders only the six beginning with Stage A then Apply A commit.
  A separate bound page creates a new authority. A host-held panel candidate does
  not. [EC099](../needs/checks/effectcraft-workflows.md) and FC013 can show packaged
  thumbnails. Neither template becomes a live effect. The E8 file remains unchanged
  for F5. The separate designer build must contain its own effect and page.
- **Replay.** In isolated Rust, partition runs of one through nine units at every
  subset of checkpoint boundaries. Read endpoints 10 and 90 once per segment and
  stage the integer part of `10 + 80 × (i + 1) / (n + 1)` at zero-based unit `i`.
  Across 511 partitions and 4,097 selected starts all values agreed. Forcing a new
  invocation at the selected unit changed the ordered exchanges in 1,793 cases.
  Replaying from the actual segment start matched all starts and required 3,084
  additional prefix units in total. The real runner must charge that work.

### Equal labels, unequal capabilities

- **Trial.** For three feature names enumerate the 64 ordered pairs of subsets
  at one expiry. A date-only trial collapses 56 different pairs. In 37 pairs
  at least one previously available feature disappears. Exact sets distinguish all
  changes. Removing and re-adding the same file still needs a new generation.
  No signature or clock enforcement was exercised.
- **Qualification.** Give each of two implementations four independent flags,
  one each for preview evidence, preview availability, final evidence and final
  availability on the candidate build. Among 256 combinations, unioning flags admits
  81. Only 31 have one complete implementation. Keep the 50 false positives out of
  the effective offer. Require [current predecessor records](../roadmap.md#evidence-required-to-advance)
  independently of this calculation.

## Two boundary checks from pass 24

**When does custody begin?** Reuse the 60 [publication orders](#custody-ui-and-replay)
above. In 30 orders handoff precedes both revocation and interruption. Only 12 have
also moved the image before either event. Using the first move as the cutoff loses
the broker's obligation in the other 18. For example, hand off the pair, revoke and
interrupt before moving either file. On restart, [reconcile the set](../permissions.md#output)
and keep later items stopped. The calculation assumes the same recoverable backend.
It does not exercise storage barriers.

**What can a saved placement use?** Take each of the 256 qualification combinations
above twice, once for each choice of pinned implementation. Of 512 requests, 32
can use their pin and 450 have no qualifying candidate. In the remaining 30, only
the other implementation qualifies. [Keep the slot available](../roadmap.md#cases-the-caller-must-exercise)
for eligible bindings and refuse the pinned use. Switching to the survivor silently
would change the saved execution choice. This check models availability and evidence
only. It assumes matching build and profile and grants no authority.

## What still needs proof

I rechecked the [18 recommendations](../decisions.md#left-for-the-owner) in
`b7ee10d`. The first video and text fixtures specify local files and ordinary budgets.
Neither requires a paid feature, native helper or network access. Their
actual fit still needs measurement. The [app-specific proposals](../apps/README.md#where-the-design-still-needs-work)
remain open. No recommendation changes a standing rule or authorizes delivery.

- **Source records.** Matched the [14 baselines](../../redesign/BASELINES.md) against
  both local branches and both archive refs. Reopened 24 root locks at the recorded
  pins for 21 hosts and compared bytes with the preceding pass. Rechecked the 55
  [pinned source comparisons](../apps/provenance.md#pass-20-source-comparison) and
  16 [UI blob identities](delivery-review.md#recovering-the-locked-ui-files).
  Confirmed five [DesignCraft source locations](../needs/checks/design-deck-pdf.md) at
  `3352c3c78dcb` and replaced machine-specific references in `d845469`.
  A lock does not establish the selected features. LoopCraft still has no source
  check. WordCraft remains read-only here.
- **Evidence counts.** Rebuilt the [product and operation digests](../needs/checks/coverage.md).
  The 332 product grades remain 72 buildable on paper, 207 with loss and 53 blocked.
  Checked 1,149 operation keys, 1,822 required class memberships and 1,570 citation
  uses against the existing records. No fresh manual review. Counted the 141
  [requirements](api-scope.md#checks-run) separately. Rejoined 2,300 inventory IDs,
  including 2,000 individual checks, 34 direct audio tags and 266 grouped audio IDs.
  [Pass 24](../needs/checks/audio-workflows.md) adds tests for all 300 audio tasks.
  Craft Anything has no graded product study.
- **Retirement.** At the EC pin above, `crates/host/tests/it/library.rs:263–298`
  expects 24 frames without installation or registration. I read the test.
  Neither a packaged thumbnail nor an enabled editor proves that behavior.
  Keep [pre-install parity](delivery-review.md#which-old-behavior-needs-a-new-test)
  open. The next evidence must come from actual [delivery gates](../roadmap.md#first-dependency-graph).
