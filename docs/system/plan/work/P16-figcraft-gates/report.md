# P16 · FigCraft FG062 converted under X66 and X67

## Round 3 (P16c, 13 December 2026 UTC)

FG062 now specifies checks for all four RB68 findings. The proposed row hash is **`b320f57723d16b25`**. FG1/FG-C1 and FG2/FG-C1 each require RB93 and RB94 on this hash. RB69 accepted the round 2 row and independently reproduced the nine admissions for draws 1613–1615. Its original cases, admits, walk draws and rejection checks still apply. The new fixtures branch from case 1 and restore it before the round 2 cases. [FG062](figcraft.tsv#L58), [gate manifest](gates-figcraft.tsv), [RB68](../RB68-fg-review.md), [RB69](../RB69-fg-review.md).

The task is to edit a component and see the resolved blobs in its instances, both pictures, exports and the reopened document. Source `plugins-figcraft@3edf3755897f` exposes native `vector.create` in `crates/engine/src/cmd/create.rs:107–111`. The proposed SDK slot is `vector.generator`, permission `none`. The host owns the native writes. The null is empty, inherited or stale G content after a legal edit, an unconfirmed edit lost on delivery, or a file showing such content. Placement records and the randomness override and clear still require the adapter and an answer to owner question 13. [FigCraft seams](../../../apps/figcraft.md), [generator operation](../../../kinds.md#vectorgenerator1), [question 13](../../README.md#open-questions-for-the-owner).

### RB68 findings and X70 coverage

| Axis | Deciding check | Remaining scope |
|---|---|---|
| Small positive randomness | Test `n/20` for `n = 0…40` separately on M and I1. Include 0.1 and 1.95 on each target. Preserve the old endpoint and author refusals. Two independent drawn millionth values cover the interior distribution without changing walk admission. I1 at 0.1 has anchor 0 x −296.452747 units. A zero shortcut gives −289.620000 units. | A band of width at most δ = 0.05 with no interior net point and an error within the comparator bounds are uncredited. |
| Multi-batch optimistic replay | For each queued role, interleave the other editor's seed write at every position around one, two or three queued edits. Run fixed and held versions, inspect all pending IDs and both live views, and compare first canvas and player delivery after each event. FG2 takes SVG, PNG and a native archive while the view is still pending. With B first at depth two, A's seed 9 and I1 randomness 1.6 give x −336.524123 units. Applying only the newest local batch gives seed 8 and x −330.145978. | More than two editors, depth above three, other key combinations, illegal reorder on an author link and repair payload variants are uncredited. |
| Override presence | Test all four presence masks of I1 randomness and S size, then set or replace each independently, clear each present key, and Undo each operation. Check all sinks and typed save, both fresh readers and the effect of changing the main in the enabled reopen. Clearing case 1 I1 randomness gives x −323.783734 units. A sticky override gives −392.111201. Undo in draw 1613 state `1100110` restores width 67.525905 units and x −249.457197. An incorrect clear gives −252.729252. | Seed overrides, overrides on I2, other native override groups, clear on an absent key and Redo are uncredited. |
| SVG ties | With case 1 gap 10.0625 units, the x translation 62.0625 writes as `62.063`. A separate generated-path fixture runs both signs and both retained-digit parities with a binary64 neighbor on each side. Compare the exact transform token, the full tree from independent inputs and both import notes lists. | Other tie magnitudes, scale and shear coefficients are uncredited. |
| PNG alpha and screen bytes | Separate the premultiplied CPU capture, exact straight encoded bytes and premultiplied reader bytes. Force a fractional PNG edge at width 482.25 units and test three exact byte operands at the encoder. Enumerate every legal per-channel byte pair and run 256 separately drawn four-channel tuples each for encode, read and managed screen input. | Other profiles, formats, raster seams, padding modes and device delivery are uncredited. |

**Two editors reach depth three.** Three normal command transactions can leave one author's client before any acknowledgement. `engine/src/sharing/live/sync.rs:41–75` sends the active document's changes. `collab/src/client.rs:272–296,436–475` appends and sends each ordinary edit while older batches remain pending. The server accepts valid changes based on earlier sequences and relays the accepted batch in server order at `collab/src/server.rs:703–721,841–883`. A peer confirmation rebuilds the optimistic view from every pending batch at `collab/src/client.rs:634–667,791–813`. The runner enqueues seed, randomness and S width as separate field writes on distinct nodes and preserves each author's FIFO. Native diff breaks document edits down by node and field at `collab/src/diff.rs:30–48`. Scripted LiveLinks already support one event per `live_poll` at `engine/src/collab_live_tests.rs:75–129`. Pending save uses the live document held by `FileSnapshot::of` and the existing `file.saveAs` data route at `engine/src/cmd/file/save.rs:65–107,224–240,458–466`. Export reads the live session document at `engine/src/cmd/file/export.rs:119–138`. Every source path in this section is under the pinned app's `crates/`.

**Existing consumer paths.** Case 1 makes the player's Actual viewport and one-device-pixel scale explicit. The canvas compares the live `Retained` full, reuse and partial branches at `render/src/retained.rs:310–330,380–424,705–757`. The player observes same-revision reuse and same-picture reuse across a revision at `ui-egui/src/present/actions.rs:454–482,509–552`. A rename on a far-away rectangle drives the latter without changing P. Canvas and player compare the final resolved managed paint input to sRGB `screen_pixels` at `ui-egui/src/canvas/render_worker.rs:131–148`. The egui pin `c4550042e06a` `crates/epaint/src/image.rs:128–141` passes each RGBA tuple to `crates/ecolor/src/color32.rs:118–124`, which copies the four codes. The row withholds credit for other cache tiers and spatial orientations. X69 requires the real producer and consumer, including actual damage and paint, exclusive sink custody and fresh reads. [X67–X70](../../README.md#decision-log), [runner contract](../RN2-runner-contract.md), [checklist](../MX3-x67-checklist.md).

**SVG source and measured precision.** `doc/src/props.rs:1323–1327` stores gap as binary64. `layout/src/lib.rs:115–121,276–282,704–733` places the second child at padding plus first fixed width plus gap for this fixture. The terms 12, 40 and 10.0625 are dyadic. Relative to P, export subtracts its dyadic world origin and composes the identity-linear transforms using kurbo `Affine`. The probe compiled pinned kurbo 0.13.1 and ran that composition. The input to `num` was `0x404f080000000000`, and its product by 1000 was exactly `0x40ee4dd000000000`. Actual export uses `svg/src/lib.rs:108–114,166–172,543,644,1393–1424`. The runner checks the operand bits before comparing the token. All 12 modeled serialization operands passed.

| Binary64 tie (units) | Predecessor | Tie | Successor |
|---:|---:|---:|---:|
| +62.0625 | `62.062` | `62.063` | `62.063` |
| +62.1875 | `62.187` | `62.188` | `62.188` |
| −62.0625 | `-62.063` | `-62.063` | `-62.062` |
| −62.1875 | `-62.188` | `-62.188` | `-62.187` |

The independent SVG starts from the frozen fixture, accepted edit sequence, expected bounds and B's local points. Providing the geometry this way avoids the origin shift of `vector.create` at `engine/src/cmd/create.rs:278–300,441–448`. The candidate and the pinned bypass each run through `import_svg_with_notes` at `svg/src/import.rs:796–800,819–830`. The wrapper at :791 returns the frame alone. The native reader reseed is `s + 1` modulo 2^64, including the fixed maximum. Package-absent substitution requires zero guest calls and has no executing backend.

**PNG source and measured edge.** `render/src/lib.rs:552–555` gives 965 × 512 at 2×. The standalone primitive used tiny-skia 0.12.0 with the three white frame rectangles on the exact case coordinates and antialiasing from `render/src/draw.rs:239–258`. Pixel (964,256), in the inter-instance gap, was premultiplied white `[128,128,128,128]`. The source arithmetic at `render/src/lib.rs:598–615,648–652,713–727` gives straight white code 255. `render/src/images.rs:206–211,564–580` returns premultiplied code 128. Writing code 128 directly returns 64, a 64-code difference. At alpha 2 straight codes 127 and 128 both read as 1. At alpha 6 straight codes 42 and 43 both read as 1, so the straight-byte check catches ties-to-even. The closed file still requires sRGB intent 0 and density 1. [Measured pinned primitives](/home/ash/.cache/p16c-1213/artifacts/pinned-primitives.txt).

### Probe results

The reference passed all eight draws. The unchanged round 2 probe rejected all 22 historical wrong implementations on every draw. The round 3 probe rejected 154 additional wrong implementations on every draw, 1,232 of 1,232 runs. Those include RB68's four primary faults. The positive model checked 2,432 queue views across 288 schedules, 384 override checkpoints before the reopen legs and 96 SVG operands. The conversion arithmetic covered 32,896 premultiplied input pairs and 65,536 straight input pairs, plus the recorded tuple plates. [Round 2 rerun](/home/ash/.cache/p16c-1213/artifacts/round2-all.txt), [round 3 results](/home/ash/.cache/p16c-1213/artifacts/round3-all.txt), [fixed coordinates](/home/ash/.cache/p16c-1213/artifacts/fixture.txt).

| Removed check in the model | Wrong implementations that passed on all eight draws |
|---|---:|
| Randomness net and its low/high and independent draw controls | 79. Small randomness treated as zero, plus 39 misplaced-band faults per target. |
| Independent optimistic view formula at all consumers | 13. Newest-only replay, plus each possible dropped slot at depths 1–3 for each queued role. The remaining file checks still require the writer to consume the installed view. |
| Optimistic SVG, PNG or native snapshot source, tested separately | 6 per writer. Each combination of queued role and exact local depth can read confirmed state. |
| Override presence, Undo and reopen suite | 24. Twelve transition or persistence faults for each property. |
| Signed SVG ties and adjacent inputs | 13. Ties-to-even, four sign/parity cases rounding toward zero and eight wrong-side neighbor samples. |
| Independent SVG tree or notes check, tested separately | 1 per check. Candidate-derived reference or discarded import notes. |
| Exact PNG straight samples | 2. Premultiplied bytes written unchanged and ties-to-even. |
| PNG reader alpha, PNG sRGB intent or screen RGBA bytes, tested separately | 1 per check. Lost alpha multiplication, intent 1 or a screen pack that emits straight bytes. |

In each of the 13 removals the reference still passed, and every mutant outside the removed check still failed on all eight draws. The random probes ran alongside the fixed controls. Admission never used a fault result. The plate-specific faults are killed by fixed values. Replay, native persistence, destination custody and retained consumer faults are historical controls for the future runner. The SVG and native model compares fields and geometry. Its file values stand for the actual bytes and readers.

### Replay evidence

The baseline, walk, third values, edit order, origins and request hashes for all eight draws match the byte-for-byte round 2 witness, SHA-256 `523162060b979ceab31bae37309084f691868840f0279cfa201a85cb553cfd86`. Draw 1613 has 448 reachable edges with minimum change 5.455081 units. RB69 independently obtained 0.596641 units over its 120 covering steps. Its replays of 1614 and 1615 also pass all nine admissions. [Inherited complete witness](/home/ash/.cache/p16c-1213/artifacts/round2-witness.txt), [RB69](../RB69-fg-review.md).

| Draw seed | Admitted on try | Additional M randomness | Additional I1 randomness |
|---:|---:|---:|---:|
| 1613 | 16 | 1.983574 | 1.487347 |
| 1614 | 14 | 0.287712 | 1.235435 |
| 1615 | 67 | 0.278540 | 1.163416 |
| 1616 | 12 | 1.924487 | 1.778285 |
| 1617 | 17 | 1.406608 | 1.889557 |
| 1618 | 4 | 1.189035 | 1.606771 |
| 1619 | 9 | 0.927999 | 1.145509 |
| 1620 | 8 | 1.733035 | 0.102747 |

The additional randomness file records all 16 binary64 values and each request hash using the inherited probe's stand-in package bytes. The conversion file records 24 plates of 256 RGBA tuples, with exact input bytes and SHA-256. [Randomness witness](/home/ash/.cache/p16c-1213/artifacts/additional-draws.txt), [conversion plates](/home/ash/.cache/p16c-1213/artifacts/additional-plates.txt).

Run from `/home/ash/.cache/p16c-1213` with the existing Rust toolchain and offline caches.

```sh
round2/target/release/p16probe all
TMPDIR="$PWD/tmp" rustc --edition 2024 -O probe/src/main.rs -o target/p16c
target/p16c all
target/p16c fixtures
target/p16c draws
target/p16c plates
target/p16c ablate-Replay
CARGO_HOME="$PWD/cargo-home" TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target/primitives" \
  cargo run --manifest-path pinned/Cargo.toml --offline -j 3
```

The copied round 2 source matches SHA-256 `11e43a65c26f34e6a0341fa3ffd13c5b7a152e38ef5518a4b78cd6a700878213`. [Round 3 model](/home/ash/.cache/p16c-1213/probe/src/round3.rs), [kurbo and tiny-skia probe](/home/ash/.cache/p16c-1213/pinned/src/main.rs).

### Join and gate validation

- The scratch FigCraft table has 100 rows. FG062 is the sole changed row and has 12 columns.
- `xtask joins docs <copy>/joins` passed. Its report differs from the installed report only in FigCraft seam totals FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22. The study totals match.
- `xtask seams <copy>/joins ..` verified all 780 seams.
- `xtask joins docs --gates figcraft <copy>/joins` rejected missing reviews and a mismatched hash. It accepted exactly one row for each gate with the two matching stand-ins. Each stand-in contained one verdict line. Both stand-ins were deleted.
- `tools/xtask/target/debug/xtask joins docs --hash figcraft FG062 docs/system/plan/work/P16-figcraft-gates` returned `b320f57723d16b25`. The hash from the scratch join matches. [Validation output](/home/ash/.cache/p16c-1213/artifacts/validation.txt).

### Verification limits

The probe ran the arithmetic, protocol and mutation models plus the pinned affine and raster primitives. Full FigCraft sessions, actual guest dispatch and cache custody, native SVG tree/import notes, the PNG codec, live delivery and native save/reopen are unverified. The plugin-bearing v2 format, per-key placement and override records, randomness range enforcement, retained node marking and X69 recorder still need implementation and live control runs. Case 1 and the signed fixtures must reproduce their observed writer operands through that runner. The row stays `paper+converted`, with the two independent reviews still owed.

---

## Round 2 (P16b, 13 December 2026, 19:31–19:50 UTC)

**Writer P16b (Opus High).** Proposal only, not committed. Only FG062 changed: [figcraft.tsv](figcraft.tsv) differs from the installed join in one row (2 diff lines). FG062's refusal, saved, acceptance and evidence cells changed. Its operations, scopes, seams, compute, comparison and status cells did not. [gates-figcraft.tsv](gates-figcraft.tsv) proposes **FG1/FG-C1** and **FG2/FG-C1** at hash **`10221cea8a4eb60c`**, reviews RB68-fg-review.md and RB69-fg-review.md. Round 1's hash `5bcbf5e5ba63c1a3` is replaced.

**Answer.** Yes. All five RB54 findings close as row text. Each new requirement is either a fixed value or an observation already named in X69 (`obs.file_fields@1` and the seven others at version 1). None needs a new runner observable. Every value RB55 recomputed is unchanged: the six case numbers, draw 1613's 448 transitions (smallest change 5.455081 units), the covering array and the typed refusal. Round 2 adds five things:

- two new fixed cases, the native reopen (6) and the two-client blind writes (8);
- one new held clause, the blind writes repeated with drawn seeds;
- a frozen `mix` with test vectors;
- two admission rules, (8) and (9);
- revised rules (2) and (6).

The row stays executable against plugins-figcraft `3edf3755897f`. Every symbol it cites exists at that pin, checked with `git --no-lazy-fetch show`. It still needs the adapter work listed under "Not verified".

### RB54 findings → deciding clause

| RB54 finding | Deciding clause in the round 2 row | Observable | Probe wrong (exits 1) |
|---|---|---|---|
| **1. No winner for concurrent edits.** | **Case 8.** Two writable Sessions join one Server through scripted LiveLinks (`crates/engine/src/collab_live_tests.rs:47-69,208-227`). A writes seed 9 and B writes seed 8 blind, and both echoes are withheld. With B ordered first, A must show 9 before and after B's confirmation, and everyone settles at 9. With A ordered first, B must show 8 until its own echo, and everyone settles at 8. **Held 1** repeats this with the drawn walk and third seeds in both orders, credited independently of the adjacency exclusion. **Held 2** gives the serial driver: one ordered Sync at a time through `live_poll` (`events.rs:171`); author, batch, server sequence, pending IDs, installed document and first consumer recorded before the next message; confirmations and repairs drained; both views and the server equal the expected state; Undo on the author only. | `obs.first_delivery@1`, `obs.handoff@1`, `obs.native_state@1` | `LatestOverPending`, `NoReplay` (the hard counterexample) |
| **2. SVG rounds local numbers and the translation separately; a fill-only writer passed.** | **Case 5.** The blob is written as a path in G's local space under `matrix(1 0 0 1 tx ty)`, and `num` rounds each operand on its own (`crates/svg/src/lib.rs:108,130,166-172,644`). I1 has translation 60 12 and local start 248.389,48, which composes to 308.389,60. The full ordered SVG tree must equal FigCraft's own export of the bypass scene with B as a native path. The tree covers viewport, groups, transforms, IDs, path commands and closure, fill paint and rule, stroke, clipping, masks, filters, visibility, order, opacity, blend and no extra node. `import_svg` must report no warnings. Admission (6) now runs on the serialized operands. New admission (8) requires an operand where num(c) + num(t) differs from num(c + t). | `obs.file_fields@1` | `SumRounding`, `FillOnly`, plus round 1's `SvgTruncate` |
| **3. pHYs at 5,669 px/m halves default placement.** | **Case 5.** The PNG must have exactly IHDR (960 × 512, depth 8, type 6, compression, filter and interlace 0), then sRGB intent 0, then one contiguous IDAT run, then a final IEND. Signature, lengths and CRCs must be valid. On reimport with no sizing arguments the file must be sRGB at density 1 and placed at 960 × 512 units (`crates/format/src/density.rs:6-20`). | `obs.file_fields@1` | `PhysWriter`, plus round 1's `PngNoSrgb` |
| **4. Explicit-override saver; fallback-only enabled reader; NativeReopen exempted from the hit check; guest run on NativeFallback.** | **Case 6.** The file must be the plugin-bearing v2 envelope with exact archive members and image index. Its complete typed document comes after native save preparation, with no repairs. I1's override set holds randomness 1.5 only, I2's override set is empty, and no seed override appears anywhere. The enabled reader must run cold wasm evaluation and serve a warm repeat hit in the same process. In a disposable enabled reopen, only M's seed changes to 8, and I1 and I2 must follow (case 2's numbers) while I1 keeps 1.5. The package-absent reader must make zero guest calls, emit an explicit substitution receipt and draw the stored fallback; it is exempt from the hit rule. **Held 2** saves every native state from the continuing live session and repeats the reseed with s + 1. | `obs.file_fields@1`, `obs.route_trace@1`, `obs.native_state@1` | `ExplicitOverrideSaver`, `FallbackOnlyEnabled`, plus round 1's `FallbackFromMain` |
| **5. Frozen fixture; live retained consumers; frozen mix; four invalid pairs; refusals counted as witnesses.** | **Case 1** freezes P height 256, padding 0, S 40 × 96, the instances at height 120, start alignment, no wrap, no size limits, all paints, clipping off, visibility and the canvas and player at one pixel per unit. **Case 5** freezes the export settings (`contentsOnly` and `includeBoundingBox` true, the three SVG options false). **Cases 2 and 4** and **held 2** keep one `Retained` (`retained.rs:296`) and one `Presenter` (`present.rs:320`) alive for the whole sink run. The runner observes node values, damage, texture selection and the first committed full-resolution picture, and tracks held previews separately. **Held 2** defines `mix` as SplitMix64 with three test vectors and u_0…u_8 for seed 7. **Case 7** and **held 2** test all four invalid target and value pairs at each editor: refusal at the author, no history, no outbound change, no dispatch and no store. Admission (2) counts only successful witnesses. New rule (9) keeps every small step inside the credited ranges. An I1 size step starts from the effective width, and its Undo clears the override. | `obs.first_delivery@1`, `obs.presented_frame@1`, `obs.delivered_plane@1`, `obs.compositor_branch@1`, `obs.handoff@1` | `StaleRetained`, `MainOnlyNegativeClamp` |

**RN1r.** Every bound observable must read an operand on the normal path. A host label is diagnostic only. The row says this once, in held 2, for all eight observables. The PNG and SVG field checks and the closed-file typed document are runner-side as written. The other seven depend on RN2's frozen recorder (RN1r §1), so FG1 credit waits for that recorder. This is the same status as every other X69 row.

### Probe (measured)

**Source.** `~/.cache/p16b-1213/probe/src/main.rs`:

- copied from the round 1 probe, which is unchanged in `~/.cache/p16-1213/`;
- 1,578 lines of dependency-free Rust with no comments;
- SHA-256 `11e43a65c26f34e6a0341fa3ffd13c5b7a152e38ef5518a4b78cd6a700878213`.

**Build.** `TMPDIR=~/.cache/p16b-1213/tmp CARGO_TARGET_DIR=~/.cache/p16b-1213/target cargo build --release --offline -j 3`. `p16probe selftest` passes the SHA-256 "abc" vector.

**What changed from round 1.** The model now covers:

- the SVG tree with operands rounded separately;
- the PNG chunk sequence and its reimport density (a port of `density_from_pixels_per_meter`);
- the typed native records with per-instance override sets;
- a fresh reader process per native check, with cold, warm and reseed reads;
- fallback drawn from the live session's save, with no guest call;
- one retained picture per placement on the canvas and player, kept across the run;
- all four refusal pairs, checked for no state, history or depth change;
- a two-client last-writer-wins model, checked at every delivery.

**`p16probe all` exits 0** (`all.txt`, SHA-256 `7a638755…556cc7`):

- the reference passes all 8 draws, with 20,592 compared steps, 60,431 warm hits and 1,345 misses;
- each of the **22** wrong implementations fails all 8 draws.

`p16probe <name>` exits 1 for each of the nine new names below and 0 for `reference`.

| New wrong implementation | First failure on draw 1613 |
|---|---|
| `LatestOverPending`: installs the latest received value over a pending edit, then recovers at the echo | Fixed blind writes, B first. After server sequence 1, A shows seed 8 instead of 9. I1's anchor 0 x is −327.613104 instead of −333.592615 units. |
| `NoReplay` (hard counterexample): as above, but takes its own echo as acknowledgement only | Same first failure. With per-delivery checks ablated it still fails at settle in **both** orders: A settles at 8 with B first, and B settles at 9 with A first (`settled-only.txt`). |
| `SumRounding`: bakes the translation into the coordinates and rounds the sum | SVG first delivery: `transform matrix(1 0 0 1 0 0)` instead of `69.425 12`. On draw 1613, 10 of 54 I1 operands and 13 of 54 I2 operands round differently split than summed. Example: local 243.851233336 + 69.425371 gives 313.276 split and 313.277 summed. |
| `FillOnly`: right coordinates, wrong fill colour | SVG first delivery: fill `#e8731a` instead of `#1a73e8` |
| `PhysWriter`: adds pHYs 5669 5669 1 | PNG first delivery: an extra chunk. The reimport is placed at 523.5 × 256 instead of 1047 × 512 on this draw, and at 480 × 256 instead of 960 × 512 at case 5. |
| `ExplicitOverrideSaver`: saves each instance's effective seed and randomness as overrides | NativeReopen first delivery: the typed record has `i1_seed: Some(..)`. With field checks ablated, the disposable reseed still fails it, off by 173.70 units. |
| `FallbackOnlyEnabled`: the enabled reader draws the stored fallback | NativeReopen first delivery: route `cold wasm false`. With field checks ablated, the reseed fails it, off by 173.70. |
| `StaleRetained`: marks only M's owner node on main seed and randomness edits | Canvas, fixed main seed 0 (local): off by 162.76 |
| `MainOnlyNegativeClamp`: refuses −0.25 on M but stores I1's −0.25 as 0 | The fourth refusal pair stores a value |

All 13 round 1 wrong implementations still fail all 8 draws, with the same first failures (`all.txt`).

**Ablations.** `P16B_ABLATE=<name> p16probe all` removes one clause. Each removal lets exactly the expected wrong implementation pass. Every other wrong one still fails all 8 draws, and the reference still passes, except where noted.

| Ablation | Removed clause | Now passes |
|---|---|---|
| `settled` | Per-delivery view check in cases 8 and held 1 | `LatestOverPending`. `NoReplay` still fails in both orders. |
| `fresh` | One `Retained` and one `Presenter` alive across the run | `StaleRetained`. RB54's "a fresh player per comparison hides that defect" is reproduced. |
| `three-refusals` | Fourth invalid pair (I1, −0.25) | `MainOnlyNegativeClamp` |
| `numbers-svg` | Full SVG tree | `FillOnly` |
| `header-png` | Chunk sequence and reimport density (IHDR and sRGB only, as in round 1) | `PhysWriter` |
| `native-geometry` | Typed document, route and reseed (geometry only) | `ExplicitOverrideSaver`, `FallbackOnlyEnabled` |
| `native-fields-only`, `native-edit-only` | Either the reseed or the typed document and route | Nothing. Each of the two native wrongs is caught twice, independently. |
| `sum-reference` | Round 1's sum-rounded SVG reference | **The reference fails all 8 draws.** RB54's "a correct writer fails" is reproduced, and admission (8) guarantees a split-rounding witness on every draw. |

**Walk-only** (`P16_WALK_ONLY=1`, `walkonly.txt`): `PlayerLag`, as in round 1, and `MainOnlyNegativeClamp` pass. All 20 others fail all 8 draws. The refusals are fixed witnesses, which is why the fixed refusal set is required.

**Draws.** Six of the eight baselines are the round 1 baselines: draw seeds 1613 and 1616–1620, admitted after 16, 12, 17, 4, 9 and 8 tries. The new rules rejected round 1's draws for seeds 1614 and 1615. They are redrawn after 14 and 67 tries instead of 8 and 8. In 2,000 sampled raw draws, rule (8) was the first rejection reason 8 times and rule (9) 15 times. `witness.txt` (SHA-256 `52316206…dcfd86`) lists every drawn value, every baseline request hash and the split-rounding count per placement. Rule (8) held on every draw: on draw 1619, I1 has 0 split-rounding operands and I2 has 2.

**Fixed values** (`fixture.txt`, SHA-256 `3a8eb2b8…a7a4b1`):

- `mix` vectors: mix(0) = `0xe220a8397b1dcdaf`, mix(1) = `0x910a2dec89025cc1`, mix(7) = `0x63cbe1e459320dd7`.
- u_j for seed 7: 0.465192451, 0.107775733, 0.908213199, 0.263163697, 0.557207501, 0.168960066, 0.227477799, 0.809739497, 0.524069486.
- I1 anchor 0 x: −392.111201 at seed 7, −327.613104 at seed 8, −333.592615 at seed 9 (RB54's numbers).
- I1 with randomness 0: anchor 0 x = −289.62.
- Case 5 SVG: I1 translation (60, 12), raw local (248.388799278, 48), written (248.389, 48).

### Validation (measured, 19:41–19:43 UTC)

The installed `docs/system/plan/joins` and `gates` were copied to `~/.cache/p16b-1213/plan/`, with this row and manifest installed in the copy. The prebuilt `tools/xtask/target/debug/xtask` was used and not rebuilt.

- **`joins docs <copy>/joins`.**
  - Exits 1 with no manifest ("converted rows need a gate manifest naming them").
  - Exits 0 once the manifest is installed.
  - Its report differs from the installed joins only in five FigCraft seam lines: FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22. These are round 1's changes, since round 2 changes no seam. The figcraft summary line is unchanged.
- **`--hash figcraft FG062`** prints `10221cea8a4eb60c`, for the copy and for this folder.
- **`--gates figcraft`.**
  - Exits 1 with no reviews ("No such file").
  - Exits 0 with two stand-ins in `<copy>/work/` holding `Verdict FG062: accept 10221cea8a4eb60c` (FG1/FG-C1 1, FG2/FG-C1 1).
  - Exits 1 when one stand-in holds a one-digit-changed hash ("does not accept").
  - The stand-ins were deleted.
- **`seams <copy>/joins ..`** prints `seams 780 verified`.

### MX1 classes (round 2 changes in bold)

| MX1 class | Closed by | Residual |
|---|---|---|
| Known fixtures admit a lookup | Held draws, 8 per run, replayed from recorded values. **Held 1 draws the blind-write seeds.** | A lookup of cases 1–8 still fails the draws |
| Key omits a dependency | Closed list of 7 classes plus origin, on every sink | Held inputs stay uncredited |
| Partial refresh or one direction | Steps of ±1 to ±3 from the baseline and 5 covering states. **Live `Retained` and `Presenter`, with first committed picture and repeat.** | Damage inside one anti-aliased band is not modelled |
| Undo counter collision | Undo after every witness, then Undo plus a third value. **Undo on the author only.** | Redo is not exercised |
| History boundaries or failed draft | **A refusal adds no history, outbound change or dispatch. Confirmations and repairs are drained before the next step.** | No failed-batch retry |
| Damaged hit hidden by the final mix | Consumed geometry is compared, not only pixels | — |
| Legal edit with no effect | Admission (1) and (2). **Refusals are excluded from (2).** | — |
| Value on the rounding grid | Admission (5)–(7). **(6) on serialized operands, and (8) split versus summed rounding.** | Errors below 1e-3 |
| Wrong arithmetic within tolerance | Tolerance 1e-3 against changes of at least 0.5 | Sub-tolerance arithmetic |
| Missing side, endpoint or boundary | Every endpoint is fixed. **All four invalid pairs. (9) keeps steps in range.** | Renderer tile seams |
| Declaration stands in for consumption | **Cold wasm in the fresh reader through `obs.route_trace@1`. Fallback with zero guest calls and a substitution receipt. Every hit followed to its cold producer.** | Seven observables wait for RN2's recorder |
| A guard ignores a field | **Typed refusal at the author on all four pairs. The typed document includes override absence.** | No writer refusal case |
| Wrong sink or missing positive run | Six sinks, each restored. **Two clients' canvas and player in cases 8 and held 1.** | Clipboard, PDF and other formats uncredited |
| Header or canonical field unchecked | **Full SVG tree. Exact PNG chunk sequence and reimport density. v2 envelope, members and complete typed document.** | Display P3 is held out |
| Operation outside the declared surface | Only `vector.generator` reading frame bounds | Override group and range refusal are adapter work |
| Obligations outside the row | **`mix`, its vectors, the fixture paints and sizes, and the export settings are now in the row.** | — |
| No replayable joint witness | `witness.txt` lists every value. **`mix` is defined in the row, not a stand-in.** | — |
| Ambiguous expectation or units | **Server-order last-writer-wins with pending replay, stated with expected views at each delivery** | The override rule waits on owner question 13 |
| Fixtures cannot separate algorithms | Admission separates the binary16, grid, clamp, truncation **and sum-rounding** variants | Other blob algorithms may coincide on some draws |

### Not verified (hypothesis)

- **Nothing ran in FigCraft.** No adapter, guest, live session, renderer, SVG import, PNG codec or native reopen ran. The probe models what each sink consumes or writes, and its two clients model last-writer-wins with pending replay as `crates/collab/src/client.rs:626-667` describes it. It is not the Room harness.
- **The SVG tree.** The probe's tokens stand for the tree. They are not FigCraft's writer output. The row compares against FigCraft's own export of the bypass scene, so it does not depend on the probe's token spelling.
- **Adapter work still needed.**
  - the `vector.generator` slot;
  - per-key placement records (FG-04);
  - an instance override set for placement parameters, which needs owner question 13, still open;
  - the typed range refusal;
  - node marking for record changes;
  - the v2 envelope writer (`crates/figcraft-format` writes v1 today, per RB54).
- **The runner.** Seven of the eight observables need RN2's recorder, and FG1 credit waits on it.
- **Blind writes.** The two blind writes to one property rely on `docs/system/persistence.md:1507-1514`: last-writer-wins applies only where the native policy permits ordering an independent blind replacement as one write. Question 13 stays open (`plan/README.md`).
- **Not re-derived.** I did not recompute RB55's covering-step minimum of 0.596641 units. Draw 1613's values are unchanged, and admission still requires at least 0.5 on every covering step.
- **Scope of the joins copy.** My joins copy was taken at 19:41. This proposal touches only figcraft.

---

## Round 1 (P16, 13 December 2026, 19:00–19:20 UTC; superseded by Round 2 where they differ)


**Writer P16 (Opus High), 13 December 2026, 19:00–19:20 UTC.** Proposal only, not committed. Only FG062 changed. Every other line of [figcraft.tsv](figcraft.tsv) equals the installed join (diff: 2 changed lines, one row). [gates-figcraft.tsv](gates-figcraft.tsv) proposes gates **FG1/FG-C1** (canvas and prototype player) and **FG2/FG-C1** (SVG, PNG and the native file), hash **`5bcbf5e5ba63c1a3`**, reviews RB54-fg-review.md and RB55-fg-review.md. FG-C1 is the rule this row defines for cached geometry on a collaborative, component-based host.

**Answer.** Yes. The template carries over in one round, with three FigCraft changes:

- The cached inputs are **resolved** inputs. They are a main component's values as each instance resolves them, plus the frame bounds that auto layout gives the generator.
- **Edit origin is an edit class.** Every walk step and every fixed witness runs once as a local command and once as a peer batch.
- **FigCraft's two host-owned caches compare document nodes**, not placement records. The adapter must turn every record change into a change of the owner node, and the row tests that on the canvas and in the player.

The probe passes the reference on all 8 draws. Each of 13 named wrong implementations, including both hard counterexamples, fails all 8 draws.

### Why FG062

FG062 is Blobs: a seeded closed organic shape (`vector.generator`, status `paper`, in the A1 sample). Per [kinds.md `vector.generator@1`](../../../kinds.md) it "may read the frame bounds it fills", so its output depends on layout. On FigCraft that frame can sit inside a main component, under auto layout, edited by two people. Every edit class the brief names therefore reaches one placement:

- main component edits;
- instance overrides;
- the instance's own size;
- remote edits.

Rejected candidates:

- **FG107 (warp).** A command that writes a new native path once (saved "New native path, original unchanged"). The host caches no plugin output.
- **FG043 (connector).** A command too. For `element.object` connectors, the host re-evaluates the anchored geometry "with no entry call" ([apps/figcraft.md §4](../../../apps/figcraft.md)). No plugin result is cached there either.
- **FG061 (text on path).** It needs `missing:text.path`.
- **FG065 (raster generator).** It would duplicate the pixel template without the layout dependency.

### What the source says (plugins-figcraft `3edf3755897f`)

All rows are **source**. E, R, S and U stand for `crates/engine/src`, `crates/render/src`, `crates/svg/src` and `crates/ui-egui/src`.

| Fact | Where |
|---|---|
| Instance layers are real nodes copied from the main. Each copy records its `source` and its override groups. When a main changes, every instance is rebuilt and its overrides are re-applied. The override groups include `size`, `padding`, `gap` and `resizing`. An instance's own resizing is its own. Plugin parameters have **no** override group today. | E/assets/components.rs:1–34 |
| Main-to-instance propagation runs in `sync_after_edit`, called by `normalize` after every local command. | E/assets/components/patch.rs:17. E/derived.rs:29,97 |
| A peer's batch enters through `client.receive(m, &EngineRecompute)`, which runs `normalize`. It is then installed by `apply_remote`, which swaps the whole document, bumps `revision` and leaves undo history alone. No command runs, so the command path (`guard::run`, `normalize_edit`) and its events are skipped. | E/sharing/live/sync.rs:281,316. E/sharing/collab.rs:17–23. E/sharing/live/events.rs:109–129. E/session/exec.rs:174–194 |
| In a live session Undo is per user (`client.undo`). `collab.diff` refuses "undo" because of that. | E/sharing/live/sync.rs:159. E/sharing/collab.rs:39–41 |
| The canvas keeps its last image. It redraws only the areas of nodes for which `doc.changed_ids(&last.doc)` reports a change, and a page-level change forces a full redraw. The comparison is between nodes. | R/retained.rs:1–7,296,478–499,705 |
| The prototype player works on its own copy of the document and copies the editor's document whenever it changes. It keeps a whole-frame texture while `same_picture` holds. `same_picture` compares variables, styles, profile, images, ancestors and subtree **nodes**. A responsive prototype re-runs layout on the player's copy. | U/present.rs:1–16,146–159. U/present/actions.rs:509–535. E/cmd/proto.rs:314 |
| Auto layout gives fill children the remaining main-axis space. | crates/layout/src/lib.rs:501–525,674 |
| File export projects `for_export` and dispatches by format. SVG writes `width`, `height` and `viewBox` from the export bounds. Numbers are rounded half away from zero to 0.001 by `num`. The importer is `import_svg`. | E/cmd/file.rs:393–399. S/lib.rs:108,1429–1431. S/import.rs:791 |
| A PNG export renders `area_pixels` = ceil(side × scale − 1e-6). An sRGB document gets an `sRGB` chunk with intent 0 right after IHDR. Display P3 gets `iCCP` and `cICP` instead. | R/lib.rs:552,689,727 |
| Native save and load go through `save_bytes_with_versions` and `load_bytes_with_versions`. | crates/format/src/lib.rs:578,618 |

**Consequence (source → hypothesis).** Two caches can go stale. The adapter's plugin result cache is the obvious one. FigCraft's host-owned caches are the second, because placements live "in a typed extension section of the native document keyed by document-local owner node" ([apps/figcraft.md §6](../../../apps/figcraft.md)). A seed edit, or a randomness override, that changes only the record changes no node. `changed_ids` and `same_picture` would then reuse the old picture. This is the FigCraft form of CV8's host-owned cache. The row catches it on the canvas and player sinks (wrong 4 below).

### The four decisions the brief asked for

1. **Remote edits are an edit class.** Every walk step carries a drawn origin: the local editor or a second editor in the same live session, with at least two of each. Every fixed witness runs once from each origin. A peer edit arrives through `Client::receive` and `apply_remote`, which skips the command path. A cache refreshed only by local commands therefore serves the old blob (hard counterexample 2, wrong 2).
2. **Main edits and instance overrides are separate classes.**
   - Four main component edits (seed, randomness, S width, gap) reach every instance that does not override them.
   - Two instance overrides on I1 (randomness, S size) reach I1 only.
   - P's width is the instances' own size.
   - I1 overrides randomness at baseline but not S size. A main S-width edit therefore reaches I1 until the S-size override is set, and again after it is undone.
   - I2 never overrides anything, so every main edit is visible through I2.
3. **Sinks.** Six are credited:
   - the canvas (`Retained::render`);
   - the prototype player (own copy, responsive off);
   - SVG export;
   - PNG export;
   - the native file reopened in a fresh process with the package (re-evaluation);
   - the native file reopened without the package (saved fallback).

   Each is restored and walked on its own.
4. **Written fields.** Every field FigCraft's own readers consume is bound:
   - **SVG:** root `width`, `height` and `viewBox`, and every path number. They are compared with B rounded by `num`, and `import_svg` must read them back.
   - **PNG:** IHDR width and height from `area_pixels`, 8-bit RGBA, the `sRGB` chunk with intent 0, no `iCCP`, and decoded pixels.
   - **Native file:** the placement record fields (seed, randomness and I1's override) and the fallback paths of every instance. They are checked by reopening without the package.

### The row (summary; the row text is normative)

**Oracle B (Blobs v1).** For frame bounds w × h, seed s, randomness r and 9 anchors:

- u_j is the top 53 bits of mix(s ⊕ mix(j+1)), divided by 2⁵³.
- The radius factor is ρ_j = 1 − r·u_j.
- Anchor P_j is (w/2 + 0.36·w·ρ_j·cos θ_j, h/2 + 0.36·h·ρ_j·sin θ_j), with θ_j = 2πj/9.
- The handles are P_j ± (P_{j+1} − P_{j−1})/6.

Every control point lies in [0.02, 0.98] of the frame, so the output stays inside the bounds. Instance resolution follows FigCraft's own sync. A cold bypass run must show every S and G at the bounds the row computes.

**Six fixed cases:**

1. The worked fixture: three G frames, anchor 0 in each, and an anchor of I1 past the centre.
2. A peer sets the main seed to 8. All three anchors move. A cache keyed on I1's own overrides fails.
3. A local S-size override of 64 inside I1. I1 only.
4. A peer sets the gap to 20. All three G frames change, and the player shows the same I1 and I2.
5. SVG, PNG and native file fields, and the reopen without the package.
6. Randomness 1.6 is accepted. 2.5 and −0.25 are refused.

**Held clause.** It carries:

- the draw and its seven admission rules;
- the closed list of seven classes plus the edit origin, and the held inputs;
- the six sinks with source references;
- the fixed witnesses: endpoints, ±1, ±2 and ±3 steps, and refusals, each from both origins;
- five covering-array states;
- the prime, warm hit and walk;
- Undo by the editor who made the last step, then a third value;
- the return pass;
- the comparators, compositor and receipts.

**Credited ranges.**

- Randomness 0 to 2. Values above 1 make radius factors negative, which is the geometric form of the "negative channel" in X67 (11) and (13).
- Seed: the full 64-bit range.
- S width and I1's S-size override: 8 to 120.
- Gap: 0 to 40.
- P width: 240 to 640.

Every endpoint is a fixed witness.

**Seams.** The original six are kept. Five existing seams are added, each needed by the walk:

- FG-02 (`layout_frame`): fill bounds.
- FG-03 (`grouped`): undo.
- FG-04 (`PluginData`): collaborative record sync.
- FG-08 (`owning_instance`): instance resolution.
- FG-29 (`merge_fields`): remote merge.

None was dropped. Symbols that have no seam ID are cited inline in the row (`apply_remote`, `Retained`, `same_picture`, `num`, `import_svg`, `area_pixels`).

### Feasibility witness (measured)

**Probe.** `~/.cache/p16-1213/probe/src/main.rs`:

- dependency-free Rust, no comments, SHA-256 `6c4d24ec945ef2824b2d5f6de7608e6a5416dce61fa1ebc99da91de4a97ec359`;
- built with `cargo build --release --offline -j 3` under `~/.cache/p16-1213`;
- has its own SHA-256 implementation; `p16probe selftest` checks it against the "abc" vector.

**Outputs.**

| Command | File | SHA-256 |
|---|---|---|
| `p16probe witness` | `~/.cache/p16-1213/witness.txt` | `620d93f6…a636d0f5` |
| `p16probe all` | `all.txt` | `df0250b7…d47ca0` |
| `p16probe fixture` | `fixture.txt` (the case numbers) | `ed0e1a6c…308743` |

The probe's mix function is SplitMix64. It stands in for the kit hash, which does not exist at the clean kit pin `7c9c70be34e1` (**hypothesis** that admission rates carry over).

**First admitted draw (draw seed 1613, admitted after 16 tries).** Every drawn value:

| Class | Baseline | Walk | Third |
|---|---|---|---|
| main seed | `0x35b6de1131894bfa` | `0x74e993a298166d86` | `0x8030affe54aef744` |
| main randomness | 0.575513 | 1.074468 | 1.407208 |
| main S width | 44.732006 | 92.725103 | 32.147292 |
| main gap | 12.693365 | 4.775810 | 18.853882 |
| I1 randomness override | 1.881654 | 1.108745 | 1.588593 |
| I1 S size override | none | 67.525905 | 57.283532 |
| P width | 523.185190 | 365.780842 | 428.601214 |

**Walk order and origins:** I1 randomness (local), main seed (local), I1 S size (remote), main randomness (remote), main gap (remote), P width (local), main S width (remote).

**Baseline requests.**

| Placement | Origin | Bounds | Request SHA-256 |
|---|---|---|---|
| M | (93.925371, −168.25) | 238.574629 × 96 | `cdba5414…711f85` |
| I1 | (−631.074629, −288.25) | 441.759819 × 96 | `c3a07bb3…d36b54` |
| I2 | (−631.074629, −152.25) | 441.759819 × 96 | `4eb37bf2…91a545` |

I1's radius factors run from −0.740233 to 0.883298. SVG anchor 0 of I1 is (311.203, 60). The PNG header is 1047 × 512 with sRGB.

**Admission at this draw.** All 448 one-edit transitions change B by at least **5.455081 units** on the canvas set and on the player and export set. Each of the following also passes admission: every fixed witness, the ±1, ±2 and ±3 steps from the baseline and from all five covering-array states, the Undo-then-third step and every return step.

**The other seven draws.**

- Draw seeds: 1614 to 1620.
- Tries to admit each: 4 to 17.
- Smallest transition change: 1.525 to 4.573 units.

About 7% of raw draws are admitted. In a sample of 2,000, the rejections were mostly reduced-grid randomness, values too close together and origin balance.

**Covering array.** `p16probe witness` confirms that rows 1111000, 1100110, 1010101, 0101111 and 0011011, together with the all-zero baseline, give every pair of the seven classes all four value pairs. The columns are distinct 3-subsets of {1…5}.

**Case numbers.** `p16probe fixture` prints the case 1–6 numbers in the row. One check by hand: M's anchor 0 is x = 84.5 + 124 + 0.36·248·0.767404 = 277.0146. The probe gives 277.013809, and the difference is rounding of u0 in the hand check.

### Wrong implementations (measured over the eight draws)

`p16probe <name>` exits 0 for `reference` and 1 for each wrong one. `p16probe all` exits 0: the reference passes all 8 draws with 20,496 compared steps and 49,898 warm hits, and every wrong implementation fails all 8.

| # | Wrong implementation | Class | First failing step on draw 1613 |
|---|---|---|---|
| 1 | **Instance cache keyed on the instance's own overrides and bounds, not on the main's values** (hard counterexample) | key omits main revision | canvas, fixed main seed 0 (local): off by 162.76 units |
| 2 | **Cache invalidated only by local commands** (hard counterexample) | remote edit missed | canvas, fixed main seed 0 (**remote**): off by 162.76 |
| 3 | Cache keyed on parameters but not frame bounds (P04/P06's cache missing its upstream plane, adapted: layout is the upstream input) | stale cache | canvas, fixed S width 8: off by 28.70 |
| 4 | Canvas and player reuse keyed on node fields while records live outside the node (FigCraft's `changed_ids` and `same_picture`) | host-owned cache | canvas, fixed main seed 0: off by 162.76 |
| 5 | Instance ignores its randomness override | override leak | canvas first delivery: off by 181.89 |
| 6 | Cache keyed on history depth (restored by Undo) | Undo collision | canvas, second fixed witness: off by 153.80 |
| 7 | Radius factor floored at 0 | out-of-range clamp | first delivery: off by 120.21 |
| 8 | Randomness clamped to 1 | out-of-range clamp | first delivery: off by 122.77 |
| 9 | Guest rounds coordinates to 0.01 | rounding grid | first delivery: off by 0.004994 (tolerance 1e-3) |
| 10 | SVG writer truncates instead of rounding | written-file field | SVG first delivery: off by 0.001 (tolerance 5e-4) |
| 11 | PNG without the `sRGB` chunk | written-file header | PNG first delivery: header mismatch |
| 12 | Native fallback of instances written from the main's record | written-file field | native fallback first delivery: off by 181.89 |
| 13 | Player shows its previous picture on the first delivery after a restore | first delivery | player, restore before covering state 0: off by 204.23 |

**Walk-only ablation** (`P16_WALK_ONLY=1`, fixed witnesses and covering states removed; `walkonly.txt`, SHA-256 `91d07769…5ca0`):

- Twelve of the 13 still fail all 8 draws.
  - The two hard counterexamples fail in the walk itself: wrong 1 at the main seed step, wrong 2 at the first remote step.
  - Wrong 6 fails at the third value after Undo.
- **Wrong 13 passes all 8.** Without the extra per-sink restores, the player's first delivery has no earlier picture to lag behind. This supports the rule that the first delivery is compared after **every** restore (X67 (6)), not only once per sink.

The probe models geometry at every sink. The PNG and canvas pixel comparisons, and the codec bytes, are represented by geometry plus the header fields. Nothing was rasterized.

### MX1 class checklist

| MX1 class | Closed by | Residual |
|---|---|---|
| Known fixtures admit a lookup | Held draw after freeze, 8 draws, replay from recorded values (X65, X67 (4), (8)) | A lookup of cases 1–6 still fails the draws |
| Key omits a dependency | Closed list of 7 classes plus origin, walked on every sink. Wrongs 1, 2, 3 and 5 | Held inputs (variables, modes, motion, nested instances, other overrides) are uncredited |
| Partial refresh or one direction | ±1, ±2 and ±3 steps of each geometric class from the baseline and five covering states. Every control point of every G is compared. Wrong 4 covers record-only edits on the host-owned caches | Damage inside one anti-aliased pixel band is pixel-only and not modelled |
| Undo counter collision | Undo after every fixed witness, then Undo plus a third value. Wrong 6 | Redo and Undo of a peer's step on the peer's machine are not exercised separately |
| History boundaries or failed draft | Each edit is one native command or one peer batch. A refusal fails the step. The out-of-range refusals must store nothing | No failed-batch retry is tested |
| Damaged hit hidden by the final mix | Each sink compares the geometry its rasterizer or writer consumed, not only pixels. No mask follows G | — |
| Legal edit with no effect | Admission (1) and (2): more than 2e-3 and at least 0.5 units on every transition, on both sink sets | — |
| Value on the rounding grid | Randomness off the binary16 and 0.01 grids, and by effect. Admission (6) and (7). Case 1's 0.003809 and case 5's 308.388799 are fixed witnesses. Wrongs 9 and 10 | Errors below 1e-3 pass by design |
| Wrong arithmetic within tolerance | Tolerance 1e-3 against changes of at least 0.5. f32 coordinate storage is declared uncredited | Sub-tolerance arithmetic |
| Missing side, endpoint or boundary | Every credited endpoint is a fixed sample. Steps run in both directions. All four sides of G move under gap and width edits. Negative page coordinates for all instance anchors | Tile and band seams of the renderer are not exercised |
| Declaration stands in for consumption | Receipts bind the SHA-256 of the full resolved request. A cold bypass run checks the bounds | No read-capture runner (MX1 mechanism 4) |
| A guard ignores a field | Refusals must store nothing. The PNG header and SVG root are compared exactly. Wrong 11 | No writer refusal case |
| Wrong sink or missing positive run | Six sinks, each restored. Receipts name the sink and backend. No other sink's hit counts. Wrong 13 | Clipboard SVG and PNG, PDF, Vector Drawable, FIG, Jam, Penpot and HTML prototype are uncredited |
| Header or canonical field unchecked | SVG width, height and viewBox. PNG IHDR and `sRGB`. Native records and fallback paths. Wrongs 10–12 | Display P3 files (`iCCP`, `cICP`) are held out |
| Operation outside the declared surface | Only `vector.generator` reading its frame bounds. Edits are host commands or peer batches | The placement override group and typed range refusal are adapter work |
| Obligations outside the row | Oracle, draw, admission, sinks, walk, comparators and receipts are in the held clause | — |
| No replayable joint witness | Eight admitted draws with every value in `witness.txt` | Kit hash stand-in |
| Ambiguous expectation or units | Document units at zoom 1. SVG units after `num`. PNG pixels at scale 2. Codes per channel | The resolution rule for a plugin parameter override is this row's choice |
| Fixtures cannot separate algorithms | Admission separates the binary16, 0.01-grid, clamp and truncation variants. Each wrong one fails | A blob algorithm outside those may coincide on some draws |

### Validation (measured, 19:15–19:17 UTC)

The joins and gates were copied to `~/.cache/p16-1213/plan/`, with this row installed in the copy. The prebuilt `tools/xtask/target/debug/xtask` was used and not rebuilt.

- **`joins docs <copy>/joins`** exits 0. Without a manifest it exits 1 ("converted rows need a gate manifest naming them").
- **Report changes against the installed run** are FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22. The figcraft summary line is unchanged (100, 50, 48, 2, 0, 0, 21, 92, 0).
- **`--hash figcraft FG062`** gives **`5bcbf5e5ba63c1a3`**.
- **`--gates figcraft`**:
  - exits 1 without reviews ("No such file");
  - exits 0 with two stand-in files containing `accept 5bcbf5e5ba63c1a3` in `<copy>/work/` (FG1/FG-C1 1, FG2/FG-C1 1);
  - exits 1 with one stand-in carrying a one-digit-changed hash ("does not accept").

  The stand-ins were deleted.
- **`seams <copy>/joins ..`** reports 780 verified.

### What is not verified (hypothesis)

- **Nothing ran in the app.** No app, guest, runner, renderer, codec or live session ran. The pixel tolerance (2 codes), the cold CPU render and the `import_svg` round trip rest on source reading, not on a run.
- **Adapter work that does not exist yet.** The row assumes:
  - the `vector.generator` slot;
  - placement records that sync per key (FG-04);
  - a new override group for placement parameters, re-applied by `sync_after_edit`;
  - a typed range refusal for randomness;
  - marking the owner node changed whenever its record changes.

  The owner or lead should confirm that an instance may override a placement parameter. FigCraft has no such group today (components.rs:11–20).
- **The player is credited with responsive mode off.** With responsive mode on, `respond` re-runs layout on the player's copy and the instances take the screen width (E/cmd/proto.rs:314). That would need the screen width as a player-only class. It is left uncredited.
- **The PNG codec.** The IHDR bit depth and colour type come from `craft_image_codecs` (craft-libs), which I did not read. They are inferred from `ChannelLayout::Rgba` and `to_rgba8` at R/lib.rs:647–651.
- **The kit hash.** The kit's 64-bit hash is not at the clean kit pin `7c9c70be34e1`. The probe uses SplitMix64.
- **My joins copy was taken at 19:15.** This proposal touches only figcraft.
