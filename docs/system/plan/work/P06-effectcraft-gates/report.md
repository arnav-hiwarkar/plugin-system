# P06 · EC-R1 on AE029

## Round 14 by the lead (19:35 UTC)

[CV20](../CV20-gates-confirm.md) and [CV21](../CV21-gates-confirm.md) rejected round 13 and judged the X68 stop condition unmet. Round 14 (AE029 364e9f9bf3450f42) adds:

- **Both sides of the tile corner.** The faint witness runs at (ku−1,lv−1) and at (ku,lv), so it is read across a tile boundary in all eight directions (CV20 and CV21 independently found guests wrong only for faint samples from a later tile).
- **A forced binary16 tie.** Each plate holds one opaque sample of exactly (0.5+2^-12, 0.5+3·2^-12, 0.5+2^-12) (CV21: a ties-away packer passed 6 of 8 variants).
- **Packing order.** The pinned `finite` step runs after binary16 packing and again on disk reads; a reopened hit is linked to its original float capture (CV20; the lead confirmed `F16Frame::from_image` at the pin).

The joins report on scratch r34 equals the baseline, and seams verify 780. Reviews: CV22 and CV23.

## Round 13 by the lead (19:21 UTC)

[CV18](../CV18-gates-confirm.md) and [CV19](../CV19-gates-confirm.md) rejected round 12, and CV19 judged the X68 stop condition unmet. Round 13 (AE029 cca99cf8328988a5) adds:

- **Tile-corner witness.** The faint impulse moves to one sample before an interior tile corner, so guests wrong across either seam axis fail (CV18 and CV19 each found the guest the one-axis wording missed).
- **Preview capture.** The f32 capture is at cpu_frame (ui-egui/src/frames.rs:936–942); disk-cache hits survive reopen, so captures persist across processes; binary16 rounding is to nearest with ties to even and subnormals kept, after the pinned finite step (CV19).

The joins report on scratch r30 equals the baseline, and seams verify 780. Reviews: CV20 and CV21.

## Round 12 by the lead (19:07 UTC)

[CV16](../CV16-gates-confirm.md) and [CV17](../CV17-gates-confirm.md) rejected round 11, and CV17 judged the X68 stop condition unmet. Round 12 (AE029 6340a6d39655447b) adds:

- **Border padding.** As PR071 (CV16).
- **Witness across a tile seam.** Full-mask P0 runs once more with the faint impulse one sample before an interior tile boundary (CV17: a tiled guest dividing a dim cross-tile contribution by one tap erred by 0.000119985 there and by 0 inside a tile).
- **Preview capture point.** The adapter's pre-packing f32 composite is compared within 1e-5, and the delivered CpuF16 frame, cached deliveries included, must equal it rounded to binary16 (CV17 finding 3; ui-egui/src/frames.rs:2041–2069, frames/f16.rs:39–50).

Two of these clauses rest on what the runner itself observes; [RN1](../RN1-runner-observables.md) specifies those observations. The joins report on scratch r26 equals the baseline, and seams verify 780. Reviews: CV18 and CV19.

## Round 11 by the lead (18:55 UTC)

[CV14](../CV14-gates-confirm.md) and [CV15](../CV15-gates-confirm.md) rejected round 10. CV15 judged that after its three one-sentence fixes nothing else lies outside the declared uncredited classes. Round 11 (AE029 831039c554b7fe4b) adds:

- **Fixed plate-0 values and range.** The reserved grey is exactly 0.95 in red, green and blue. The credited range is stated per channel: red and green from −0.5, blue from 0, green and blue to 0.95, red to plate 0's largest impulse (CV15 finding 2's reading of a shared range).
- **Near-zero witness.** One plate-0 impulse, an exception to the 0.5 grid, has level f32(1 + 1.35e-4/s_0), read in P0's full-mask runs. Errors that never exceed 2e-5 are uncredited (CV15 finding 1).
- **Translations from covering states.** Both isolated translation steps repeat from each of the five covering states, with the bits read as A, B, opacity, edge, feather and the grey move, restoring and comparing between moves. This adds ten moves per sink and route (CV14).

The joins report on scratch r22 equals the baseline, and seams verify 780. Reviews: CV16 and CV17, which also make the X68 stop-condition call.

