# RB56 · VectorCraft VC010 round 4

**Reject VG3/VC-R1.** A guest with faulty interpolation between 8 and 9 pt is indistinguishable from a correct guest at every scheduled offset. It passes with probability 1 over the eight admitted draws. At the legal input 8.5 pt, it returns a radius of 8.25 pt at S3. The old failures from RB19, RB20, RB23, RB24, RB35 and RB36 are covered by the round-4 row.

**Measured, 13 December 2026 UTC.** From plugins-home, `tools/xtask/target/debug/xtask joins docs --hash vectorcraft VC010 docs/system/plan/work/P10-vectorcraft-gates` printed `ed1acafae080f10d`, matching the manifest. [VC010](P10-vectorcraft-gates/vectorcraft.tsv#L11) · [Manifest](P10-vectorcraft-gates/gates-vectorcraft.tsv#L2)

## A guest that passes

**Paper.** Take any passing guest. Read and retain the actual f64 input distance `d` and compute the same geometric offset with the following effective distance. For `8 < d < 9` pt, subtract `0.5 × min(d − 8, 9 − d)` pt. Use `d` unchanged everywhere else. This is continuous and monotone. It gives the guest a wrong slope across two interpolation segments. It depends on one input field, independent of geometry, edit order, sink, history or seed. The host, validator, digests, save and writer can all be correct.

| Observation | Deciding clause |
|---|---|
| Cases 1–5 | The legitimate offset is 3.7 pt. The malformed-return guests in case 5 and the absent-package path in case 4 behave as specified. |
| Case 6 | Even if run, the uncredited scale-on result uses 7.4 pt. The interpolation leaves it unchanged. |
| Cases 7–8 | The three offset plates use 3, 6 and 9 pt. Coordinate plates use 3.7 pt. The precision input is 4.8177 pt. Both supplied calibration paths behave as specified. |
| Fixed prestates and the history fork | The fixed distances are 3.7023, 4.8177 and 4.0471 pt. Scale Strokes & Effects is off in the scaled controls. |
| Held draws, Undo, third value and fresh returns | All four drawn distances lie in [3,6] pt and Scale Strokes & Effects is off. Undo, restore and return reuse those distances. The reflected and copied inputs introduce no new distance. Filtering or redrawing cannot increase this support. |
| Oracle, artefacts and nulls | With identical geometry and input bytes in every tested state, the reference witnesses, native and SVG round trips, and truthful receipts give the same results as for the passing guest. The two explicit clamp nulls target different functions which change a sampled endpoint. |

**Measured.** Four dependency-free Rust tests checked all 30,001 possible held ticks before filtering, eight distinct fixed inputs including the optional 7.4 pt value, all seven plates' analytic S3 intervals and two witnesses before and after modeled SVG storage, and one distinguishing interior plate. At d = 8.5 pt, F0's S3 at (40,150) pt has the east boundary at x = 48.5 pt. The guest has it at x = 48.25 pt. The reference fills (48.4,150) pt and the guest leaves it empty. The 0.25 pt boundary error exceeds the 0.001 pt canvas and native eps and the 0.001751 pt SVG allowance. The closed SVG east values are 112.500 and 112.250 user units. Neither rounding to f32 nor the inverse translation makes them agree. Hence the probability of passing all eight scheduled draws is exactly 1, conditional on the base guest passing. The identity at scheduled inputs proves the result for every seed. [Probe](/home/ash/.cache/rb56-1213/src/lib.rs) · [Test output](/home/ash/.cache/rb56-1213/probe.log)

**Minimal discriminator.** Add a case 7 plate at d = 8.5 pt with the (48.4,150) pt filled witness and the usual outside witness and S3 interval checks on all sinks and reopens. Keep the 9 pt plate for RB35's hard clamp. For sampled coverage over the full credited interval, also draw a separate upper-interval F0 plate after freeze. Its witness must be admitted against the storage allowance. That can leave the four walk offsets and their existing admissibility constraints alone.

## The other requested counterexamples

| Candidate | Pass or fail and deciding clause |
|---|---|
| SVG writer uses a group transform instead of baked coordinates | **Fails case 8.** Raw coordinates must equal the independently rounded T(x,y) = (x+64,y+64) path, and the frozen XML excludes transform attributes on the art. Compensating the path by −64 before writing a group translation can preserve some visual positions, but still fails raw comparison. The importer actually accumulates group matrices, then widens its f32 operands and maps them through that affine, so move-then-round and round-then-move also need not agree. |
| Changed root `preserveAspectRatio` | **Fails case 8.** The XML profile requires the default `xMidYMid meet` even when the viewport and viewBox dimensions match and the alternate produces the same transform. The runner checks alignment on the raw XML. |
| SVG stroke defaults and `xml:space` | **Pass if inert, fail if the fixture's imported appearance or extras change.** With no effective stroke the importer constructs no stroke width, cap, join, miter or dash settings. The fixture has no text object. The root title's own importer collapses whitespace without consulting `xml:space`. Both inert attributes leave the path and imported title equivalent in this fixture. Inherited stroke paint that makes a stroke present fails the effective no-stroke requirement. |
| Warm cache keeps the pre-edit result after a sub-0.25 pt anchor move in scaled geometry | **Fails the first held fixed-control delivery.** States `1111`, `0011` and `0101` are scaled by 1.10. Each first post-edit delivery follows a proven same-sink hit of the exact prestate and must match both incident dense rows and the full current-input hash. Reusing the pre-edit answer fails even with a rewritten receipt. The held random move vectors have lengths 0.5–2 pt. The scaled controls establish this result at their scheduled 1.10 scale and signed move magnitudes. |
| Correct host saves dates and derives a title from a file stem | **Passes case 3's date/title comparisons.** For explicit top-level `modified=1800000000`, the command date parser supplies that value to both save snapshots. Created is already 1800000000 and stamping preserves it. The native format keeps its stored title, and every save-as path and the initial fixture share stem/title VC010. SVG's title comes from the fixture. Thus clock time and directories do not force V0/V2, V1/V3/V4 or X1/X2 to differ. Hold view, open layer rows and transparency grid at the fixture settings too, since those are written by native save and restored on open. Full file-byte equality remains an app-level check. |

**Source.** At VectorCraft `98524ed58d7e`, the SVG writer sets the artboard offset in `crates/svg/src/export.rs:105–117`, emits the root and title at `:199–256` and writes transformed path operands in `crates/svg/src/export/output.rs:406–445`. The reader composes the root and layer transforms in `crates/svg/src/import.rs:246–295`, maps the f32 path in `crates/svg/src/import/convert.rs:130–143` and resolves appearance in `crates/svg/src/import/importer.rs:698–766`. Bare positive dimensions yield pixels and one user unit per point at `crates/svg/src/import/layers.rs:78–120`. The title reader is at `:20–27`. The same importer retains data attributes, classes, event attributes and foreign attributes on nodes in `crates/svg/src/import/importer.rs:72–117`, and excludes the XML namespace from foreign attributes in `crates/svg/src/import/prepass.rs:384–405`. It can replace artboards from page metadata at `crates/svg/src/import.rs:253–255`. Case 8's all-consumed-fields check and empty SVG extras must inspect what is retained as well as the raw XML. Read public excerpts of SVG 2 painting §§13.4.1, 13.4.2 and 13.5.4 and coordinate systems §§8.2, 8.7 on 13 December 2026 UTC. The open-fill closing edge and the default viewport alignment agree with the row. The zero-length point belongs to the row's own dilation model. [W3C painting](https://www.w3.org/TR/SVG2/painting.html) · [W3C coordinate systems](https://www.w3.org/TR/SVG2/coords.html)

**Source.** The native check follows VectorCraft `98524ed58d7e:crates/engine/src/cmd.rs:914–931`, `crates/engine/src/cmd/fileio/save.rs:124–133,328,581–597,929–968,1238–1268`, `crates/engine/src/cmd/fileio/formats.rs:1190–1209`, and `crates/engine/src/doc_state.rs:427–439,559–565,812–826`. `crates/format/src/lib.rs:397–442` writes the versioned envelope directly around the saved document. The format version is 5 at `craft-libs@6eb5aad6c738:crates/vectorcraft-format/src/lib.rs:51–73`.

## Earlier findings

| Review | Closure in the hashed row |
|---|---|
| RB19 | Cases 1–2 and held S4 centre reject per-subpath union and losing a ring contour. Oracle (1) rejects the needle and mitres through the subdivided control polygons. Current-input SHA-256 and first changed deliveries reject a settings-only cache. Case 4 rejects stale file rendition and the A/A2 walk rejects mutable copy aliasing. Initial admission includes all four offsets. The credited scale edit keeps d fixed. |
| RB20 | The held oracle fixes the (0,0) grid origin, the 0.25 pt spacing, and 1e−6 pt input flattening. It replays exact recorded values and input hashes and defines F∪G and S3's zero-length point. The report's corrected minimum margin at S4 is min(10.5400 − 4.8177, 4.8177) = 4.817700 pt. |
| RB21–RB22 | These reviewed SoundCraft SC038. They carry no VC010 findings. |
| RB23 | Six signed short moves check both incident bands and the actual first result. Every explicit and inferred closure is checked on all sinks. The slit chord's midpoint has a 3.62 pt residual. The two even-odd branch results differ at (44.50,150) pt after Undo. Current-state witnesses follow scale, reflection and deletion, and S4's centre fills after S5 deletion. |
| RB24 | Fixed signed moves, the binary16 precision positive and a full fresh reverse return are explicit. The row specifies replay values, windows, thresholds and per-part admission. The 4.817700 pt margin agrees with its definition. |
| RB35 | State `1000` rejects the warm even-odd short skip. Every state requires both bands for every sign and magnitude. Case 7 rejects the narrow clamp at 3 and 6 pt, the 8 pt hard clamp at 9 pt and the x clamp with its signed excursions. Case 8 rejects two-decimal output through the exact 108.818 expected coordinate. |
| RB36 | Four bits stand for the four other classes. All six pairs take all four pair values in the six named states, with anchor movement as the varied edge. Case 7 adds the four signed endpoint plates and case 8 binds the affine, decimal serialization and import transform in the row. The new interior-offset escape survives these endpoint tests. |

[X66 and X67 status rule](../joins/README.md#L41) · [X67 amendments](../LEDGER.md#L479) · [Inherited round-4 report](P10-vectorcraft-gates/report.md#L1)

## X67 and runner obligations

- **(10)** Pairwise prestate coverage applies to the four dependencies of the anchor step. Both signs and all three magnitudes are scheduled in each row. Three-class and edit-adjacency bugs are uncredited.
- **(11)** Finite positive offsets and signed coordinates travel through actual vector geometry. Fixed plates extend past the ordinary random support at 9 pt and at the four coordinate extrema. The claimed [3,9] pt interval still contains the passing interpolation fault.
- **(12)** A binary fill rule cannot supply a third value. The sampled walk excludes it as the last class. Reverse-order restoration skips only a class already at baseline and admits every executed return with a changed output.
- **(13)** Positive output excursions stay measurable after native reopen and SVG reimport. The independent projection includes affine translation, decimal formatting and the actual reader's f32 conversion. The outer and inner points at the range endpoints survive that projection. This requirement closes the old clamp examples.
- **(14)–(17)** Vector field cases fix the endpoint and near-tolerance witnesses, and name the actual canvas path sink. The pixel-specific border, padding, tile and compositor variants have no route here. The pre-conversion and delivered comparisons apply in vector form through validated baked geometry, exact XML writer coordinates and the actual reader's converted coordinates. The native and SVG reader fields are bound by (16).
- **Runner.** Use `obs.first_delivery@1`, `obs.handoff@1`, `obs.route_trace@1` and `obs.native_state@1` at the actual draw, input and return operands, write and reopen. Use `obs.file_fields@1` on the closed native and SVG artefacts. Bind the frozen capture seams and the actual reimported state as in RN1r. These observations establish custody of an exercised input. The missing upper-interval observation is an input-selection problem. [RN1](RN1-runner-observables.md#L106) · [RN1r](RN1r-review.md#L112)

## MX1 cross-check

| Class | Round-4 discriminator or limit |
|---|---|
| Known fixture lookup | Eight post-freeze geometries and walks, exact returns and grid/boundary checks. The upper interval stays outside the held offsets. |
| Omitted dependency or weak identity | Five kept classes, pairwise warm prestates and full-input SHA-256, case 4's stale save check, and A2's own receipts. |
| Partial refresh or skipped direction | Both fixed signs and bands in each warm prestate and dense rows in each crossed part of held geometry. |
| Undo counter collision or missing alternate | The distinct third value, both admitted edges, the first Undo delivery and the equal-depth fill-toggle fork. |
| Collapsed history or poisoned failed draft | Case 3 Undo/Redo and the held Undo/fork/return histories. Draft approval has no route in VC-R1. |
| Damaged hit masked by final mix | Complete return captured before clipping or occlusion, then canvas, file and reimport observations. |
| Invisible legal edit or clock | Admission forces flips at every required transition and part. Save time is an explicit fixture value. |
| Quantizer-grid coincidence | Off-grid drawn distances, case 8's half-precision discriminator and exact three-decimal projection. |
| Arithmetic tolerated, including signed zero | Near-boundary witnesses discriminate the stated flush and rounding examples. Geometry inside the stated comparator and no signed-zero requirement carry no extra credit. |
| Missing side, seam, endpoint or limit | Case 7 includes four signed coordinate endpoints and d = 3 and 9 pt. Case 5 tests NaN and segment overflow. The endpoints leave the interior-offset fault open. |
| Declaration stands in for actual consumption | Independent observed input/return captures and test guest priming readback. Closed-file parser and actual reimport check custody. |
| Guard omits identity or stage | Full envelope checks for package, entry, occurrence, object, sink and attempt. Current input and immutable return are checked separately. |
| Wrong sink, route or reopen source | First delivery per sink, no borrowed cross-sink hit, and actual saved artifacts reopened independently. |
| Unchecked file fields | Fixed native envelope plus decoded document, and XML profile plus effective appearance and imported state. Include retained SVG extras in `obs.file_fields`. |
| Route absent from declared surface | Native commands establish the fixture and edits. `vector.effect@1` has permission none. UI interaction and Bake remain uncredited. |
| Normative details outside the row | The hash binds the profile, tolerances, witnesses, admission and receipts. Logs are evidence. |
| No replayable witness | Exact recorded integer ticks and full replay of the reference model. App input digests remain live proof owed. |
| Ambiguous behavior, domain or units | Document points for R, separately named SVG user units and reader conversion. The declared range is clear and wider than the offset schedule. |
| Sampling cannot distinguish algorithms | Round 4 distinguishes clamps, rounding, wrong fill, missing cusp caps and hidden chords. The interior interpolation remains observationally equivalent at every scheduled input. |

**Capability trace.** Applying a live offset and following it through canvas, native save and SVG uses `vector.effect@1`, permission none. At VectorCraft `98524ed58d7e:crates/effects/src/geometry.rs:543–576`, the geometry route hands the path to the guest and falls back to the old input on failure today. The cache key is at `crates/plugins/src/effect.rs:126–163` and the bake call is at `crates/svg/src/export.rs:42–46`. The saved rendition is the proposed V15 adapter path. Host anchor edits use `addon.pathtools.setAnchor` at `crates/engine/src/cmd/addons/pathtools.rs:558–586`. The unchanged-input null leaves the S3 inner witness empty and its old boundary at D = 0. Built-in Offset Path is a comparison only. The native algorithm uses nonzero closed fill and butt-capped open strokes at `craft-libs@6eb5aad6c738:crates/pathops/src/offset.rs:213–226`. [SDK](../../kinds.md#L517) · [VectorCraft rendition plan](../../apps/vectorcraft.md#L343)

## Reproduction and evidence limits

**Measured reference replay.** Ran a scratch copy of the inherited round-4 driver with `replay inherited-admission-trace.tsv recorded-values.tsv`. It exited 0, admitted all eight recorded attempts (2–9), and reproduced the author's trace byte for byte. There are 1,296 comparison records. The weakest strongest grid flip is 0.040309 pt and the weakest dense-band centre margin is 0.022792 pt. This checks seed feasibility in the existing reference implementation. A separate enumeration of the six four-bit prestates confirmed all four values in each of the six column pairs. [Recorded values](/home/ash/.cache/rb56-1213/recorded-values.tsv) · [Replay log](/home/ash/.cache/rb56-1213/inherited-replay.log) · [Trace](/home/ash/.cache/rb56-1213/inherited-admission-trace.tsv)

**Measured independent probe.** From `~/.cache/rb56-1213`, ran `TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo test -j 3 --offline -- --nocapture`. All four tests passed. The S3 model covers analytic interval endpoints and the declared decimal and f32 conversions. The argument that the guest passes the rest of the gate follows from identical inputs to the underlying offset routine at every scheduled request.

**Summary.** One passing wrong guest, four independent probe tests, eight admitted reference draws replayed and 19 MX1 classes checked. Live VectorCraft, Wasm dispatch, actual warm hits, closed native and SVG artefacts, and runtime receipt verification remain unverified.

Verdict VC010: reject ed1acafae080f10d
