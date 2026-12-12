# Motion contracts under review

12 December 2026 · API 4 proposal · EffectCraft `c365cc90aa69966e73eee78e0e95263078dd5b40`

## What changed since the recount

Use the independent [234-operation ledger](motion-recount.md#full-disposition-by-census-id) at
`436f928` as the starting set. Pass 07 carried its 176 compatible routes and five exclusions.
Apply the pass 20 correction to T03 after the table. Below are all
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

Pass 07 counted 176 + 17 + 33 = **226 routes**, one partial and seven exclusions. The five carried
exclusions are O08–O11 and U07. This is a delta against the original review standard. It does not
regrade 234 operations as working EffectCraft features. [Host §3](../../apps/effectcraft.md#3-document-api)
adopts the [motion family](../../document-api.md#71-motion) and separately generated
[host operations](../../document-api.md#motion-host-operations). In particular, queue editing and
promotion need new host wrappers. An app missing one withholds that operation.

**Pass 20 through D182 gives 225 routes, two partial and seven excluded.** Move T03 from route to
partial alongside F06. [Fragments](../../document-api.md#75-text) describe stroke and pair kerning.
The [SDK range patch](../../sdk.md#77-family-calls) changes face, size, fill and tracking only.
Select two runs with different strokes. Editing fill can preserve both strokes, but cannot set either
stroke or the kerning of one pair. Do not replace an entire keyed source to simulate an anchored patch.
T04 can still set a whole static `motion.text.source` fragment with paragraph attributes. C13 covers
typed expression links only. The broader product check also asks about name-only expressions.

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

## Building one effect

**EC002 and EC003, render study P06.** The [Builder manual](https://borisfx.com/documentation/sapphire/ae/general-info/)
covers branching, previewing a selected node, retaining unpublished settings, exposing animation,
editing a transition and reusing a preset. Its secondary mask and background inputs differ from
the two transition sources. This walkthrough exercises those distinctions with original arithmetic.
The manual establishes workflow requirements only.

### From package to draft

1. Register the entries below. `Level` is a pointwise raster effect with two f32 parameters, gain
   and lift. It multiplies linear premultiplied RGB by gain, then adds lift times alpha, preserving
   alpha. `Look` and `Cross` require `Nest` and `Anim`. They use `Source` and `FromTo` respectively. Require an
   animatable slot for the keyed test. The editor declares `common::OwnData` on its bound placement.
   The effect needs no peer layer. A variant reading a background layer must separately declare
   `Layers` with `media.read`. Never borrow that access from the editor.

```rust
fn plugin() -> Plugin {
    let children = [Nested::Own("level".into())];
    Plugin::new()
        .effect("level", Level)
        .effect("look", Look)
        .children(&children)
        .data::<Recipe>()
        .editor("workbench")
        .transition("cross", Cross)
        .children(&children)
        .data::<Recipe>()
        .editor("workbench")
        .page("workbench", Workbench::default)
        .slot(PageSlot::Workspace)
}
```

2. Run the proposed check, build and pack steps. Inspect the descriptor for one local child choice
   per parent, the placement data type and the separate editor. Install the same file locally and
   enable each needed entry in EffectCraft. A missing pair slot leaves Look eligible. A disabled
   editor leaves the host inspector. A disabled required child blocks the graph that uses it.
3. Place Look on an ordinary layer. Without a recipe show the input and the action to open the
   editor. This deliberate identity must remain editable. Never interpret a malformed or stale
   recipe as a new one. Reject a stale source-dependent recipe pending revalidation. With `Bound::Placement`, get the typed instance using the parent's parameter
   type. Recover its pending `Recipe` or initialize an empty one. The recipe has a `Compound`, typed
   edges from source or `ChildId` to named ports, a final mix with two ordered inputs and a weight,
   plus node positions. Fit the entire reply within the 2 MiB View `call.output`, even with room left in the 8 MiB draft.
   The node widget changes this data. It cannot execute a child.
4. Allocate A and B with `new_child_id`. Both target Level. Fix lift to 0 on A and ½ on B with
   `Setting` records. Allocate L with `new_published_id`. Add one `PublishedParam` with initial gain
   1 and targets (A, gain) and (B, gain). Give the parameter a user label. Require identical
   schemas. A fixed gain on B would conflict. Connect source → A, A → B, then A and B to the
   final mix, weight ¼ toward B. Stage the whole value using `placement.set_data(&recipe)?`.
   Dragging B ahead of A on the canvas must leave wiring and L unchanged.
5. Compile the saved edges in dependency order. Below is the resulting portion of the plan
   for this connected fixture. `a` and `b` are the resolved child keys. The host provides
   published values to the child plans. A branch reads the earlier result without evaluating A twice.

```rust
let nest = cx.require::<Nest>();
let src = g.read(inputs.source);
let first = nest.entry(g, a, &[("source", src)])?;
let second = nest.entry(g, b, &[("source", first)])?;
g.output(g.mix(first, second, 0.25))
```

6. Use `PreviewSource::Child { placement, node: b }` and switch back to `Placement`. On an opaque
   channel x = ¼ and a pending gain of 2 expect A = ½, B = 1½, final = ¾. The host applies
   coverage ½ once against x, yielding **½**. Do not clip the intermediate. Disable B by routing
   its outgoing edge to A. The covered result becomes ⅜. A disconnected required port or B → A
   cycle prevents OK. Reconnect, then Cancel. Export and autosave must still show the original
   input. Repeat and accept once. Undo must remove graph and controls together.
7. Animate L from 1 to 2 through native keys. Reopen and change B's private lift. Require the
   same keyed lane and a changed result. Rename L without changing the targets. Removing B changes
   the target set. Retire L intact and allocate a fresh single-target lane, or refuse on unresolved
   links. Dropping a keyed lane cannot free its number. Revoke during preview and discard the result.
8. Save a preset with animation enabled. Apply Replace on a different placement that already
   uses the same numeric ids for other nodes. Remap the typed edges and lane targets together.
   Preserve keys relative to the chosen anchor. Merge on incompatible wiring must fail. Verify
   the native document survives without this package. No implicit plugin enable on open. A failed
   child may show a marked fallback in the viewer and must block final export without an exact bake.

**Transition variant.** Pair adjacent layers over eight frames. Change the first two edges to
From → A and To → B, set both lifts to zero and the parent weight to `inputs.progress`. Use
three linear gain keys at the start, midpoint and end with values 1, 2, 1, including a boundary
key beyond the last displayed sample. Expected scalar result at p = i/8 is
`(1 + 2 min(p, 1−p)) × ((1−p)x + py)`. Frame 0 equals x. Test y at the separate endpoint.
At frame 7 a pair x = 0, y = 1 gives 35/32. No implicit mask, missing-side freeze or feedback
extension on the transition. Test an extra mask port on the **effect** variant with a declared
coverage input and a compatible child. Declare this additional child target before building the variant. A child mask changes its branch. Outer placement coverage
still belongs to the host. Reject a colour image wired directly to a coverage port.

**Built-in variant.** Add the pinned `ec.blur.gaussian` offer to Look's child list. Use
`blurriness` 8, `dimensions` 0 and `repeatEdge` false. At unit scale require σ = 4 and 12 px
padding on an ordinary layer (`crates/effects/src/misc.rs:13–38,811–824`). Recompute the footprint
at half scale. An alias or changed evaluator digest fails the binding. No arbitrary third-party
child, independent child stream or intermediate pixel readback. Reserve the whole expansion within
`plan.graph` and `nest.depth` (four child levels). Validate the 513th active plus retired lane as
an overflow even if the inspector only shows one.

**Finite checks run.** Used child ids (11, 22) and (501, 72), both storage orders, both connection orders,
the second operation enabled or bypassed, x in {−¼, 0, ¼, 2}, three
gains {1, 1½, 2}, five quarter-step weights and coverage {0, ½, 1}. Round-tripped the fixture
through plain JSON and compared evaluation by id against direct substitution in 2,880 cases.
Indexing by storage order changed 928 results. Checked the transition equation on all 16 ordered
input pairs at nine sample times, including the endpoint. These calculations do not exercise
the proposed codec, editor, image kernels or GPU. The numerical branch test uses outer coverage
only. The extra port and built-in variant still need host proofs.

**Preset remap check.** In a second plain-data fixture start with node ids 1 and 2 and lane 1.
Replace into an unrelated placement with the same numbers in use. For both storage orders, shift
node and lane definitions by the receiving high-water mark (2, 11 or 100). Move linear keys
at relative ticks 0 and 4 to anchors −4, 0 or 7 within the admitted span. Independently omit
or perform each of seven reference shifts, two edge ends, two mix ports, two gain targets and
one track owner. Resolve only against the new active definitions. Of 2,304 combinations, 2,286
left a stale reference. All 18 complete mappings agreed with the five expected unmasked samples
for x = ¼ and weight ¼, in order 96, 117, 140, 165 and 192 divided by 256. This tests the
reference set and anchored arithmetic. Atomic rollback and preservation of retired tracks still
need the host codec.

## Temporal history

**EC008.** The [feedback manual](https://borisfx.com/documentation/sapphire/ae/feedback/) describes
both a maximum step control and restart on a repeated or skipped request. The
[general guide](https://borisfx.com/documentation/sapphire/ae/general-info/) discusses version
differences and sequential rendering caveats. Test two explicit Craft effects. Neither promises
compatibility with a traversal-dependent restart or exact vendor pixels.

| Route | What the author supplies | Expected behavior |
|---|---|---|
| Finite trail | `Req<Temporal>`. On a 24 fps identity map read the current source and up to 15 earlier `temporal.frame(g, input, -i)` images from the same stack prefix. Stop at origin. Fold oldest to newest from clear with equal weights for prior state and current input at each step. | Random order works without a checkpoint. All 16 inputs fit `temporal.samples` (32) and the 15/24 s reach fits `temporal.window` (±10 s). Count real interpolation brackets before admitting other maps. Refuse an unrepresentable strict span before clamping. |
| Recursive trail | `Req<Feedback>` and `.feedback(Origin::PlacementStart, Step::Frame, 1, 2)`. One step per integer layer frame. Checkpoint every second completed step if admitted. | One previous output suffices for unbounded causal influence. The eight-output limit bounds lag, never the age of contributing light. Exact seek requires the verified prefix. |

```rust
let feedback = cx.require::<Feedback>();
let prev = feedback.history(g, 1, Initial::Clear);
let next = g.mix(g.read(inputs.source), prev, 0.5);
feedback.keep(g, next);
g.output(next)
```

Use a red impulse at frame 0 followed by black. Before coverage, frame 15 is 1/65,536 on
both routes. Frame 16 is zero on the finite trail and 1/131,072 recursively. Compare exact
dyadic values on the reference path. A loose image tolerance can hide this error. Set the outer
mask to zero at frame 1 and one at 2. The displayed red at 1 is zero. The recursive input at 2
is still ¼, giving ⅛. Reusing the displayed frame as history fails this test.

Request 5, 2, 5, then concurrent crops of 4. For a cold 5 evaluate 0 through 5 exactly once.
If only post-step 1 survived, continue with 2. If only state 5 survived without its displayed
image, restart strictly earlier. Cancel between two tiles and retain the last complete step.
Change an upstream hold at 3. Keep 0–2 and rebuild from 3. Change a linearly interpolated endpoint
instead and invalidate back to the first changed sample. Repeat after eviction, reversing the
source map, losing the device and reopening. A changed origin or incompatible path starts a new
prefix. Cache eviction can cost time and cannot change the picture.

**Finite checks run.** For all 64 six-frame binary inputs, all 64 binary outer masks, each single
input flip k, six requested steps n and seven pre-edit checkpoints c (−1 denotes origin), compare
resumption with the direct sum `Σ x[i] / 2^(n−i+1)` for i from 0 through n. Use c only if c ≤ n
and c < k. All 1,032,192 state comparisons agreed. Ignoring k caused 229,376 mismatches. Feeding
displayed pixels back caused 270,144 output mismatches. In 22,464 cases c = n was valid but
the stored state alone differed from the displayed value.

**Resource check.** One uncompressed 3840 × 2160 RGBA32f image takes 132,710,400 bytes
(126.5625 MiB). Two lag images alone take 253.125 MiB. Three exceed the default 256 MiB
`store.index`. Eight take 1,012.5 MiB before the next output or scratch. Retaining 32 or 4,096
whole images would cost 4,050 or 518,400 MiB. Apply the [admission and replay rules](../../compute.md#7-cpu-kernels-and-simulation).
A skipped checkpoint affects latency. A live set too large for any admitted schedule fails explicitly.