## Round 10 by the lead (18:39 UTC)

[CV12](../CV12-gates-confirm.md) and [CV13](../CV13-gates-confirm.md) rejected round 9. Round 10 changes:

- **EXR floor:** EXR exports compare against the reference with colour floored at 0, as the pinned writer does (crates/export/src/lib.rs:435-440). In-memory planes and preview keep the signed check.
- **Endpoints:** plate 0's negative samples are exactly −0.5.
- **Effect-based admission:** a draw is admitted only if the returned red at the negative-red sample stays below −2e-5 on every plate in every walk state, so a guest that floors output red at 0 fails.

Reviews: CV14 (admitted and weakest legal draws) and CV15 (correctness and the X68 stop condition). Validation on install: joins report unchanged, seams 780, products exit 0.

## Round 9 by the lead (18:29 UTC)

[CV9](../CV9-gates-confirm.md) and [CV11](../CV11-gates-confirm.md) rejected round 8, and [MX2](../MX2-mx1-challenge.md) found an undefined Undo fallback. Round 9 changes:

- **Feather:** the six edge steps also run at 2 px feather.
- **Range:** negative-red and negative-green samples beside an impulse. The credited range runs from −0.5 to the largest level presented.
- **Translation:** two single-axis steps, (−1,0) and (0,dy).
- **Covering array:** the six edge steps repeat from five more states (110011, 101010, 100101, 011110, 011101 over the other walk classes in list order), so every pair of classes takes all four value pairs. Three-way interactions and edit adjacency are uncredited.
- **Order and return:** the order is redrawn until its last class has a third value. The return pass skips classes already at baseline, and every other return step must change the output.

Reviews: CV12 (admitted draws and the round-9 seed) and CV13 (correctness). Validation on install: joins report unchanged, seams 780, products exit 0.

## Round 8 by the lead (18:14 UTC)

[CV7](../CV7-gates-confirm.md) found a PR071 cached entry plane that is wrong where the mask hides it. [CV10](../CV10-gates-confirm.md) rejected round 7 for three reasons. A host that repaints 1–2 px edge moves in only one direction passes with probability 1. PR071's 0.5-grid levels let a half-precision guest pass. More independent draws cannot catch a fault whose trigger the text never issues. Round 8 (AE029 ff6034b78c9d4766) adds fixed witnesses under X67 amendment (9):

- **Lit row:** each plate has a full-width row (red continuous in (1,1.5], alpha 1), at least 3 px from other non-clear samples and witness rows, so every edge move changes every crossed column.
- **Edge steps:** six isolated steps (1, 2 and 3 px, inward and outward), each from the restored baseline, each admitted only if every crossed column changes.
- **Undo and return:** the Undo step applies a third value that the class has not held (or a second Undo where the class has no third value), then a return pass restores each class in reverse drawn order.

Reviews: CV9 (admitted draws and the round-8 seed) and CV11 (adversarial). Validation on install: joins report unchanged, seams 780, products exit 0.

## Round 7 by the lead (17:56 UTC)

[CV8](../CV8-gates-confirm.md) rejected round 6 because a host that refreshes only the first column crossed by an edge move is exact on sparse draws. [RB15](../RB15-tp-review.md) showed that a revision counter restored by Undo can collide. Round 7 changes:

- **Edge step:** an isolated inward 3 px edge step must change each of the three removed columns of the masked input X, admission is measured on the final composite after translation and crop, and intermediates are compared with their own references.
- **After each restore:** the first delivery is compared.
- **End of the walk:** an Undo, then a different drawn value of the undone class.
- **Draws:** the runner executes eight independently admitted draws, and all must pass.

New hash: `7bf3958da60c03da`. The manifest names CV9 and CV10.

## Round 6 by the lead (17:49 UTC)

[CV5](../CV5-gates-confirm.md) and [CV6](../CV6-gates-confirm.md) rejected round 5. Round 6 makes these changes:

- **Admission check.** A draw is admitted only if all 448 one-edit transitions of the walk change the independent reference by more than 2e-5.
- **Per-sink restore.** Before each sink, the pre-walk inputs are restored. Receipts name their sink, and no other sink's hit counts.
- **Closed input list.** The row states the seven walk classes as its cached inputs. Every other input is held at a stated value and is uncredited for cache coverage.
- **AE029 specifics.** The grey block lies at columns m−6 or less, inside the mask in every state. Its move changes B's full input but keeps A's 2×2 means. The edge step moves inward, to x<m−e.

