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

| Series | Original Y/P/G/X | Independent D133 Y/P/G/X | Through D139 Y/P/G/X | Pass 20 Y/P/G/X |
|---|---|---|---|---|
| O01–62 | 3/9/17/33 | 3/9/17/33 | 4/9/16/33 | 4/9/16/33 |
| W01–48 | 10/19/7/12 | 10/19/7/12 | 10/19/7/12 | 10/19/7/12 |
| A01–68 | 31/32/5/0 | 28/35/5/0 | 44/20/4/0 | 42/20/6/0 |
| S01–70 | 18/24/20/8 | 17/25/20/8 | 26/16/20/8 | 26/16/20/8 |
| F01–35 | 0/13/22/0 | 0/13/22/0 | 15/7/13/0 | 15/7/13/0 |
| H01–28 | 10/13/4/1 | 10/13/4/1 | 10/13/4/1 | 10/13/4/1 |
| Total | 72/110/75/54 | 68/114/75/54 | 109/84/64/54 | **107/84/66/54** |

Reproduce by retaining every original ID and grade except the exact changes below. Apply the
independent column first. Source paths refer to FigCraft `3edf3755897f43165a997b715e1c8bc99f77027e`.
The [SDK](../../sdk.md#75-app-commands) requires a generated binding. Native registrations alone
did not qualify.

| Reading | IDs | Grade change and evidence |
|---|---|---|
| D133 | A09 | Y → P. A hit need not descend. Only a rectangle query was listed. See `crates/engine/src/cmd/edit.rs:272,289`. |
| D133 | A59 S36 | Y → P. Applying a linked style cannot append a particular inline fill. Vector §7.4 covered strokes. |
| D133 | A63 | Y → P. Picking media or adding an asset cannot place it at a particular shape. Native `image.place` at `cmd/create.rs:114` lacked an offered binding at D133. |
| D134 | O04 | G → Y for the host status of the edit in this document. Native history distinguishes pending from confirmed. No plugin access to a sync queue. |
| D135 | A09 A59 S36 | P → Y via `select.layersAt` and `paint.solids`. Hit an overlapping clipped child. Append a reduced-opacity colour without changing a linked use beside it. |
| D135 | A04 A19 A20 A21 A22 A23 A24 A25 A26 A27 A29 | P → Y via persistent frame and child rules. Resize after reopen. A one-time translation fails. |
| D135 | A28 | G → Y via absolute child participation. The badge moves with the frame and leaves sibling spacing unchanged. |
| D135 | S15 S16 S28 | P → Y for exact swaps with checked occurrence mapping. No same-name heuristic. |
| D135 | S49 S50 S51 S52 S57 | P → Y via the named binding targets and mode clear. Reorder two gradient stops during review and refuse the entire stale patch. |
| D135 | F01 F02 F05 F06 F27 F32 | P → Y via keyed flow and edge changes, visibility binding and player-local mode. F27 previously allowed only preparing a Boolean. |
| D135 | F03 F04 F07 F10 F13 F28 F29 F30 F35 | G → Y via description, inline preview, Back, drag and elapsed triggers, numeric update, Boolean branch, ordered replacement and reviewed page clear. |
| D139 | A63 A64 | P → Y for picked stills via `image.place` with distinct append and replace modes. |
| Pass 20 | A51 A52 | Y → G. No paragraph leading or justification edit in the public style patch |

The [text guide](https://help.figma.com/hc/en-us/articles/360039956634-Explore-text-properties)
distinguishes line height and justification from tracking. The [SDK](../../sdk.md#77-family-calls)
supports A49 and A50 directly. A readable paragraph and a link to a compatible style cannot
set one requested paragraph attribute independently. Test two differently formatted paragraphs.
Changing only the first one's line height must preserve its face and leave the second untouched.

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

### Image placement

The [image guide](https://help.figma.com/hc/en-us/articles/360040028034-Add-images-and-videos-to-designs)
distinguishes bulk placement and retention of framing. FigCraft `crates/engine/src/cmd/create.rs:114–119,684–708`
can add a fill to an existing target. That cannot prove replacement. Pick two photos for two objects.
Use a second object with two image fills. Replace only the lower fill with a higher-resolution copy.
For a crop at (0.25, 0.125) of extent (0.5, 0.75), a 400 × 200 oriented image uses (100, 25) and
200 × 150. At 800 × 400 require (200, 50) and 400 × 300 with unchanged displayed corners, crop
mode and stack length. Reorder the fills, revoke the last file, or change its contents after review.
Each variant must leave both objects and the managed image set unchanged. Reopen after successful
replacement and compare the cropped result without access to either source file.

### Additional bounded checks

These small models test proposed rules, independent of the source observations.

- **Repeated values.** Order three distinct accepted writes from one editor in all six ways.
  Assign red or blue independently to each. Try to invert the earliest write after the third.
  Matching the winning write identity rejects all **48** stale inverses. Value equality alone
  accepts **24**, including **12** where the middle write changed the value and the last restored it.
  Also test a provisional edit dependent on a rejected predecessor. Block its entire dependent
  chain and preserve unrelated work.
- **Player order.** Permute three actions, toggle a flag, add two to a count, and add one only
  if the flag is true. Cross both initial flags, counts −1 through 4, and all combinations
  of valid target, current graph and current visit. Of **576** cases, the **72** admitted runs
  give the original count plus two plus the flag at the conditional. That flag flips exactly
  when the toggle precedes the test. The other **504** stop before mutation. All start the next
  preview from unchanged design values. Validate the actual native timer, focus and rendering
  separately.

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

## VectorCraft products

At `98524ed58d7efe947d5ab7db386cf0527c9cff7c`, rechecked [T01–18](../../apps/vectorcraft.md#82-the-checked-rows)
against [the earlier study](../vector-fig.md) and [100 workflow checks](vector-workflows.md).
Pass 10 kept T02, T05, T06, T07 and T13 buildable on paper and moved T08 and T16 to loss
for **5/10/3** after D137. Pass 20 corrects T06 to loss for **4/11/3**. D59 requires a native
node even for one texture's painted mask. See the [two-texture test](vector-workflows.md).

- T01 and T07. The [pen guide](https://docs.astutegraphics.com/inkscribe/inkscribe-overview)
  distinguishes continuing from one selected endpoint from joining two paths. Select an endpoint
  by marquee, switch tools and hover. Repeat with its incident segment selected. The latter
  must never continue a path. A handle hit cannot restore a persistent set of control handles.
- T02. The [sketch guide](https://docs.astutegraphics.com/dynamicsketch/dynamic-sketch-overview/dynamic-sketch-panel)
  separates joining and trimming. Use [the native width projection](../../apps/vectorcraft.md#direct-selection-and-width).
  On a four-point stroke, physical sides of one and three points give factors 0.5 and 1.5.
  Keep the middle half of a straight path. A step at 0.375 maps to 0.25, then 0.75 on reversal.
  Reverse incoming and outgoing pairs and swap sides. Compare the two one-sided limits.
  Cancel after staging the second trim. Neither original path or pressure profile may change.
- T08. The [repair manual](https://docs.astutegraphics.com/vectorfirstaid/vectorfirstaid-panel)
  includes conversion to editable text. Compare two distinct characters with the same outline.
  Matching a known glyph does not enumerate the font's mappings or create editable point text.
  Preserve the paths on ambiguous recovery. T14 exporting a font still gives no installation right.
- T16. Native `crates/engine/src/cmd/fileio/screens.rs:1545–1565,1607–1620` distinguishes
  enumerating names from isolating artwork. `fileio/export.rs:337–362` can expose containing layers.
  Hide the parent of one requested layer. Refuse before preview or publication if isolation would
  expose it. Test PNG at two scales and cancel a batch. Putting raster bytes in SVG or PDF cannot
  prove isolated vector output.
- T03–04 retain their sampled subsets without live groups or plate proof. T05 tests the second
  contact after release and T13 a nonsingular projection.
  T10–12 lose durable point remapping, textured folds and rich motifs respectively. T17 retains
  local refresh only. Keep T09, T15 and T18 blocked for in-place save, live licensed books and
  foreign script execution.

For the straight-path width calculation, take integer stations 1 through 32. Choose every
ordered interval with increasing ends, every retained station including both ends, and left
and right factors independently from 0 through 3. Over **95,232** inputs, reversing the remapped
station agrees with its distance from the high end divided by retained length to within 10⁻¹⁴.
Forgetting to swap sides changes the factors in **71,424** cases. Curved arc measurement,
slope preservation and tolerance checks still need the native editor.

## Transfer checks

Use all six directed pairs of the three [static path endpoints](../../document-api.md#static-vector-transfer).
The following calculations and native counterexamples specify acceptance tests. No endpoints ran.

1. FigCraft `crates/doc/src/vector.rs:64–73,103–120,258–282,339–343` uses relative handles,
   region paints and a path conversion that can merge nearby ends. Send the open chain
   (0,0) → (1,0) → (0,0). Require three distinct vertices, two segments, no region and no
   closure. Repeat with the last point displaced by half the native merge threshold. A closed
   version needs an explicit closed flag. A branching region is refused.
2. DesignCraft `crates/doc/src/item.rs:53–57` maps inner to spread coordinates. VectorCraft
   stores absolute document points. For the map (20 − 1.5x, 5 + 0.75y), anchor (4,8) and
   offset (2,−4) give (14,11) and an absolute control (11,8). In a separate exhaustive check,
   combine identity, X reflection, quarter turn or shear (x+y,y), translations (0,0) or (20,5),
   scales 0.5, 0.75, 1 or 1.5, integer points in [−2,2]² and offsets in [−1,1]². In **7,200**
   cases the difference of mapped points equals the linear map of the offset and its inverse
   recovers the offset exactly. Translating that offset again fails all **3,600** translated cases.
   These are dyadic inputs. Challenge rounding, winding and paint conversion on the real readers.
3. VectorCraft `crates/engine/src/cmd/clipboard.rs:158–241,301–345,686–705` shows partial runs,
   inherited compound appearance and ID reuse after undo. Reject a fragment with an omitted
   dependency and a destination recreated under the old number. Repeat just below and above
   `transfer.value` including framing. No automatic file or clipboard fallback.
4. Enumerated all **120** orders of joint approval, two labelled release attempts, revocation
   of both grants and one adoption attempt. Early attempts fail without queuing. Release once
   after approval while active. Adopt only after release while still active. **30** orders
   release once, **8** adopt, none release twice. In the hosts, also lose the reply, restart
   the receiver, replay the same envelope, undo a successful paste and reopen. Require one
   durable consumption, no duplicate artwork, no source mutation and no residual live link.
   Repeat with one endpoint missing or a changed digest. Require zero releases.

A native same-document move retains ownership. A cross-document widget copy loses interaction
by explicit choice, or fails. A static path transfer never conveys author keys. An independent
file import keeps no authority to acknowledge, discard or reissue the source's pending work.

## DesignCraft products

At `3352c3c78dcbc194b4d59640c127bb1270b41b60`, all [twelve assessments](../../apps/designcraft.md#8-reference-plugins)
retain their earlier grades, **0/11/1**. D138 changes what a host must prove. See the
[100 inventory checks and manual sample](designcraft-workflows.md) separately. The earlier
catalogue synchronization, barcode and translation manuals were unavailable for this recheck.

**D1, D2 and D7.** At `crates/doc/src/datamerge.rs:171–186` the marker has no accepted row
value. `crates/doc/src/edit.rs:879–926` maps offsets and `crates/engine/src/lib.rs:1166`
calls marker synchronization. In `crates/engine/src/cmd/datamerge.rs:659–695` a lone matching
literal elsewhere can replace the lost target. Write two identical `<<Price>>` strings.
Replace the linked one with €10. Refresh to €12 after reordering rows. Only the first occurrence
may change, and the barcode must still belong to that row. Undo, save and reopen. Verify the
old accepted value, field keys and style evidence. With no second literal the original marker
path can drop the link altogether.

The native preview at lines 218–247 clamps the row number, replaces the live document and
advances its revision. Merge at 250–315 clears source data and opens a new document. Use
[the private trial](../../apps/designcraft.md#processors-providers-and-elements). Change one
recipient's graphic and force wrap on the last page. Reject overset or a late image denial
without changing selection, template, revision or previous edition. Repeat across a checkpoint
and a duplicate key on the next page. No live database write-back, unattended production
run or qualified streaming writer follows from this test.

For [range refresh](../../document-api.md#keyed-range-refresh) enumerated every base, local and
incoming string over `9`, `10`, `010`, `€10`, U+0065 U+0301 and U+00E9. Exact equality gives
**216** cases, six unchanged, 30 only local, 30 only incoming, 30 convergent and 120 divergent.
An ordinal or numeric comparison would confuse `010` and `10`. These are value checks only.
Change one interior style after preview and require a new diff. Refuse an ambiguous grapheme map.

**D6 and D9.** Native rows lack durable keys and each cell owns a story
(`crates/doc/src/table.rs:56–61`, `table/cell.rs:23–27,214–220`). The move at
`table/edit.rs:163–181` removes the row before inserting at an index. In A B C D, move B
before D. Passing the original index gives A C D B instead of A C B D. Over **572** distinct
ordered pairs in lengths 2 through 12 this fails 286 times, including 66 intended no-ops.
For lengths 2 through 7 take each stationary row and every nonempty ordered subset of other rows.
Walk the retained keys, emitting the moving list just before the destination. Subtracting the
number of removed predecessors from the destination index agrees in all **16,036** cases,
including 56 no-ops. Inserting at the unchanged index, even clamped, fails **13,152** times.
Test story identity and formatting after reopen. Refuse vertical merges, section crossings
and hidden writes. No general script execution or sheet formula parity.

**Other rows.** D3 compares ten pages padded to twelve for saddle output with two eight-page
signatures requiring sixteen. Native `crates/pdf/src/export/booklet.rs:45–70` covers saddle
and consecutive cases. Neither proves an editable imposed document. For D4 verify equation
metrics after font loss and keep multi-line math outside the atomic object. D5 requires an
occurrence for repeated parent text and cannot promise a cross-book destination. For D8 and
D11 check fonts and spot inks inside a linked illustration and verify the native tag tree in
the resulting PDF. D103 reads the entry's own staged bytes only. For D10 change quoted text
after local translation export and reject the stale import. D12 remains blocked. A local note
cannot enforce server checkout.
