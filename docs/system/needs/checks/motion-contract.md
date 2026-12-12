# Motion contracts under review

12 December 2026 · API 4 proposal · EffectCraft `c365cc90aa69966e73eee78e0e95263078dd5b40`

## What changed since the recount

Use the independent [234-operation ledger](motion-recount.md#full-disposition-by-census-id) at
`436f928` as the starting set. Keep its 176 compatible routes and five exclusions. Below are all
17 disagreements and 36 partial routes, each counted once. A route means the two API chapters
describe a way to supply the inputs and identify the result under stated conditions. Every route
still needs the negotiated offer, generated types and an adapter test. **Zero app proofs.**

| Prior | IDs | Result | Author operation and distinguishing check |
|---|---|---|---|
| D | P06, V11, K04 | Route | [SDK §7.2](../../sdk.md#72-reading) already has separate replace and delta edits. Remove one visible target while retaining a hidden selection. Reject a replacement that would clear it. |
| D | K03 | Route | Page heterogeneous `KeyTarget` rows, pin across pages and resolve a typed curve only after checking its field. |
| D | C12, C13 | Route | `Deep(CopyOptions)` with nested traversal on and footage off. Two references copy one child. Test rewrite and keep with a second outer instance. |
| D | L12, L13 | Route | `tx.motion()?.parent` accepts a draft layer or no parent. Exercise both pose choices. A singular compensated inverse must fail the whole command. |
| D | P07 | Route | Read availability plus a display-only relative source under the matching folder grant. Without it return no relative name. Absolute paths stay excluded. |
| D | P14, O04 | Route | `tx.relink(asset, &file, expected)` and `pick_folder()`. Cancel or change the file after selection and leave the previous digest intact. |
| D | T06 | Route | Compare `cx.fonts().installed()` and `resolve_id` on two equally named faces. Retain the missing saved id across substitution. |
| D | F04 | Route | Bind the host's projected parameter by schema key with scoped document operations. A published lane may animate. The same grant cannot read the private graph. |
| D | A03 | Route | D122 already covers ordered bound sample frames. A different layer or composition mix requires `media.read`. Reject a page crossing a hidden gap. |
| D | Q02, Q17, Q19 | Route | [Stamped queue](../../sdk.md#710-the-render-queue) and retry check below. Return a draft row, never a destination grant. |
| P | K01, K05–K19 | Route | [Key editing](#editing-keys) plus the contour test for K17. A same-tick replacement must lose the deleted key's identity. |
| P | X03, X08, X12, X15 | Route | Supply the occurrence to `expression` and `Binding::Input`. Two instances sample a ramp at t and 10−t. At root time 2 require local 2 and 8, then offset +1 locally to 3 and 9. Rename, copy and change one override. Never substitute the first occurrence. |
| P | S05, S12, M02 | Route | Use `shape.vertices` and `shape.select-vertices` with topology evidence. Rebuild with `motion.contour`. Rotate a closed four-anchor path by one. Segment 0 becomes 3, retaining cubic parameter ¼, radius and tension. Refuse stale feathers and a non-hold morph to an open contour. |
| P | C01, P11 | Route | Stage a new composition and placeholder together. At 30000/1001 fps one frame takes 23,543,520 processor ticks. On that grid one frame at 29 fps leaves remainder 14. Reject the inexact pair before publish. |
| P | L23 | Route | `can_remap` distinguishes a control layer and footage. Enable, locate the fixed child with `tx.child`, key it, disable and re-enable. Preserve authored endpoints. |
| P | L29 | Route | Capture, store in the project, close and reopen, find the fragment by saved link, open and remap every required slot. Refuse incomplete mappings. Separate file exchange remains outside this route. |
| P | X10 | Route | Recover `authored()?.bake` after restart. Editing even one generated key prevents restoring the multi-property record. |
| P | T09 | Route | In the multiply profile evaluate four logical units after amounts ½, 1, 1, ¼. Return (index + 1) / count from the second selector. Expect ⅛, ½, ¾, ¼. Verify incoming values separately. |
| P | G05–G07 | Route | Publish after instancing. Change one value and one media link separately. Restore one, promote the other after review, reject a stale master and preserve a third detached use. |
| P | U08 | Route | `cx.buttons()` distinguishes two profile keys with the same operation and different arguments after restart. Schema drift blocks activation. |
| P | F06 | Partial | Preserve sealed values on open, copy and save. The descriptor is read-only. No API 4 replacement, decoding or adoption even for equal codec versions. |
| P | F01, O03 | Excluded | No full installation inventory or dispatch by numeric menu id. Show offered effects and declared typed commands only. A disabled installation must be indistinguishable from absence here. |

**Reconciliation:** 176 + 17 + 33 = **226 routes**, one partial, seven exclusions. The five carried
exclusions are O08–O11 and U07. This is a delta against the original review standard. It does not
regrade 234 operations as working EffectCraft features. [Host §3](../../apps/effectcraft.md#3-document-api)
adopts the [motion family](../../document-api.md#71-motion) and separately generated
[host operations](../../document-api.md#motion-host-operations). In particular, queue editing and
promotion need new host wrappers. An app missing one withholds that operation.

## Editing keys

The [interpolation guide](https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/animation-keyframes/keyframe-interpolation.html)
distinguishes the incoming and outgoing sides. The [speed guide](https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/speed-between-keyframes/speed.html)
restricts roving to interior spatial keys. The [instance guide](https://helpx.adobe.com/after-effects/desktop/motion-graphics/essential-properties/essential-properties.html)
motivates linked and detached controls. These describe user actions. The identity and refusal rules
are our design. See [EffectCraft §3.2](../../apps/effectcraft.md#32-family-operations) for native conflicts.

1. Register a command with `motion::SelectedKeys` and `motion::EditEase` under scoped document read and
   edit. Capture the selection epoch, editor and document revision. Use the [paged command](../../document-api.md#b-ease-adjacent-selected-keys)
   on 513 consecutive manual cubic scalar keys. Split after 512. Pair 512 with 513 by reciprocal
   adjacency. Withhold one intervening native key in another run. Its two selected neighbours must
   stay independent. The 512 pairs yield 1,024 side patches, exceeding `draft.steps` (1,000)
   as single edits. Send one list under `draft.bytes` (8 MiB) by span, including the boundary pair.
2. For value or mode changes require the additional curve read and key write operations. From
   `node.source(prop)?` take `Source::Animated(curve)`. Read `motion.keys(curve, span)?` in its
   native clock. Pin retained rows. Save A with `motion.save_key`. On a different fixture A@10,
   B@20, C@30, move A to 20 and B to 25 by resubmitting both full records with ids in one
   `Upsert`. Insert D@10 in the next draft step. Add its draft id to selection. The stationary
   key C keeps its muted flag and label. A time-indexed sequence of individual overwrites loses B.
3. Check the sealed result, then publish one history entry. Undo removes D and restores selection.
   Redo, save, close, reopen without the command. Inspect the native curve. Re-enable the command,
   resolve A under a fresh grant and require tick 20. Delete A and insert E@20. The old link cannot
   resolve E. Reject B→30 against stationary C, a locked last curve, expired selection, an out-of-scope
   auto adjustment or a final roving collision with **zero** published changes.
4. For a 0→12 scalar segment lasting two seconds, slope ½ gives speed 3 units/s. Double duration
   about the first key with `keys_scale` and expect 1.5 at unchanged influence. For reversal submit
   explicit full records with reflected times, swapped sides and negated signed speeds. On a spatial
   path swap relative tangents and retain unsigned speed. Hold has no speed. Inspect both sides and
   samples before and after reopen. A value-only update must preserve every other field.

**Finite checks run.** Enumerated all 3⁹ curves of hidden, unselected and selected keys. For each
nonempty split of selected rows across two pages, compare the pinned seam against adjacency in the
full curve. Across 39,878 splits there were 58,320 genuine pairs including 17,496 across a boundary.
Pairing filtered neighbours would add 59,266 false pairs. For three occupied ticks out of five,
choose one stationary and assign both moving targets independently. Of 750 cases, 360 succeed
(including 30 swaps), 270 hit the stationary tick and another 120 merge moved keys. These counts
check the rules independently of any lease implementation.

## Render retries

In one transaction enqueue a composition with batch token `r7` and a saved destination. Patch the
waiting version to add a second output with a separate destination. Start only the reviewed version.
Run A fails on the second output. Finish its terminal bookkeeping before retrying as B. Delay delivery
of A's failure until B completes. Recover from a lost notification with `motion.runs()`. Expect two
stamps even with equal row, batch, composition and queue version. Match each file and failure by
stamp plus output id. Never import a failed output. A rejected final stage creates no row or file.
A bounded ordering check interleaved two four-notice sequences in all 70 order-preserving ways.
Grouping by run always gave four notices per run. In 35 orders the earlier attempt delivered last.
This tests delivery correlation only. Runs on one row do not execute concurrently.