The new hash is `b21247b945ff9a0e`. The manifest names CV7 and CV8. CV7 supplies the round-6 feasibility seed.

## Round 5 by the lead (17:35 UTC)

[CV4](../CV4-gates-confirm.md) rejected round 4. This was the third round in a row where a cache omitting one untested input passed. Round 5 replaces the enumerated edits with the proposed X67 edit walk. After a primed, receipted warm hit, each sink independently applies seven kept edits, one at a time and in seeded order, with a whole-plane comparison after each. A refusal fails a step, and every reuse binds the SHA-256 of the full current input. The walk runs on the zero-rotation two-placement stack. Its edits are A to a″, B to b″, opacity w″, edge x<m+e, feather 2 px, translation (−1,dy), and a reserved-grey move through layer.replaceSource. The new hash is `b8ef3828534c7cb1`. The manifest names CV5 and CV6.

## Round 4 by the lead (17:25 UTC)

[CV1](../CV1-gates-confirm.md) accepted `6b36db4aa635abf7` as a feasible draw. [CV2](../CV2-gates-confirm.md) rejected it. A stacked host passed because B's cache ignored A: after an upstream-only change, B reused its old plane. Round 4 adds this to C2: change only B to 0.50, then change only A to 0.25. After the A change, B must dispatch afresh on A's newly returned plane. A reads (0.25,0.25) at (25,24), and B reads (55/72,61/96). It adds this to H: at the zero rotation, change only A to a′=s_((n+2) mod 3) with B fixed. B must dispatch afresh, and the probe must read a′/9+b(1+2a′/9)/9. It adds a null outcome: a later placement reuses its plane after an upstream-only change. The new hash is `b27ea5eeedc46c1a`. The manifest now names CV3 and CV4, so `--gates effectcraft` fails until both of them accept this hash.

## Installed by the lead · round 3 (16:48 UTC, 13 December 2026)

AE029 is installed in [joins/effectcraft.tsv](../../joins/effectcraft.tsv) as `paper+converted`, hash `6b36db4aa635abf7` after the RV9 amendment below, named by E4, E6, E7 and E8 under EC-R1 in [gates/effectcraft.tsv](../../gates/effectcraft.tsv). Round 2's proposal files were removed; git history holds them. Round 3 closes the points from [RV7](../RV7-p06-verify.md) and [RV8](../RV8-p06-verify.md):

| Finding | Round 3 text |
|---|---|
| RV7: a stale direct-writer plane after the same-stamp rewrite passes | C5 repeats C4's direct guarded EXR writer faults on frame n, cold and warm, after the rewrite: the primed pre-rewrite plane under current receipts, the fresh P′ plane with a duplicate tile, and the fresh plane from an earlier attempt. Each gets a typed coverage refusal before publication, with no new file. |
| RV7 and RV8: per-gate open items appear only in this report | The comparison cell lists them per gate: E4 signed, white and cost controls; E6 both revocations; E7 nested preflight, viewer and still, direct YUV and decline, skip and broker; E8 stamp, blob and budget, denial and missing-digest recovery. |
| RV7: a guest rounding strength to hundredths passes (0.375 gives 0.38) | Held strengths are drawn on a 0.001 grid in [0.33,0.40], each at least 0.002 from any multiple of 0.005. Rounding to 0.01 or 0.005 is off by at least 0.002, which moves the halo by at least 2.2e−4 per unit of excess. The tolerance is 1e−5. Distinct draws differ by at least 0.001, which moves the halo by at least 1.1e−4. No draw is a multiple of 0.09, so the isolated level-2 halo s/9 stays off the 0.01 grid. |
| RV8: a host padding left and top with zeros and right and bottom by edge repeat passes (red 0.74 instead of 0.37 next to an impulse at (127,40)) | Each plate has an impulse on each of the four borders, at least 3 px from a corner, with a clear lit neighbour on that border. There are 10–12 impulses per plate, up from 3–6. Round 3 first said 6–9, which [RV9](../RV9-r3-check.md) showed cannot fit four borders, two corner pairs and a qualifying cluster. |
| RV8: a relabelled correct plane from another attempt or a draft cannot be told apart within EC-R1 | The comparison cell states that custody is proven only for planes the kit labels itself, until revocation (E6, E7) and draft-to-final changes with equal pixels are tested. |

