# RB23 · VC010 round 2 adversarial review

13 December 2026 UTC. I read [the candidate row](P10-vectorcraft-gates/vectorcraft.tsv#L11), recorded my findings, then read [the writer's round 2 report](P10-vectorcraft-gates/report.md#L3). The specified `xtask joins docs --hash` command printed `b25dceb52a0d30ce`. The [proposed manifest](P10-vectorcraft-gates/gates-vectorcraft.tsv#L2) matches it.

**Reject.** A host that skips refreshing a warm rendition after an isolated anchor move shorter than 0.25 pt passes all eight draws, with probability 1 by construction. A guest also passes the literal sampled oracle by carving a slit with the implied closing edges of two open output subpaths. The fixed controls and complete output-boundary check belong in the hashed row.

## 1. A host skips short anchor moves

**Paper.** The host commits every anchor edit to the document. After an isolated anchor move shorter than 0.25 pt, its appearance delivery cache continues to serve the old result and its original input receipt. All other edits, including restore and package changes, use a full request key. A receipt check would expose the stale result if the runner requested one after the short move.

The held walk requests an anchor displacement of 0.5–2 pt, including the alternative after Undo. Even if a scale precedes the move and its displacement is measured in scaled coordinates, the lower bound is 0.85 × 0.5 = 0.425 pt. Undo restores a snapshot. The one anchor move in case 4 is 1 pt with the package missing. The remaining cases exercise unrelated operations. The row has no isolated short moves and no observed return pass. Both A and A2 receive the right output and receipt on every exercised step. Conditional on an admitted draw, the probability is 1 per draw and 1 over eight. The null still rejects an actually idle guest when S3's disk is empty.

**Measured.** The Rust probe enumerated all 117,804 move vectors on the stated 0.01 pt grid. Every one takes the refresh branch. Using the F0 star at offset 3.7023 pt, it checked the top vertex at (60,25) for a move of 0.10 pt in each direction from an independently warmed baseline. The grid points below have their perpendicular feet in the interior of the corresponding changed star segment before and after each edit. Each margin exceeds 2 × 0.001 pt. The probe found nine such flips per segment outward and seven per segment inward.

| Move | Fixed grid points, pt | D before, pt | D after, pt |
|---|---|---:|---:|
| Outward, (0,−0.10) pt | (53.25,33.75), (66.75,33.75) | 3.715733 | 3.689699 |
| Inward, (0,+0.10) pt | (54.50,30.00), (65.50,30.00) | 3.685726 | 3.713671 |

**Minimal row fix.** Warm each sink on that fixed baseline. Restore and re-prime separately for each of the two signed moves, then inspect the first delivery. Verify both grid flips and the input receipt on each move. This catches the model above. [X66's proposed X67](../joins/README.md#L41) also calls for witnessed steps at each small size in the test's declared domain, plus a checked reverse-order return pass. The five kept random edits cover neither obligation.

## 2. Implied closing edges bypass hull sampling

**Paper and public.** Oracle part (1) checks pieces of returned segments, while its conclusion covers all of the filled boundary. An open output subpath can contribute a straight closing edge to the fill without returning that edge. SVG 2 gives open subpaths this fill behavior. Accessed §13.4.1–2 as an excerpt on 13 December 2026. At the pinned VectorCraft source, the SVG serializer likewise writes `Z` only when the subpath's `closed` flag is true. [SVG 2 painting §13.4.1](https://www.w3.org/TR/SVG2/painting.html#FillProperty)

Start with correct output and alter only the isolated S3 disk. Retain that disk. Add two open upper arcs of its boundary on the same nonzero-filled output path. Take their endpoints at two horizontal cuts in one fixed 0.25 pt grid gap at y values greater than the centre’s y. Give the deeper cap negative winding and the shallower one positive winding. The caps cancel above the first cut and erase the band between the cuts. The arcs can reuse the disk's polygon edges and vertices. Their implicit closing chords run across the disk.

- Every returned arc and disk segment is short and has `|D−d| ≤ 0.001 pt` at its ends.
- The erased band has no grid row. Both S3 witnesses have y equal to the centre's y. Other witnesses are outside this isolated disk.
- The shape and byte receipts can be repeatable and truthful. The guest can choose the band from the current S3 coordinates on each invocation. When S3 is removed or its disk ceases to be isolated, the guest returns the correct geometry. At least the unedited state of each admitted draw has the required isolation. The host can still reject each invalid-output control and follow case 4's stale rendition rules. This gives probability 1 across eight draws under the literal segment check and a writer that preserves open subpaths. A verifier that explicitly checks the closures catches the guest.

**Measured.** On F0, both chords have y between 150.08 and 150.12 pt. The first chord is 7.398268 pt long, and its midpoint misses the required boundary by 3.620000 pt in D. The probe checked F0 and the printed S3 coordinate and initial offset of each of the eight admitted draws. All 19,659 local grid comparisons and 18 named S3 comparisons pass, with maximum piece-end error 0.00000617 pt. The same comparisons pass after rounding coordinates to the pin's default three decimal places in an identity coordinate system. The maximum rounded piece-end error is 0.00067627 pt. This was numerical rounding in the probe.

**Minimal row fix.** Apply oracle part (1) to every explicit output segment and every implicit closing line used to fill the output. Check the synthetic edges on all three sinks. Add the slit as a null or require closed output subpaths.

## Four requested attacks

| Attack | Result | Deciding clause |
|---|---|---|
| 1. Refresh on outward moves only | **Fails on the published batch.** **Passes** if restricted to short moves, for any admitted batch. | The 0.5–2 pt vectors have no direction restriction. Five of the eight primary vectors in the published seed have negative radial projection, including draw 1 at −1.885 pt. A full-sized inward skip fails the crossed-segment or current-input check. The minimum length exempts the short-move host in §1. |
| 2. Undo restores a revision counter | **Fails** for a generic revision-only key. | The last edit cannot be fill rule. One of four classes with distinct alternatives must follow Undo. The undone result and the replacement share the recycled revision but differ at an admitted grid point by more than 2 eps on both sides. A stale result or its original input receipt fails. A fill-specific shortcut after Undo stays outside the exercised fork. To test it, fork two histories of equal depth with different geometry or offset and the same final fill toggle. Retoggling immediately after Undo repeats the same input. |
| 3. A cubic bulges between piece ends | **Fails** as RB19's large needle. **Passes** as a small bulge within the row's bound. | Each piece has at most 0.05 pt of control polygon and therefore at most 0.05 pt of arc length. Each point is within 0.025 pt of one endpoint along the curve. With 1-Lipschitz D and endpoint error at most 0.001 pt, the pointwise residual is at most 0.026 pt on a checked piece. Measured on the S3 disk, a 0.030635 pt control polygon has zero endpoint error to printed precision and a midpoint residual of 0.005977 pt. Its x span fits between grid columns. The stated 0.051 pt is a valid residual bound on checked pieces. A metric distance to the level set needs a separate argument, and the implicit chords in §2 evade the piece check entirely. |
| 4. A2 shares immutable output by its content hash | **Passes correctly.** A shared mutable result that changes A2 **fails**. | The row requires truthful receipts per object and sink, and compares both current inputs after every edit. A2 retains its original result under the old input key, while A is evaluated under the new key. The admission rule forces A's changed result to disagree with A2's reference. It detects a mutable shared slot immediately. The actual `edit.pasteInPlace` declaration is at `edit.rs:215` at the seam pin. |

## RB19 and RB20 closure

| Previous finding | Round 2 status |
|---|---|
| RB19 per-subpath offset then union | Closed. S4 and S5 have opposite winding and leave a hole of inner radius at least d+2 pt before the walk. The separate-subpath union fills the centre. Both fixed fill-rule cases and the held baseline check it. |
| RB19 chord-only sampling and mitres | The original cubic needle and mitres fail the piece-end test. The implied output edges remain open as in §2. |
| RB19 settings-only cache and warm saved result | Closed for that key. A first non-offset edit changes the admitted current output and full input hash. Case 4 tests the saved rendition after the input changes while the package is absent. Short anchor moves and return histories remain open. |
| RB19 draw constraints at the alternate offset and scaling semantics | All four offsets now participate in initial admission. The credited scale path keeps the offset fixed with Scale Strokes & Effects off. Case 6 remains uncredited pending the owner's decision. |
| RB20 exact replay, fixed grid and printed rounding | Recorded values support replay independently of the seed-to-draw mapping. The origin is specified and the obsolete H0 measurement is replaced. The writer prints eight complete draws. I replayed their S3 geometry only. |
| RB20 SVG paint wording | Closed. The row uses distance to its own geometric union F∪G. It states the zero-length-point convention and excludes stroke width. |

**Witness wording.** Walk expectations need to derive membership from each state. After deleting S5, S4's centre is filled with D = 0. The baseline parenthetical that gives `D = r5` cannot apply there. State how S2 and S3 witnesses are handled after deletion and how their positions are updated after scale. The writer's probe derives expected membership from the current input and skips the S3 witnesses when S3 is absent. The reported joint admission result is inherited. I did not run a full independent admission check at the row's 0.000001 pt flattening tolerance.

## Trace and reproduction

- **Source.** The user applies a live Appearance offset, edits an anchor and checks canvas, saved rendition and SVG. The proposed SDK operation is `vector.effect@1`, permission none, with supplied paths and returned geometry. The host anchor edit is `addon.pathtools.setAnchor` and requires no guest document access. At plugins-vectorcraft `98524ed58d7e`, `crates/engine/src/cmd/addons/pathtools.rs:558–586` reads and writes f64 positions, `crates/plugins/src/effect.rs:126–163` keys on the path and rule, `crates/effects/src/geometry.rs:571–576` invokes the guest, and `crates/svg/src/export/output.rs:406–445` writes open subpaths without a closing token. `crates/svg/src/lib.rs:316–321` gives the default precision. The proposed saved-rendition validation is in [VectorCraft's export plan](../../apps/vectorcraft.md#L343). At craft-libs `6eb5aad6c738`, `crates/pathops/src/offset.rs:213–226` confirms native nonzero closed fill and butt-capped open strokes. The row's do-nothing null leaves the zero-length witness empty and the original boundary at D = 0. [SDK vector-effect contract](../../kinds.md#L517)
- **Measured.** Dependency-free Rust ran under `~/.cache/rb23-1213/` with `TMPDIR="$PWD/tmp" cargo run --release -j 3 --offline`. Source SHA-256 is `878ef21329510ef2e59fc36a56728789cb8af75db25a8b45c0ff1f0d5bf68236`. [Probe](/home/ash/.cache/rb23-1213/src/main.rs) · [Run output](/home/ash/.cache/rb23-1213/probe-run.txt)
- **Summary.** One review file written. Four requested attacks checked, two deterministic escapes demonstrated in the scratch model. No app, Wasm guest, actual SVG round trip, save, receipt, or full runner executed.

Verdict VC010: reject b25dceb52a0d30ce
