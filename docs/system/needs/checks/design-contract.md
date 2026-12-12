# Collaborative design review

12 December 2026 · Pass 10 · Independent check of `plugins-home` at `5748760`, through D133.
These are design verdicts. Only the small calculations described below ran. They do not execute
a host, generated SDK, player, shared journal or production renderer.

## Recount of 311 editor operations

Two readings of the [dated census](../figma-ops.md) separate a user task from its proposed
implementation. Reproduced 311 unique task strings and consecutive IDs in six series. Exactly
one guide key resolves on every row, covering all 92 distinct article numbers. This checks the
index. The manual sample below checks behavior. Use the census meanings of Y (complete on paper),
P (partial), G (gap) and X (excluded), including an explicit host duty for an author's own work.

| Series | Original Y/P/G/X | Independent D133 Y/P/G/X | After D134–135 Y/P/G/X |
|---|---|---|---|
| O01–62 | 3/9/17/33 | 3/9/17/33 | 4/9/16/33 |
| W01–48 | 10/19/7/12 | 10/19/7/12 | 10/19/7/12 |
| A01–68 | 31/32/5/0 | 28/35/5/0 | 42/22/4/0 |
| S01–70 | 18/24/20/8 | 17/25/20/8 | 26/16/20/8 |
| F01–35 | 0/13/22/0 | 0/13/22/0 | 15/7/13/0 |
| H01–28 | 10/13/4/1 | 10/13/4/1 | 10/13/4/1 |
| Total | 72/110/75/54 | 68/114/75/54 | **107/86/64/54** |

