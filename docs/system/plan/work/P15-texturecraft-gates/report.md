# P15 · TextureCraft seam-stroke gate

## Round 3 · 13 December 2026 UTC, 20:13

**Decision · paper and measured.** TG174 stays `paper+converted` under TC-S1 at hash `23a949c0c65b5a90`. This proposal closes RB74’s arithmetic findings and RB73’s direction-history, native-reopen, flatten-Undo and signed-subnormal examples. The manifest requests RB83 and RB84. Native execution and those reviews are owed. [Row](texturecraft.tsv#L95) · [Manifest](gates-texturecraft.tsv) · [RB73](../RB73-tc-review.md) · [RB74](../RB74-tc-review.md)

### RB74 · Tie decisions at the source pin

**Source.** All app paths below are under `plugins-texturecraft@9db7c11ba5a5/crates/`. `texel/src/tile.rs:225–247` fixes the binary32 sequence: cast the word exactly, multiply by the binary32 reciprocal `1.0f32/65535.0f32` (bits `0x37800080`), then multiply by `2.0f32` and subtract `1.0f32` for signed decode. Quantizing clamps, multiplies by `65535.0f32`, adds `0.5f32` and truncates to U16. These constants are exact in binary32 except the reciprocal. Paint converts coverage at `paint/src/raster.rs:94` and `paint/src/commit.rs:131`. The display Height lane passes the signed decode to `half::f16::from_f32` and writes its little-endian bits (`compose/src/display.rs:257–267`, root `Cargo.lock:3097–3105`, half 2.7.1). It rounds the binary32 input to nearest-even and preserves finite subnormals. None of these deciding paths calls a power function.

`texel/src/lib.rs:20–24` uses binary32 clamp and comparison to `0.0031308f32`, binary32 multiply by `12.92f32` below or at that threshold, and binary32 `1.055f32 * c.powf(1.0f32/2.4f32) - 0.055f32` above it. The division rounds the exponent to bits `0x3ed55555`. Rust’s `f32::powf` dispatches through `intrinsics::powf32`. The compiled x86_64 Linux scratch binary imports `powf@GLIBC_2.27` and the installed libc is glibc 2.44. Rust leaves the precision target-dependent. TextureCraft pins no cross-platform implementation at either use. `srgb_lut` computes `(i as f32 + 0.5f32) / 4096.0f32`, calls that same transfer, multiplies by `255.0f32`, adds `0.5f32` and truncates to U8 (`texel/src/lib.rs:34–43`). V looks up the top 12 bits of each U16 colour word (`compose/src/display.rs:140–172`).

On E, `MapRenderer` resolves a covered or padded source and fills a binary32 plane (`formats/src/export/map_renderer.rs:133–187`). `Sampler::channel` and `Sampler::sample` read the selected source (`formats/src/export/mod.rs:1225–1230,1290–1298`). `Composite::value` calls `store::decode` (`compose/src/eval.rs:254–264`, `compose/src/store.rs:56–60`). BaseColor uses the same reciprocal multiply. Height is decoded signed then mapped to UNORM with separate `*0.5f32` and `+0.5f32`. The writer applies the sRGB transfer or clamps, then `quantize_u16` multiplies by `65535.0f32`, adds `0.5f32` and truncates (`formats/src/export/mod.rs:1774–1790,1824–1838`). Capture both the writer input and the actual post-transfer quantizer operand. The verifier checks the transfer with the pinned implementation on the native build’s target and math runtime. It checks the closed file words exactly against the captured quantizer operand. Use the matched runtime for the V LUT as well. A fixed colour word from Linux supplies no cross-platform LUT or whole-plane PNG oracle.

**Measured.** The three columns below are the pinned binary32 exponent and arithmetic, an exact exponent with binary64 power rounded before the same binary32 post-operations, and arithmetic widened to binary64. For the last column the entered float bits are preserved. The widened signed decode uses the exact U16 ratio. Each retained witness gives the same expected word in all three runs. [Probe source](/home/ash/.cache/p15c-1213/src/rounding.rs) · [Output](/home/ash/.cache/p15c-1213/r3/rounding.log)

| Witness | Binary32 | Exact exponent | Binary64 | Decision |
|---|---:|---:|---:|---|
| Paint flow `0x3e7ffb00` with unit mask | 16,382.5 → 16,383 | 16,382.5 → 16,383 | 16,382.500019 → 16,383 | Exact pin tie. Even rounding gives 16,382. Replaces flow `0x3e800180`, whose exact widened product sits slightly below its half. |
| Neutral paint Height | 32,767.5 → 32,768 | 32,767.5 → 32,768 | 32,767.5 → 32,768 | Exact pin tie. The separate coverage witness distinguishes half-up from even. |
| Viewport Height words 24 and 65,511 | ±0.999267578125 → `0xbbfe` / `0x3bfe` | same | ±0.999267566949 → same bits | An exact midpoint only after the pinned binary32 decode (`±4093/4096`). Widening moves both values towards zero, so the correct pack stays the same. Only the pinned inputs force a tie. Half-away on those inputs gives `0xbbff` / `0x3bff`. |
| PNG RGB control, writer input `0x3a9d0bb6` | 1,014.5 → 1,015 | 1,014.5 → 1,015 | 1,014.500038 → 1,015 | Exact pin tie without `powf`. Transferred binary32 bits are `0x3c7da0fe`. Even rounding gives 1,014. |
| Old nonlinear red word 886 | 7,902.5 → 7,903 | 7,902.499023 → 7,902 | 7,902.499859 → 7,902 | Dropped as a tie. A rounding difference of one ULP in the transfer can change the PNG word. |
| New nonlinear red word 887 | 7,907.909180 → 7,908 | 7,907.909180 → 7,908 | 7,907.909454 → 7,908 | About 0.409 code from the nearest half. Both charts and their reciprocal gutters still carry a nonlinear RGB discriminator. The probe also varied the binary32 power result by −8 through +8 ULP. All 17 values wrote 7,908. |

The PNG tie runs as a separate ordinary staged native export. R uses a supported `SourceRef::Constant` and G and B use BaseColor, which makes the map available and colour-managed (`formats/src/export/mod.rs:289–307,356–371,490–505,590–604,1290–1298`). On covered texels and reciprocal gutters the renderer retains the constant because inversion and resizing are off. Unreached texels stay zero (`formats/src/export/map_renderer.rs:124–187`, `formats/src/export/mod.rs:1638–1641`). The sample takes the linear sRGB branch, reaches the same PNG16 quantizer as ordinary RGB and drives the even-on-a-half fault without a target-dependent power result. The ordinary publication still consists of four files and remains the MaterialX input.

The probe compares all 65,536 signed words against a binary16 reference table. The pinned decode gives 12 exact midpoints and two subnormals of each sign. The 4,096 LUT entries gave zero exact ties in each checked variant. The closest pinned entry is about 0.000015259 code from a half. Every stored Height word round-tripped via the PNG Gray16 conversion and the closest scaled value was 0.496094 code from a half. A nonlinear RGB, LUT or stored-word Gray16 tie is uncredited as a fixed witness. Exact runtime byte comparisons still apply at the relevant delivery.

### RB73 · History, fresh reads and the signed pack

**Paper, source and measured.** Read the frozen case and monitor the actual first delivery through X69. The four new mutations were rejected in the scratch model. [RN2](../RN2-runner-contract.md) · [Fault logs](/home/ash/.cache/p15c-1213/r3/faults.tsv)

| RB73 finding | Case, native seam and deciding result |
|---|---|
| Stale V gutters on direction-only Undo at longer endpoints | Literal case 3 now repeats at e=2 px with both initial directions. The forward pair at x=51 and x=204 is (0, 49,151), the reverse pair (24,576, 0), on y=47 px. The model’s first forward-start Undo keeps 24,576 at x=51 instead of 0. The held history battery takes every integer endpoint from −2 through 7 px and both initial directions from each of six covering states. Each warm sequence compares the ordinary edit, Undo, Redo and second Undo. The first Undo and the second Undo restore the same starting pair. `engine/src/session.rs:1292–1343,1644–1658` binds native restore to compose, padding and upload. |
| Near-chart pad on the first native project read | Save committed case 1 with embedded mesh and UVs, freeze the closed .tcraft, and open it without the guest in a new process with an empty runner-owned profile. Verify the actual archived bytes, loaded materialized paint, roles and mesh UVs, empty history and first V delivery. The model near-chart substitute gives red 24,576 at x=48, y=47 px where the reciprocal source gives 49,151. `engine/src/file_cmds.rs:302–331,778–802,847–861` saves, decodes and installs the document. `engine/src/session.rs:705–736` creates the fresh session and empty history. |
| Near-chart pad on Undo of the flatten transaction | Add an identity white mask to the original paint layer in a private fork. CPU flatten that masked paint layer, check V once, then Undo precisely that native transaction and check both first-delivery points again. The restored layer ID, mask and paint words give the native-state discriminator even though the appearance should match. The same x=48 witness separates the faulty repad. `engine/src/mask_cmds.rs:26,158–170` creates the mask. `engine/src/layer_ops.rs:223–237,318–358,578–592` gives the CPU route and native edit. The separate B flatten remains independent. |
| Negative binary16 subnormals flushed only on V | Guest marks at `(-1,34)` and `(0,35)`, with full flow and h=−3/65,535 mm, store Height word 32,767. Both marks and both gutter copies must pack to `0x8100`. The model’s `-0.0` passed the Height numeric tolerance and failed exact packing. The isolated 256 × 256 px display plate runs every U16 word through `display_tile_bytes` at shift zero for Height and BaseColor (`compose/src/display.rs:113–125,140–173,257–267`). It exercises each BaseColor lane independently with distinct XOR permutations. The isolated plate proves conversion only when the runner calls the native pack. The guest marks still require actual V presentation. |

There are 120 direction-only sequences per draw (10 endpoints × 2 starting directions × 6 covering states), each with two Undos. All three sinks must run the sequences independently. Keep the original third-value fork, same-sink warm reads, and all round-2 fixed and per-component checks. The 8 px gutters stay x=48..55 and 200..207. y=63 reaches a 64 px block-row boundary. The nearest corner-adjacent columns at x=63 and x=192 are eight columns from the gutters. Interior block corners and horizontal seams remain uncredited. [RB73](../RB73-tc-review.md)

### Trace and runner boundary

- The seam workflow uses `material.node`, `g.kernel` and `g.output_to` for linear colour and signed Height. `paint.brush` and `pick3d@1` supply the ordered hits. The app adopts them through the native paint route (`engine/src/painting.rs:701,967`) with guest permission **none**. A guest with no dabs leaves the active stroke empty on both charts. [SDK brush](../../../sdk.md#L1568) · [Compute output](../../../compute.md#L1839)
- The host owns the save, read, native history, CPU flatten, PNG plan and publication. Use the exact producer-to-consumer ancestry for both V planes and for E’s pre-transfer operand, post-transfer operand and closed file. The first frame, observed backend, runtime math identity and full inputs belong to the same attempt. A stand-in from a different path fails custody. [X69](../RN2-runner-contract.md#L20) · [RN2r](../RN2r-review.md)
- The native reopen check is limited to materialized paint, mesh/UV state and V. The row earns memory source-cache credit only with a same-sink captured hit. Full archive round trips, saved history, live guest placement recovery, disk caches, GPU compositing/painting/flattening and unforced conversion rules remain outside the credited scope.

### Probe and validator · measured

The immutable round-2 cache was copied to `~/.cache/p15c-1213/round2`. The new dependency-free Rust probe lives alongside it. It uses snippets extracted from the pin for reciprocal decode, paint quantization, transfer, LUT and PNG16 quantization. It widens arithmetic separately and uses an independent binary16 table to check the model’s pack. Build and Clippy with warnings denied passed offline at `-j 3`, and rustfmt check passed. [Probe](/home/ash/.cache/p15c-1213/src/main.rs) · [Pinned functions](/home/ash/.cache/p15c-1213/src/pinned.rs)

- Reference and replay each ran eight draws, 3,072 binary admissions and 7,712 fixed or walk edits, with one redraw. Draw 1 minimum margins remain 5,491 flat codes, 5,491 padded codes, 86 viewport tolerance units, 5,242 PNG codes and 19,500 reimport units. The eight replay records are byte-identical to round 2. Their SHA-256 is `1d50e52b300316c0701400470b792a74623979dc000e39483d383511780c3a07`. The four ordinary PNGs from the reference and replay match byte for byte. [Reference](/home/ash/.cache/p15c-1213/r3/reference.log) · [Replay](/home/ash/.cache/p15c-1213/r3/replay.log) · [SHA-256](/home/ash/.cache/p15c-1213/r3/witness.sha256)
- All 25 inherited faults and all four RB73 mutations exit 1. The catalogue rejects all 29 independent faults on each of the eight admitted records (232 checks, including the fixed cases). The export-even fault now fails in the native-plan model at 1,014 versus 1,015. [Faults](/home/ash/.cache/p15c-1213/r3/faults.tsv) · [Catalogue](/home/ash/.cache/p15c-1213/r3/catalogue.log)
- The complete study has 101 lines of 12 fields and differs from the installed study only at TG174. Scratch `xtask joins docs` passed. The report changed only TC-08 (25 to 26), TC-19 (12 to 13) and TC-23 (26 to 27). `xtask seams` verified 780. `--gates texturecraft` failed with no reviews and with one stand-in, and passed with two stand-in accepts at `23a949c0c65b5a90`. Both scratch reviews were removed. [Report diff](/home/ash/.cache/p15c-1213/validation/joins.diff) · [Seams](/home/ash/.cache/p15c-1213/validation/seams.log)

**Proof owed.** No application, actual guest, native cache, presentation, project archive, native PNG writer or MaterialX reader ran. Native reopen and flatten Undo are modeled as route-specific effects on the V plane. The scratch codec writes stored Deflate and filter 0. Linux ran the arithmetic probe. No macOS runtime was exercised. The alternate power evaluations and ULP perturbations are sensitivity tests. Live check credit requires the named X69 observables and two fresh accepting reviews.

## Round 2 · 13 December 2026 UTC, 19:53

**Decision.** TG174 stays `paper+converted` under **TC-S1** at new row hash `4c8fabdc97902290`. Round 2 closes all four RB52 failures, RB52's four paper notes and both RB53 points. It keeps every round 1 clause and fixed value. Only the TG174 acceptance and evidence fields changed. The manifest now names RB73 and RB74. App, guest and runner execution are still owed. [Join row](texturecraft.tsv#L95) · [Manifest](gates-texturecraft.tsv) · [RB52](../RB52-tc-review.md) · [RB53](../RB53-tc-review.md)

**What changed in the row.** Three new fixed cases, wider held text and a longer null:

- A direction-only replacement followed by native Undo, Redo and Undo.
- One RGB component changed alone and returned, for each component.
- A zero-mask stroke with full flow.
- Case 2 repeats at y=63, the last row of the first 64 px block row.
- On y=100, k=3 now has its own control, distinct from k=−4.
- Padding admission runs per 64 px block row on each side.
- Faint marks at 2/65,535 and 128/65,535 flow.
- Exact tie samples for each stated rounding rule, with pinned conversions named.
- A six-class history battery and per-component steps run from all six covering states.
- A second exact byte comparison on V and E.
- Every mark is painted through the guest route.
- Versioned RN1 observables for each runner check.

### Finding map

App paths are `plugins-texturecraft@9db7c11ba5a5/crates/`. "Probe fault" names the scratch model in [main.rs](/home/ash/.cache/p15b-1213/src/main.rs). Each probe fault exits 1 at the location shown. The reference exits 0.

| Finding | Deciding clause in TG174 | Observable | Probe fault, first failure · measured |
|---|---|---|---|
| RB52 1 and RB53: Undo repads nothing when only direction changed | New case 3: warm case 1, replace direction only at e=1 (same 14 hits and values), then Undo, Redo, Undo on each sink. At y=47 after Undo, red is 0 at x=50 and 24,576 at x=205. Redo gives 49,151 and 0. Held: from all six covering states, edit each class alone, then Undo, Redo, Undo. | `obs.native_state@1`, `obs.first_delivery@1`, `obs.delivered_plane@1` | `undo-direction` (V only): history Undo, V plane (50,47) red 49,151 vs 0 |
| RB52 2: colour adopted only when red changes | New case 4: green 0.5→0.25 alone takes green from 32,768 to 16,384 at x=208 and its mate x=48, and from 16,384 to 8,192 at x=47 and x=207. Red and blue also change alone. Held: each component alone from all six covering states. Matches the full-vector `BlendKey` at `paint/src/commit.rs:156–183`. | `obs.handoff@1`, `obs.delivered_plane@1` | `red-key`: green-alone step, (36,47) green 32,768 vs 16,384 |
| RB52 3: dab strengths below 1/255 dropped before U16 | Held: white marks at (−1,20), (0,21) with flow 2/65,535 and at (−1,22), (0,23) with 128/65,535. Coverage 2 and 128 on both charts. Gutter RGB 2 and 128 with padding coverage 0. Viewport codes 0 and 7. PNG words 26 and 1,654. | `obs.delivered_plane@1`, `obs.file_fields@1` | `faint-drop`: (47,20) coverage 0 vs 2 |
| RB52 4: far chart for the first 64 rows, local reflection below | Held: y=100 has ((0.125,0.5,0.875),0.75,1) at k=−4 and ((0.875,0.25,0.5),−0.75,1) at k=3. Admission requires repeat and reflection to differ from the far chart in each block row of each gutter. | `obs.delivered_plane@1` | `lower-reflect`: (51,100) wrong source. `lower-repeat` fails at the same texel. |
| RB52 paper: Height controls test guest faults only if they cross the guest | Held: every control, near, faint and tie mark is its own stroke through the guest `material.node` and `paint.brush` route. A host-prepainted mark earns no credit. | `obs.handoff@1`, `obs.route_trace@1` | Not modelled: route evidence only |
| RB52 paper: zero mask is not isolated | New case 5: f=1, m=0. Even k keep full words. Odd k on y=47 stay control-only with coverage 0. The control endpoint claim is now about flow. | `obs.delivered_plane@1` | Oracle check in `fixed_cases` |
| RB52 paper: exact delivery and block-end crossing | Held: V's texture bytes must equal `srgb_lut` and the f16 pack of V's own observed padded plane, exactly. E's PNG payload must equal `quantize_u16` of E's observed writer input, exactly. Case 2 repeats at y=63. | `obs.delivered_plane@1`, `obs.presented_frame@1` | `stale-from-left` and `stale-from-right` now fail first at y=63 |
| RB53 runner boundary | Held names `obs.first_delivery@1`, `obs.delivered_plane@1`, `obs.compositor_branch@1`, `obs.handoff@1`, `obs.route_trace@1`, `obs.native_state@1`, `obs.presented_frame@1` and `obs.file_fields@1`, each against its checks. Each check stays uncredited until its observable runs. | as named | n/a |
| RB53: two preserved runs never compared byte for byte | n/a (probe evidence) | n/a | The reference and the replay wrote separate PNG sets. `cmp` found all four identical. |

**Ablation · measured.** With `P15B_ROUND1=1` the probe drops the history battery, the component steps and the literal round 2 sequences. `undo-direction` and `red-key` then pass all eight draws with 2,624 steps, the same count as round 1. This reproduces RB52 1 and 2 against round 1 clauses, and shows the new clauses are what close them. RB52 3 and 4 were already measured by RB52, so I did not ablate them. [ablation.tsv](/home/ash/.cache/p15b-1213/r2/ablation.tsv)

### Hard counterexample: stale display padding on Undo

**Setup.** The host restores paint on Undo and repads the material composite. On the viewport sink only, it reuses the display padding from before the stroke.

**What catches it.** After the first Undo that padding happens to be correct, so the first Undo cannot catch it. The **Redo of case 1 on sink V** does. It requires red 24,576 at x=207 and 49,151 at x=48, the reciprocal copies of x=47 and x=208. Stale pre-stroke padding gives 0 at both. The **walk's Redo** and the **Redo of each history triple** in the held battery catch it again. The probe's `view-history-pad` fails at history Redo, V plane (48,47): 0 instead of 49,151. Under the round 1 clauses alone it still fails, at the walk Redo at (49,47).

**Sinks.** B makes its own flatten and padding, so it passes. E passes unless the export borrows the same stale padded composite (`engine/src/file_cmds.rs:432–453`, `engine/src/solo.rs:76–78,104–132`). If it does, the gutter columns of the PNG catch it.

**Observables.** The decision rests on V's actual textures: `obs.presented_frame@1`, `obs.delivered_plane@1` at the display pack, and `obs.first_delivery@1` after the Redo. The display padding is built by `engine/src/display_padding.rs:32–61,203–206`. Until those observables run, this is paper credit only.

### X67 amendment (18) and the pinned conversions

All source is at `plugins-texturecraft@9db7c11ba5a5`. The tie arithmetic was measured in binary32 Rust on this Linux host. [tie scratch](/home/ash/.cache/p15b-1213/ties/src/main.rs)

| Stated rule | Pinned function | Fixed tie sample, compared exactly |
|---|---|---|
| Paint U16 rounds half up | `texel::to_u16`, binary32 `v*65535+0.5` truncated (`texel/src/tile.rs:225–247`) | Flow `0x3e800180` (0.25001144). 65,535 times that flow is exactly 16,384.5 in binary32. Coverage must be 16,385; ties to even give 16,384. Marks at (−1,26) and (0,27). Height at h=0 is the tie 32,767.5, which must give 32,768. |
| Viewport Height pack, nearest even | `half::f16::from_f32` of `from_u16_signed`, binary32 `w*(1/65535)*2−1` (`compose/src/display.rs:257–267`) | 12 of the 65,536 words tie. Words 24 and 65,511 give ±0.99926758, halfway between binary16 neighbours. They must pack to ±0.9990234375 at the covered texels and their reciprocal padding. Rounding half away gives ±0.99951171875. Marks use h=∓1.998535 mm at (−1,28), (0,29), (−1,30) and (0,31). |
| Viewport RGB | `texel::srgb_lut`, entry `w>>4`, binary32 `T((i+0.5)/4096)*255+0.5` truncated (`texel/src/lib.rs:20–43`) | None of the 4,096 entries is a tie. The closest is 1.5×10⁻⁵ code from a half, so no sample can force one. |
| PNG colour | `quantize_u16(linear_to_srgb(v))` (`formats/src/export/mod.rs:1774–1777,1824–1826`) | 253 words tie if v = `from_u16(w)`. Word 886 converts to 7,902.5 and must write 7,903; ties to even give 7,902. Marks at (−1,32) and (0,33), and their gutters. |
| PNG Height | `quantize_u16(clamp(v))` | No tie. Every word round-trips exactly, and the closest value is 0.496 code from a half. |

**Hypothesis.** The PNG tie assumes the writer's binary32 input is `from_u16(word)`. The row compares the payload with `quantize_u16` of the input that `obs.delivered_plane@1` actually observes. If the real input differs, that comparison still holds, but the tie may not occur.

**One-sided witnesses.** These all run on both sides:

- the one-texel stop, in both directions and at y=47 and y=63
- the direction-Undo witnesses x=50 and x=205
- the component witnesses x=48 and x=207
- the faint, near, tie and range marks, on both charts
- block-row padding admission, on both gutters

The credited gutter width is only 8 px (Space3d padding and Dilation(8)). x=56 and x=199 stay as controls just beyond reach.

**Uncredited.** An interior 64 px block corner witness. The gutters sit in block columns 0 and 3, so they never reach a corner (RB52). That needs a different chart layout.

### Probe and validation · measured

The probe is round 1's dependency-free Rust, copied to `~/.cache/p15b-1213`. It has no code comments. I built it with `TMPDIR` and `CARGO_TARGET_DIR` inside that folder, using `cargo +stable build --release --offline -j 3`. `cargo +stable clippy --release --offline -j 3 -- -D warnings` and `cargo fmt --check` passed.

- **Model changes.** The probe now models V separately from B and E. History steps are distinct from ordinary edits. Exact checks cover the tie samples.
- **Reference.** Exited 0 with the same eight replay records as round 1 (SHA-256 `1d50e52b300316c0701400470b792a74623979dc000e39483d383511780c3a07`, file identical). It ran 3,072 directed admissions and 4,064 fixed or walk edits, with 1 redraw. Each draw now admits 180 more steps (history battery and component steps), all above twice tolerance in all five domains. The literal sequences add 19 more steps.
- **Draw 1 minimum margins.** Unchanged: 5,491, 5,491, 86, 5,242 and 19,500.
- **Replay.** Exited 0. Its four PNGs equal the reference run's byte for byte:

| PNG | SHA-256 |
|---|---|
| BaseColor 1001 | `69ba7e8c3dda88a7e4defa833c8cb447b089e2920f1196e6c25e303308dafa5f` |
| BaseColor 1002 | `8a8ca23b68413b192142b0a82114d413300f18e234d700648159ea7d8f33462c` |
| Height 1001 | `8572ad95f09dc85367200af06a0b3971b7493eb31efb59f6a83d97c4a8f4add1` |
| Height 1002 | `44ede7d0613695ea6c4281593f8625700ba7ef9dcb26e49ae2799b2d24cb4662` |

These digests differ from round 1 because the new fixed marks change the payload.

**Faults.** All 25 named faults exited 1. That is the 16 from round 1, RB52's four (`undo-direction`, `red-key`, `faint-drop`, `lower-reflect`) and five more:

- `lower-repeat`
- `view-history-pad`, the hard counterexample
- `even-ties`: coverage tie 16,384 vs 16,385
- `pack-ties-up`: (47,28) −0.99951171875 vs −0.9990234375
- `export-ties-even`: PNG (47,32) 7,902 vs 7,903

Round 1 faults now often fail first in the literal round 2 sequences or at the tie marks. For example, `edge-repeat` and `edge-reflect` first fail at pack tie (207,28). [faults.tsv](/home/ash/.cache/p15b-1213/r2/faults.tsv) · [reference log](/home/ash/.cache/p15b-1213/r2/reference.log) · [replay records](/home/ash/.cache/p15b-1213/r2/replay.tsv)

**Validator.** I copied `docs/system/plan/joins` and `gates` to `~/.cache/p15b-1213/verify-plan` and installed this row and manifest.

- `xtask joins docs <copy>` exited 0. The report changed only the TextureCraft seam totals TC-08, TC-19 and TC-23, as in round 1. [joins.diff](/home/ash/.cache/p15b-1213/verification/joins.diff)
- `--hash texturecraft TG174` gave `4c8fabdc97902290`.
- `--gates texturecraft` failed with no reviews and passed with two stand-ins accepting that hash. I deleted the stand-ins.
- `xtask seams` printed `seams 780 verified`.

The TSV keeps 101 lines of 12 fields. Only line 95 differs from round 1. Every case and the held clause have exactly one `=>`. [validator logs](/home/ash/.cache/p15b-1213/verification/)

**Not run.** No app, guest, cache, importer or GPU code ran. The probe's PNG codec covers stored Deflate and filter 0 only. The V-only faults are modelled on the probe's V plane, not on a real display pad. Native execution and live receipt substitution remain owed, as in round 1.

### MX1 classes · round 2 changes

| MX1 class | Round 2 change (round 1 clause otherwise stands) |
|---|---|
| Known fixtures admit lookups or painted dots | Unchanged. The new fixed marks sit on rows 20–33, off the drawn rows 40–55. |
| Missing cache dependency or weak identity | Per-component RGB steps close the case where a cache keys colour on part of the vector. |
| Partial refresh or one direction skipped | The block-row padding admission and the y=63 crossing are added. |
| Undo restores a counter and forks to the wrong cached value | Every class now gets Undo, Redo and Undo, including direction, from all six covering states. |
| Collapsed history or a poisoned retry | The direction triple tests the history path with an equal hit count. |
| Damaged hit hidden by final mix | Unchanged. |
| Legal edit has no observable effect | Admission covers the 180 new steps per draw. |
| Values land on a reduced-precision grid | Exact tie samples for to_u16, the f16 pack and PNG `quantize_u16`. |
| Arithmetic passes tolerance | Faint marks at 2 and 128 codes, plus exact tie compares. |
| Missing side, seam, endpoint, block or limit | Per-block-row padding on both sides, the y=63 crossing and the zero-mask endpoint. |
| Declared or logged bytes stand in for consumed bytes | Marks must cross the guest (`obs.handoff@1`, `obs.route_trace@1`). |
| Guard ignores one identity or displayed value | Unchanged. |
| Wrong sink, route or missing positive run | The second exact point on V and E. The hard counterexample is V-only. |
| Payload agrees with wrong file or canonical field | The PNG colour tie is exact against the observed writer input. |
| Operation or route absent from the row | Unchanged. |
| Oracle or receipts outside the reviewed line | The pinned conversions are now named inline. |
| No exact joint witness | Unchanged replay records, plus all new fixed values in the row. |
| Ambiguous behavior, comparison stage or units | Binary32 order stated for each conversion. |
| Oracle cannot separate wrong algorithm | Nine more faults fail. |

[MX1](../MX1-finding-classes.md)

### Proof owed at `4c8fabdc97902290`

- RB73 and RB74 reviews.
- The native guest adapter.
- Every RN1 observable named in the held clause. [RN1](../RN1-runner-observables.md) and [RN1r](../RN1r-review.md) say they need a frozen recorder.
- Live receipt substitution.
- Actual viewport, flatten, PNG writer and reimport runs.
- The PNG writer input form behind the colour tie.

Interior block corners, cross-GPU runs, project round trips, unequal tiles, normals and general seam topology remain uncredited.


## Round 1 · 13 December 2026 UTC · first proposal, hash `cccb6bbe55ddc9c8`

**Decision.** Convert TG174 to `paper+converted` under **TC-S1**, row hash `cccb6bbe55ddc9c8`. The gate covers a masked two-channel decal brush on one planar surface cut into two UDIM charts. The same committed stroke can feed a viewport, cooked channel textures and exported files. Each route has its own first delivery and cache-read check. The scratch oracle admitted eight draws and rejected 16 faulty models. App execution and the two independent reviews are owed. [Join row](texturecraft.tsv#L95) · [Proposed manifest](gates-texturecraft.tsv)

TG174 is the study’s masked decal and brush boundary case. Its underlying product entry describes a generated decal with independent brush coverage. The gate preserves that workflow and uses an original analytic stamp. I used the recorded study evidence and local source. The public product page was not retrieved for this pass. [Study entry](../../../products/additions.tsv#L994) · [TextureCraft design](../../../apps/texturecraft.md#brush-engines-and-dabs)

### Source and scope

All TextureCraft citations below are from `plugins-texturecraft@9db7c11ba5a5`, read with `git --no-lazy-fetch show`. Pinned source supports the native paths in the table. The guest adapter and runner observations are proposed.

| Workflow | SDK and permission | Native seam and deciding observation |
|---|---|---|
| Generate a flat material and paint it through an independent mask | `material.node`, `g.kernel`, `g.output_to`, `paint.brush` and `pick3d@1`. No document, media, file or network grant for the guest. The host provides the frozen hit table, recipe and selected material channels. | `crates/engine/src/painting.rs:201–217` binds uniform values from enabled set and layer channels. `begin_stroke` at 619–629 supplies the world route and `begin_stroke_uv` at 633–647 is the UV route. `continue_stroke_with` at 701–777 produces and stages stamps. `crates/paint/src/stroke.rs:188–204,235–310` supplies accepted surface movement and spacing. `crates/paint/src/raster.rs:209–264,360–463` reconstructs the texel centre in world space and applies shape, flow and facing. A guest returning no dabs leaves the underlay and controls intact. A guest returning dabs on one chart alone loses covered pixels on the other. |
| Release once, then Undo the whole stroke | Same brush operation. History and rollback are native host actions. | `crates/paint/src/commit.rs:79–132,296–311,391–415` prepares and writes sparse premultiplied channel values and coverage. `crates/engine/src/painting.rs:967–1098` commits all dirty blocks, records world dabs and pushes one history step. An empty dirty set returns at 1001–1010. `crates/engine/src/session.rs:1292–1342` restores whole snapshots for Undo and Redo. Compare both tiles and channels, the two gutters, and the separate unchanged marks. |
| Edit on a warmed placement and update the reciprocal gutter | Same supplied inputs. The test runner stages the edited recipe with one native snapshot edit per changed class. No guest project mutation is involved. | `crates/engine/src/session.rs:47–72` owns per-set composite, below cache, dirty, settle and upload sets. `try_invalidate_changed` at 1118–1134 finds changed paint blocks. The normal stroke route uses `mark_painted` / `mark_settle` at 1717–1746. `crates/compose/src/eval.rs:4745–4768` writes individual channel tiles, and 4830–4895 makes stack field and below cache decisions per block. The witness leaves the opposing chart's own pixels unchanged and changes its cached padding. |
| Present the committed material | Host viewport on the CPU material route. The app’s wgpu presentation still consumes the resulting textures. | `crates/engine/src/session.rs:1644–1658` calls `composite_tiles_with_projectors`, pads it, and queues changed and repadded tiles. `crates/engine/src/display_padding.rs:32–61,203–206` prepares 8 px display padding. `crates/compose/src/display.rs:113–173,257–267` packs RGB and Height separately. `crates/ui-egui/src/gpu.rs:558–572` establishes a native CPU compositing path. `crates/ui-egui/src/viewport.rs:404–436,616–647` chooses the view and creates the wgpu callback. `crates/render/src/renderer.rs:2993–3037` receives the actual uploads. The runner must observe those inputs at the first presentation. |
| Bake the stroke into channel textures | Host flatten and material evaluation on a private fork. | `crates/engine/src/layer_ops.rs:318–350,578–592` plans the flattened paint layer and selects CPU flatten in the absence of a flatten device. `crates/compose/src/eval.rs:5723–5789` CPU `flatten_layer` returns premultiplied channel words plus coverage, with no exported files. Check that stored layer before CPU compositing and padding the resulting baked textures. A cold flatten can read previously adopted tiles from the same sink’s observed PixelStore input. Removing the guest after the bake leaves those pixels drawable. |
| Export and reimport channels | Native `file.exportTextures` and `file.importMaterialX` driven by the host. The guest gains no file permission. | `crates/engine/src/file_cmds.rs:432–453,510–555` stages the group, borrows the document composite and provides source coverage and seams. `crates/engine/src/solo.rs:76–78,104–132` can return the warmed composite, or re-evaluate and pad pending blocks. `crates/formats/src/export/map_renderer.rs:46–54,100–187` forms each padded CPU map. `crates/formats/src/export/mod.rs:986–991,1289–1298,1774–1825` binds tile naming, signed mapping, layout, transfer and U16 quantization. The PNG reader at `crates/formats/src/image_res.rs:92–181` reads dimensions, native layout and bit depth into rows. `crates/engine/src/materialx_cmds.rs:99–151` expands each relative tile name and binds the decoded image to that tile. At `crates/compose/src/eval.rs:3662–3724` the native compositor selects the tile image, applies sRGB to colour and treats Height as signed luminance. |

The existing join seams are retained. TC-08 adds checked history and rollback, TC-19 adds resource decode on return, and TC-23 adds format-specific channel storage. The app-specific padding substeps are traced under TC-03. `crates/geom/src/uv_seam.rs:17–55` pairs the two physical edges with common endpoint order. `crates/compose/src/seam_padding.rs:27–109` finds each outside texel’s mate at equal distance inside the opposite chart. The destination texel stays in its own UDIM. `PaddingMaps::new` at `crates/compose/src/padding_maps.rs:40–61` indexes destination 64 px blocks by the source blocks. `pad_tiles` at `crates/compose/src/eval.rs:5185–5234` visits both local neighbours and those indexed blocks. Both BaseColor and Height use the across-seam source. A normal-map lane would follow flat padding and is outside TC-S1. [Existing seam register](../../joins/seams.tsv) · [SDK brush stages](../../../sdk.md#56-paintbrush)

### Fixture and deciding observations

The gate uses one 256 × 128 px atlas. The covered charts end at atlas x=47 and begin at x=208. Their physical edges are shared. The gutter at x=48–55 on UDIM 1001 takes its samples from x=208–215 on UDIM 1002. The gutter at x=200–207 on UDIM 1002 takes them from x=40–47 on UDIM 1001. The near and far edges are in sparse block columns 0 and 3. A one-block display expansion cannot bridge them. The asset also places fixed range marks in both charts and leaves an unaffected band at y=100 px for reuse. [Exact fixture](texturecraft.tsv#L95)

- **Boundary.** With the literal case at y=47 px, a forward endpoint move from −2 to −1 changes red at atlas x=207 from 0 to 24,576 codes. Its covered chart starts at x=208 and remains black. With the reverse stroke the same edit changes red at x=48 from 0 to 49,151 while covered x=47 remains black. The test also crosses the seam with each signed step of 1, 2 and 3 px and repeats those moves near the stop line. At the crossed columns the dense active row admits only visibly changing transitions.
- **Range.** I chose 2 mm per normalized signed unit so the fixture can exercise physically signed height through the pinned sparse U16 path. The unit-range counterexample clamps logical millimetres before that conversion. Covered −1.5 and +1.5 mm witnesses read approximately −1.49999 and +1.49999 mm after storage. Fixed ±2 mm give words 0 and 65,535. Native signed storage operates over [−1,+1] normalized units. The proposal gives no native HDR credit at magnitudes outside that interval. [Native signed codec](../../../../../../plugins-texturecraft/crates/texel/src/tile.rs#L225)
- **Precision.** The reciprocal near-zero marks use red word 2 at a 1-code tolerance. Green maps to viewport code 2 at a 1-code tolerance. Height in PNG is word 32,772 against the neutral 32,768, four codes apart at a 3-code tolerance. A second Height mark separates the viewport’s half-float packs by about 0.000732 signed units at a 0.0005 tolerance. Each mark has a reciprocal counterpart on the other side. During probe construction I moved the small PNG Height input from 16/65,535 to 17/65,535 mm. The former placed the oracle on a rounding tie. The accepted recipe uses the off-tie input.
- **Written artifacts.** A texture-only profile writes four PNG16 images. BaseColor is RGB with the default sRGB transfer. Height is Gray with the linear offset mapping. The profile has no explicit PNG colour chunks. The native writer opts into ICC only when a colour space was explicitly set. The pinned PNG importer exposes an sRGB-encoded flag even for Gray. Its channel sampler decides whether to apply that transfer. The row binds the absence of extra chunks as well as that effective role and checks both. The four output names are exact. A fixed verifier-owned MaterialX recipe supplies the two exact paths with `<UDIM>`, the selected material and identity tiling. It is a reader input. No generated XML or other sidecar is needed in this profile. `crates/formats/src/export/mod.rs:490–511,1814–1817,1979–1986` and `crates/formats/src/export/map_renderer.rs:172–187` supply the colour policy. `plugins-craft-libs@6086036ba1ad:crates/image-codecs/src/codecs/png.rs:232–274,1375–1427` supplies reader expansion and header writing.
- **Route and cache evidence.** V checks real display textures, B checks the materialized flat layer and derived padded textures, and E independently checks native writer input, published bytes and reimport. B and E can recompute their final flatten or encoder work. Each sink must observe its own warm source read, even if the cache is shared. Compare first delivery immediately after each restore and edit. Capture content, producer and actual sink together. A synthetic colour inspection or an app log declaring a route cannot satisfy the comparison. [Runner design](../RN1-runner-observables.md)

The chosen implementation scope is CPU painting, CPU material composition and CPU flatten. The world stroke adapter must replay the masked dabs into the native target without a new placement identity. The test driver replays a private stroke recipe inside the native snapshot transaction and keeps unchanged sparse blocks. The row does not introduce a public stroke rewrite operation. The pinned native stroke release and its dirty marking supply the separate ordinary endpoint-extension check. The study’s project save seam remains relevant to the product. This gate materializes an in-memory baked layer and reads the four PNGs. It grants no project-file or save/reopen conformance. The clean kit pin `7c9c70be34e1` has `ext-core` and `ext-store` only. This gate depends on future adapter dispatch and runner instrumentation. [Baseline](../W10-base.md)

### Fully fixed held witness · measured in scratch

Use seed `0x54433137342d5031`, draw 1, row y=47 px and the fixed mesh, stamps, controls, formats and normals listed in the join. Reverse means k decreases, so state 0 first hits k=11. All integer coordinates and fixed controls follow the join. This table records every drawn scalar for the first admitted plate. The words are the exact binary32 values in order R, G, B, h, f, m.

| State | Endpoint e | Direction | Binary32 words in hex |
|---|---:|---|---|
| 0 | 1 | Reverse | `3e85475a 3eea57eb 3e2107b8 bfd01893 3f2950db 3f32ec29` |
| 1 | 2 | Forward | `3f41ac15 3e28a761 3f2accf7 3fd61180 3f5bb225 3ed82667` |
| 2 | 5 | Reverse held as state 0 | `3f02c81d 3f280d3d 3ee2a3ad 3e9d651b 3f03d0e1 3f52e0e3` |

The draw order is flow, Height, RGB, direction, endpoint, mask. Undo mask, Redo it, Undo it again and replace it by state 2 mask `0x3f52e0e3`. Return in reverse, restoring each class that differs. Both direction and endpoint alter footprint. Admission tests every binary one-edit combination for each and compares the bands that enter or leave. The six state words per draw in the [complete replay log](/home/ash/.cache/p15-1213/verification-final/reference.log) are sufficient to construct the same recipes without a generator. A second execution from the [exact replay records](/home/ash/.cache/p15-1213/verification-final/replay.tsv) regenerated all four PNGs byte for byte and reproduced every accepted admission margin without calling SplitMix64. The replay record SHA-256 is `1d50e52b300316c0701400470b792a74623979dc000e39483d383511780c3a07`. The native gate also binds canonical input and actual consumer bytes.

| Measurement | Result |
|---|---:|
| Independently admitted draws | 8 of 8 with one rejected draw before admission |
| Directed binary one-edit transitions | 384 per draw, 3,072 total |
| Fixed transition and restore cases | 312 per draw, including both one-texel stops in each covering state |
| Executed fixed or walk steps in the reference model | 2,624 total |
| Minimum transition maximum for draw 1, flat bake and padded U16 | 5,491 codes in each |
| Minimum transition maximum for draw 1, viewport | 86 tolerance units, using 1 RGB code or 0.0005 signed Height units |
| Minimum transition maximum for draw 1, PNG16 | 5,242 codes |
| Minimum transition maximum for draw 1, covered reimport | 19,500 units of 1/65,535 for linear RGB or Height mm |

The comparison uses a pure closed-form oracle over the atlas and a separate stamp loop and cache model. The probe tests all whole-plane numeric comparisons and the fixed cases. It encodes and independently parses PNG bytes at the baseline and short-stop cases. Its compact codec implements the subset used by the scratch writer (stored Deflate blocks, filter type 0). The eventual app check must decode the native writer’s legal compressed PNG streams and filters. The probe’s analytical reimport captures RGB transfer and signed Height recovery at covered centres. It does not run the app importer. [Rust probe](/home/ash/.cache/p15-1213/src/main.rs) · [Scratch PNG codec](/home/ash/.cache/p15-1213/src/png.rs)

The baseline model emitted four files. The system `file` reader identified RGB16 and Gray16, both 128 × 128 px and non-interlaced. Digests below are of the synthetic artifacts.

| File in the scratch witness | SHA-256 |
|---|---|
| BaseColor 1001 | `06c007a2f6abd367ab7657d804900591d4285d09057e4424c28222fab867ea9f` |
| BaseColor 1002 | `8e4d59c2700968d49c1b2d66d154ac13604c9efd16887c5038b980dedb465b63` |
| Height 1001 | `033b0739a9d0b7e228d9e66c4b256e4df77e1e7508f52f519bc04ff45ec5fdf1` |
| Height 1002 | `857f303d160c8e025471de2979daa9ab2db0f7b173c3dc33f8fdf33f07fb8fda` |

### Falsifiers · measured

The reference exited 0. Each named alternative exited 1 after admission, at an output comparison. The cache faults below adapt the FilmCraft and EffectCraft one-sided stale-band examples. They preserve the changed source and the destination chart’s covered pixels while leaving its old linked gutter.

| Wrong implementation | First detected difference |
|---|---|
| `stale-from-left` | At (207,47) on the opposite UDIM, the first target padding remains red 0 instead of 7,886 codes for the held recipe. |
| `stale-from-right` | At (48,47), red remains 0 instead of 11,283 codes. |
| `edge-repeat` | At (51,8), Height word 32,768 instead of 0. |
| `edge-reflect` | At (48,12), a red word 2 and Height word 32,772 appear on the wrong side. |
| `one-tile` | Covered (46,47) stays black instead of red word 11,283. |
| `old-first` | First restored output (46,47) keeps the retired stroke. |
| `binary-mask` | At (47,47), red word 11,283 instead of 7,886. |
| `clamp-height` | At (44,8), signed word 32,768 instead of the negative endpoint word 0. |
| `upper-height-clamp` | At (44,9), the positive endpoint drops from word 65,535 to 49,151 while signed negative inputs remain allowed. |
| `half-levels` | At (46,47), raw green 19,848 instead of 19,839 and raw Height 15,142 instead of 15,151. |
| `flush-small` | At (47,12), raw red 0 instead of 2. |
| `bad-depth` | The Height 1001 PNG is encoded at 8-bit instead of 16-bit. |
| `bad-tag` | The Height 1001 PNG has an sRGB chunk despite the fixed data profile. |
| `tile-names` | The first BaseColor file names tile 1002 instead of 1001. |
| `tile-content` | Correct filename, wrong UDIM’s payload. |
| `no-paint` | Covered (46,47) stays black and the stroke disappears. |

[Fault exits and diagnostic log](/home/ash/.cache/p15-1213/verification-final/faults.tsv) · [FilmCraft reference](../P04-filmcraft-gates/report.md) · [EffectCraft reference](../P06-effectcraft-gates/report.md) · [SoundCraft file field precedent](../P09-soundcraft-gates/report.md) · [PhotoCraft reference](../P11-photocraft-gates/report.md) · [AniCraft cache-class precedent](../P13-anicraft-gates/report.md)

### MX1 failure classes

| MX1 class | Clause that closes it or bounds the claim |
|---|---|
| Known fixtures admit lookups or painted dots | Held post-freeze draws randomize row, direction, recipe and order. Whole-plane comparisons catch sparse dots. Fixed cases still cover every signed small step. |
| Missing cache dependency or weak identity | Held closed six-class binary cube, unchanged block reuse, byte-exact reader and producer receipts. Mesh and view changes across draws earn no walk credit. |
| Partial refresh or one direction skipped | The −2 to −1 stop forces each reciprocal gutter independently. Every signed 1–3 px endpoint step and every changed covered column is compared. |
| Undo restores a counter and forks to the wrong cached value | Last class must have a third value. Undo, Redo, Undo, third value and reverse return all produce separate delivery comparisons. |
| Collapsed history or a poisoned retry | Literal first stroke Undo and Redo cover both tiles. The wrong-role or wrong-set case refuses before publication, then tests the same-scope retry and its single Undo. |
| Damaged hit hidden by final mix | Held requires the actual full pre-mix paint return and baked coverage words plus the complete consumed planes. Wrong content can fail before display or encoding. |
| Legal edit has no observable effect | Admission checks 384 directed binary transitions and every fixed and reversible step in five domains. |
| Values land on a reduced-precision grid | The held draw independently discriminates binary16, 0.01 and 0.005 rounding for each float class. Cross-tile near-zero marks expose flushing. |
| Arithmetic passes tolerance | Each lossy stage has its own declared bound and near-band cases. Errors wholly inside those bounds, including zero-sign distinctions lost in U16, earn no credit. |
| Missing side, seam, endpoint, block or limit | Fixed steps run in both directions at both starting endpoints plus the one-texel stop. The gutter tests include 8 px reach, the adjacent outside column, fixed numeric endpoints and both seam sides. |
| Declared or logged bytes stand in for consumed bytes | Held records the actual guest, cache, native compositor, viewport texture, bake, writer and reader operands. |
| Guard ignores one identity or displayed value | Held substitutes sink, stage, branch, target, backend, format, tile and channel independently. The wrong-scope case must fail before any observable change. |
| Wrong sink, route or missing positive run | V, B and E run separately. Each first restore delivery and observed warm read belongs to that sink. |
| Payload agrees with wrong file or canonical field | Closed PNG layout and chunk policy, bit depth, dimensions, transfer role, file names, exact reimport bindings, and decoded pixels. |
| Operation or route absent from the row | Operations enumerate the two guest entry kinds, surface hit extension and graph outputs. CPU bake, viewport, native exporter, reader and history remain host actions. |
| Oracle or receipts outside the reviewed line | The row carries the equations, geometry, draw, admissibility, walker, receipt and file profile inline. |
| No exact joint witness | This report records the exact seed, values and order of a jointly admitted witness. The scratch log records the other seven. |
| Ambiguous behavior, comparison stage or units | Fixed origin and texel-centre mapping, U16 formulas, signed millimetre scale, viewport packing and exact PNG/reimport domains define the comparison. |
| Oracle cannot separate wrong algorithm | Binary mask, clamp, one-chart paint, reciprocal invalidation, near-chart repeat and reflection, wrong restore and written-file mutations all fail independently. Other chart and stroke types remain outside this proof. |

[MX1 failure-class source](../MX1-finding-classes.md)

### Validation and proof owed

Built the dependency-free probe from `~/.cache/p15-1213` with `cargo +stable build --release -j 3 --offline`. Ran `target/release/p15-texturecraft reference witness-files verification-final/replay.tsv`, then `target/release/p15-texturecraft replay verification-final/replay.tsv records-replay`, and ran the same binary for each fault. Clippy passed with warnings denied. The probe uses no app checkout or third-party dependencies.

From `plugins-home`, ran the prebuilt `xtask joins docs <scratch-joins>`. It exited 0. The TSV still has the study’s 100 rows and only TG174 differs. The joins report changed only TC-08, TC-19 and TC-23 seam totals. The computed hash was `cccb6bbe55ddc9c8`. `xtask joins docs --gates texturecraft <scratch-joins>` failed for both missing review files and passed with two scratch stand-ins, which were deleted. `xtask seams <scratch-joins> ..` verified 780 seams. [Validator diff](/home/ash/.cache/p15-1213/verification/joins.diff) · [Missing-review check](/home/ash/.cache/p15-1213/verification/gates-without.log) · [Scratch gate check](/home/ash/.cache/p15-1213/verification/gates-with.log)

Proof owed at the current hash includes RB52 and RB53, the native guest adapter, live receipt substitutions, observed warm source reuse and actual viewport, flatten, PNG writer and reimport executions. The scratch run settles numerical feasibility and the named counterexamples in its model. Cross-GPU comparison, project archive round trips, unequal tile sizes, normal channels, general seam topology, subtexel path filtering and exact resize replay remain uncredited.