The same rounding and border gaps applied to installed FilmCraft PR071. Its strengths and border clause got the same text, and k_i went from 3..6 to 6..9. Its hash is `662b1913ffc0f1da` in [gates/filmcraft.tsv](../../gates/filmcraft.tsv).

**RV9 amendment (16:55 UTC).** RV9 (Luna High) built a seed that satisfies PR071's constraints. On it, a guest rounding strength to 0.01 is off by 9.0e−3, and one-sided or all-sided edge repeat is off by 0.225, all far above 1e−5. AE029's 6–9 impulse count was infeasible, so it is now 10–12. In both rows the border neighbour is now defined exactly: an in-frame border sample whose input is (0,0,0,0) and whose reference red output is above zero. The joins report is unchanged. Both gate manifests, seams (780), products and xtask nextest (67/67) pass.

**Measured on the installed tree:**
- `xtask joins docs` exits 0. Against the 787-line baseline, effectcraft distinct_shapes went from 93 to 94, and seams E-07, E-38, E-39 and E-42 gained one case each.
- `--gates effectcraft` and `--gates filmcraft` exit 0.
- `xtask seams` verifies 780; `xtask products` exits 0.
- `cargo nextest` in tools/xtask passes 67 of 67.
- No app, guest or codec ran.


## Round 2 · RB9 and RB10

**Paper · 13 December 2026.** EC-R1 covers red-impulse plates only. A guest handling only red excess can pass. Other HDR colours, independent widths and dirt remain uncredited. The operations are `plan` and `raster::kernels` (SDK `Raster::kernels`, compute.md:865). The validator requires lowercase (tools/xtask/src/joins.rs:54–68,456–468).

**Source · EffectCraft c365cc90aa69, crates/*/src.** Linear feather at 2 px uses one radius-1 box before effects (render/masks.rs:109–117,254–268, pipeline.rs:1469–1497,1670–1671). Keys and unremapped footage use layer time (render/eval.rs:94,144–157, project/layer.rs:715–719). Sequence names follow comp frames (export/lib.rs:371–394).

**Measured · scratch Rust, reference arithmetic only** (Coverage v1:39–50, N2:74).

- H at strength 0.37 gives corner red and alpha 0.041111. Changing only horizontal feather gives weight 2/3 at red 2, hence 0.37 × (4/3 − 1)/9 = 0.013704.
- C2 at comp frame 2 reads frame 1 after a one-frame delay. Green at x=95,99 px on row 14 is 0.50,0. Comp-time sampling reverses it.
- H rotates the seam probe through four directions. Zeroing ring two removes ab/81 red. Across 168 ordered direction and strength combinations the smallest loss was 0.001385. At a=0.37 and b=0.34 red falls from 0.081995 to 0.080442.

**Paper · gate limits** (roadmap.md:75–79,191–201).

| Gate | Required here | Still open |
|---|---|---|
| E4 | Both CPU routes, odd tiles, footprint refusal | Matched timing, signed and white-backdrop controls |
| E6 | Live mask edits, offset clocks, stacked reach and source swap | Revocation before fill and after a hit |
| E7 | C4 directly feeds the guarded EXR writer A for B, duplicate coverage, stale attempt or draft. Require refusal and a decoded valid control cold and warm | Viewer, still, nested preflight, skipped output, broker cuts, direct YUV and forced decline. YUV requires 8 bpc (export/pipeline.rs:889–899) |
| E8 | C5 primes each sink independently. Fresh preview cannot hide stale CLI or queue bytes. Verify current file hash and decode warm and after reopen, or require explicit refusal without output | Denial, missing digest, recovery, stamps, blobs and budget |

**Measured · 16:36 UTC.** Only line 30 differs from the installed join. Scratch `joins` and `--gates effectcraft` passed at `25c65e538322a466`. One altered digit failed. **Unverified** · No host, guest or codec ran. All delivery gates remain open.

## Round 1

**Paper · 13 December 2026 UTC.** Credit only E4 pixels and footprint, E6 stack and cache, E7 numbered EXRs and refusal, E8 installed replay and freeze. No gate passed. Supplied pixels need no grant. Channel and axis widths, dirt (`media.read`), other HDR colours and 8 bpc stay outside EC-R1. See W8:74–79,100–106 and effectcraft-workflows.md:109.

**Source · EffectCraft c365cc90aa69, crates/*/src.** Ordinary footage gets one RGBA mask **before** threshold. Light can spill outside it. FilmCraft’s adjustment mix would give the wrong answer. See render/masks.rs:300–345, raster/lib.rs:241–247, render/pipeline.rs:1469–1497,1656–1673 and render/eval.rs:434–439. The GPU walk can upload masked input (gpu/walk.rs:295–334). Credit only traced CPU work. The layer key hashes properties, but native file stamps use size and mtime (render/cache.rs:764,962–998 and reads.rs:18–35). Test both a source swap preserving masks and keys (engine/cmd/layer/replace.rs:50–100) and a same-stamp rewrite. At 25 fps each frame spans 10,160,640,000 ticks (time/lib.rs:17–22, project/layer.rs:715–719). EXR carries linear associated floats (export/lib.rs:433–451). N2:133–139 codes are projections only.