Reproduce by retaining every original ID and grade except the exact changes below. Apply the
independent column first. Source paths refer to FigCraft `3edf3755897f43165a997b715e1c8bc99f77027e`.
The [SDK](../../sdk.md#75-app-commands) requires a generated binding. Native registrations alone
did not qualify.

| Reading | IDs | Grade change and evidence |
|---|---|---|
| D133 | A09 | Y → P. A hit need not descend. Only a rectangle query was listed. See `crates/engine/src/cmd/edit.rs:272,289`. |
| D133 | A59 S36 | Y → P. Applying a linked style cannot append a particular inline fill. Vector §7.4 covered strokes. |
| D133 | A63 | Y → P. Picking media or adding an asset cannot place it at a particular shape. Native `image.place` at `cmd/create.rs:114` still lacks an offered binding. |
| D134 | O04 | G → Y for the host status of the edit in this document. Native history distinguishes pending from confirmed. No plugin access to a sync queue. |
| D135 | A09 A59 S36 | P → Y via `select.layersAt` and `paint.solids`. Hit an overlapping clipped child. Append a reduced-opacity colour without changing a linked use beside it. |
| D135 | A04 A19 A20 A21 A22 A23 A24 A25 A26 A27 A29 | P → Y via persistent frame and child rules. Resize after reopen. A one-time translation fails. |
| D135 | A28 | G → Y via absolute child participation. The badge moves with the frame and leaves sibling spacing unchanged. |
| D135 | S15 S16 S28 | P → Y for exact swaps with checked occurrence mapping. No same-name heuristic. |
| D135 | S49 S50 S51 S52 S57 | P → Y via the named binding targets and mode clear. Reorder two gradient stops during review and refuse the entire stale patch. |
| D135 | F01 F02 F05 F06 F27 F32 | P → Y via keyed flow and edge changes, visibility binding and player-local mode. F27 previously allowed only preparing a Boolean. |
| D135 | F03 F04 F07 F10 F13 F28 F29 F30 F35 | G → Y via description, inline preview, Back, drag and elapsed triggers, numeric update, Boolean branch, ordered replacement and reviewed page clear. |

### Manual sample and boundary cases

The [offline guide](https://help.figma.com/hc/en-us/articles/360040328553-What-can-I-do-offline-in-Figma)
distinguishes resident work from a detached backup. O01–03 assume loaded content and available
dependencies. O06–08 remain partial because the new journal tests widget writes, not arbitrary
two-tab document conflict resolution. [Widget updates](https://help.figma.com/hc/en-us/articles/4410047809431-Use-widgets-in-files)
and [voting](https://help.figma.com/hc/en-us/articles/9359912208663-Run-voting-sessions-in-FigJam)
require separate checks. A saved picture covers W02. A public running count lacks the final session
boundary of W24 and cannot supply confidential choices or collective reveal (W20, W23). W03 still
needs an enabled entry. W33, W36 and W37 assume host-resolved anchors and manual bends only.

The [variant guide](https://help.figma.com/hc/en-us/articles/360056440594-Create-and-use-variants)
permits sparse combinations. [Starting points](https://help.figma.com/hc/en-us/articles/360039823894-Create-and-manage-prototype-flows)
can move, and [connections](https://help.figma.com/hc/en-us/articles/360040315773-Connect-your-prototype)
can share a destination. Those differences drive the [FigCraft operations](../../apps/figcraft.md#checked-design-operations).
S20 remains a gap. Refusing a duplicate does not repair it. F08–09, F11–12, F14–26, F31 and
F33–34 still lack complete routes. In particular a menu overlay and a processing transition do
not provide player overlay state. Keep all 54 exclusions, including ownership administration,
history and branch control, library publication, live service access and notifications.
Missing bindings for comments or paths are separate gaps.

For H21 the [export guide](https://help.figma.com/hc/en-us/articles/13402894554519-Export-formats-and-settings-for-static-designs)
distinguishes fixed width from a multiplier. With origin zero and integer widths 1 through 4,096,
`ceil(f32(w × f32(100 ÷ w)))` yields 101 in **228** cases, including 45. Use an authorized custom
exporter to resample the original extent onto the exact target grid and check dimensions before
publishing. Keep H20 and H25 conditional on isolation, dependencies, region and trim.

### Calculations and acceptance tests

- Repeated the [vote permutations](../figma-ops.md#one-vote-each-two-different-pictures) independently.
  Four choice pairs times 24 delivery orders give **96** correct native counts with a highest-write
  map. Neither one-author picture matches the two-author input set. Include A's second write as a
  deletion. All **480** orders leave B alone. Dropping tombstones and remembering only seen intents
  resurrects A in **160**. This models already ordered writes, independent of delivery order.
  In the host, lose an acknowledgement, reconnect under a new client number and demote the editor.
  Resolve the old receipt without a second call. Reject a new write. Verify the pending copy,
  confirmed tally, accessible text and output guard independently. Retry after a new branch or
  placement reuses the numeric ID. It must not receive the edit. See [D134](../../persistence.md#shared-widget-recovery).
- At `crates/engine/src/cmd/structure/suggest.rs:226–272` the suggestion can change selection and
  structure. Snapshot selection, dirty flag, layout and undo around preview and cancel. Demand
  equality. Reorder columns before accepting A32. The index in `cmd/layout.rs:45–83` may still fit.
  Recheck the ordered grid stamp. For free width 100 with insets 10 and 20, resizing to 160 gives
  width 130. Scaling the old width 70 by 1.6 gives 112 and fails the opposing-insets fixture.
- Repeated the two-axis check against `cmd/component/props.rs:111–138` and
  `assets/components/variants.rs:80–87` under `crates/engine/src`. For every ordered sibling list
  of length one through three over four tuples with repetition, request each tuple. Of **336**
  requests, 136 are unique, 44 ambiguous and 156 missing. In **56** missing cases both axis values
  exist separately. Require 200 refusals and identical results after permuting siblings.
- Native flows at `crates/engine/src/cmd/proto.rs:18–161,382–398` use start frames and indexed
  interactions. Add two hotspots to one destination. Reorder actions in a second tab or remove
  the target of an untaken branch. Both edits must fail before replacing either list. Start with
  flag false and count 4. Toggle, then branch on true to add 2 and navigate. Expect 6 on arrival,
  4 in a new preview. Reversing branch and toggle must not navigate. Back retires the old visit.
  Fire its delayed event after returning to the same frame and require no transition. Reopen with
  the package absent and verify the saved graph, design flag, count and empty player history.

### FigCraft products

The [17 verdicts](../../apps/figcraft.md#82-the-checked-rows) change from 5/6/6 to **1/10/6**
in buildable, loss, blocked order. T22 covers an anchored two-ended connector only. T24–26
and T30 lose complete credit. The [contrast guide](https://www.getstark.co/support/getting-started/using-the-contrast-checker/)
requires distinguishing text, button and background. A checker can request statistics with
`media.read`. It has no arbitrary pixel input or full annotation contract. For T25 try 3,000
independent findings. They take 24 pages at 128 and exceed 1,000 draft steps as individual fixes.
A single compatible style list helps. It cannot synthesize an absent radius role. T26 can rename
1,001 layers together but must refuse an unsupported linked colour change. T30 must preserve
an edited native cell, yet lacks a structural table constructor.

T19, T21, T23, T28, T29 and T33 keep their local subsets. Compare [icon search](https://iconify.design/docs/design/figma/)
with live acquisition and [token sets](https://docs.tokens.studio/figma/export/token-sets) with
collection creation. T20, T27, T31, T32, T34 and T35 need their respective hosted operations.
The [100 separate checks](figcraft-workflows.md) still include workflow assumptions.
Manual sampling does not verify every plugin.