**Paper falsifiers** from RB1–RB8, RC5:11–34, RC6:47–58 and RV6. C1–C5 and H refer to AE029. Float tolerance is 1e−5 per channel.

| # | Wrong implementation | Required observation |
|---|---|---|
| 1 | Constant gain | C1 red 0.25 then 0.50 |
| 2 | Baked only | C3 cold live dispatch per frame |
| 3 | Pass-through | C1 partial alpha 0.625 |
| 4 | Frame lookup | C1 frame 1 red 0.50 then 0.25 |
| 5 | Strength lookup | C3 green moves 92→98 px at 0.25 |
| 6 | Fixed halo | H relocated corner 0→s/9 |
| 7 | Host rebuild | C5 frozen module digest |
| 8 | First plane replay | C1 second red 0.50 |
| 9 | One-sided halo | H all eight isolated neighbours s/9 |
| 10 | Placement/time/strength cache | H fresh Q hash and R(Q,s) |
| 11 | Binary or double mask | C2 red 2/9 outside at half opacity |
| 12 | Maximum excess | H cluster red >1.001, maximum ≤0.40 |
| 13 | Held EXR or reorder | C3 frame 2 green 0.50 at (98,14), zero at (92,14) |
| 14 | Strength-only guard | C4 refuse frame 0 for 2 |
| 15 | One-request lag | C1 second red 0.50, lag gives 0.25 |
| 16 | Tick-only guard | C4 refuse Pn for Q |
| 17 | Lit-border error | H clear border h with zero padding, +0.00002 fails |
| 18 | Transform first | H isolated centre 2+s/9 before translation |
| 19 | Round to 0.01 | H exact s/9 |
| 20 | Unclamped alpha | H saturated alpha 1 |
| 21 | Metadata hash | C1 byte SHA-256 and echo, C5 redispatch or refusal |
| 22 | Drop seam reads | C2 tiled (25,24) red 0.25 then 0.50 |
| 23 | Ignore mask in cache | H same Q corner s/9→(2w−1)s/9→0 |

**Measured · 16:22 UTC.** Only line 30 differs. Scratch xtask joins and `--gates effectcraft` exited 0, four rows at `8cbaf1f649eb5d9f`. One changed hex digit failed. Scratch Rust checked 18,375 corner combinations (25 tile shapes × 5 corners × 7 strengths × 21 weights). Minimum rounding gap 0.001111. A feasible cluster uses red 10 at (0,12),(0,13),(1,12),(2,12), giving 4s at (1,13), plus the two corner impulses.

**Unverified.** No app, guest or codec ran. Plan receives handles, so echo only Wasm tile inputs and capture CPU reads separately (compute.md:35,203–205,865). E0–E3 and E5 remain uncredited. The pinned registry can skip unknown entries and typed persistence lacks API 4 restoration (pipeline.rs:906–916, N2:169–173). Timing, revocation, other sinks, broker recovery, missing digest, stamps and blobs remain open (roadmap.md:75–79).
