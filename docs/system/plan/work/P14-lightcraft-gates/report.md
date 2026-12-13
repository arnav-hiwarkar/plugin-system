# P14 · LightCraft LC082 · First round

**13 December 2026 UTC · Paper proposal.** Yes for the input-stage slice of [LC082](lightcraft.tsv#L83). The [proposed gate LG1/LC-R1](gates-lightcraft.tsv#L2) binds `e7a152ea069ef3cf`. RB50 and RB51 are pending. The Rust model admitted eight draws on nine grids and rejected 19 named faults. The real adapter, guest and writer still owe the proof.

**Deciding observation.** Two neighbouring full-resolution pixels can trade places without changing a single byte of either reduced input or any aligned 2 by 2 average. In the fixed draw their returned red values trade 0.653625 and 0.18675. A verifier watching only previews, dimensions, or a hash of a reduced plane could miss the whole edit. A second change rewrites just two film-border pixels outside the crop. It changes the positive inside the crop on all nine grids. The third change rewrites the body under identical settings, path, size and timestamp. These tests separate three ways a stale result can survive.

## Scope and trace

The [study](../../../needs/light.md#L99) and [checked workflow](../../../needs/checks/lightcraft-workflows.md#L152) describe sampling a film border, converting a negative and adjusting density. [LightCraft §§2,4,8,9](../../../apps/lightcraft.md#L508) puts that step at ordinary input. The row specifies an original, bounded arithmetic test for this workflow. It makes no claim about a vendor's inversion algorithm. No new web research.

* The user picks a film base and sees a positive. The proposal uses `raster.effect` and `interact@1` for the source point, then `plan`, `Raster::kernels`, `g.kernel`, `Reach::Whole` and `KernelMode::Frame` for one Wasm pass. See [UI handles](../../../ui.md#L389), [SDK kernel contract](../../../sdk.md#L952) and [compute](../../../compute.md#L865). One 3072 by 384 RGBA32F buffer is 18 MiB. The guest reads supplied pixels with **none**. The host edits its catalogue and writes the destination. The original `job`, `cx.pixels`, `library::develop_patch` and their `document.read`, `media.read`, `document.edit` scopes stay listed for broader analysis. H gives them no credit. In particular [evaluated item reads](../../../document-api.md#L2627) do not establish an uncropped linear input.
* The user can give a virtual copy a different pick without changing the master. B checks both identities even while the pictures agree, then edits only the copy, uses Undo and Redo and reopens the journal. H changes which item is requested. Native paired commits for the four synchronized settings keep the unselected recipe ready with its own pick. A device or backend label alone cannot prove delivery.
* The user reloads the shared original and exports a positive. H tests the first real view, grid read and file. A pass-through leaves the negative and the film-base colours intact. LC-R1 withholds scanner profiles, roll analysis, guest catalogue writes, offline sources, recipe XMP, general sharing between view sizes, GPU and speed. L4–L9 in the app chapter are design work. No release or implementation grade follows.

## Source audit

All app paths below start at `plugins-lightcraft@97d2fe48064c:crates/`. I read them with `git --no-lazy-fetch show`. E means `engine/src/`. These are seams in the pin. The new stage, traces and guards are proposals.

| Workflow | Pinned evidence and consequence |
|---|---|
| Develop, LC-06, LC-07, LC-25 | `develop/src/settings.rs:81–157,182–230,405–406,782–797` defines process, orientation, exposure and rendered defaults. `pipeline/src/lib.rs:1–23,366–375,810–876,895–912` has `StageCache`, `render_cached`, source sampling and later linear work. The input insertion is before `Frame::sample`. `pipeline/src/geometry.rs:66–100,214–248,323–355,403–411` turns first, then samples the crop. Smooth reduction uses Mitchell only above 1.25. See `raster/src/resample.rs:34–42,62–82,123–166` and `raster/src/lib.rs:257–275`. |
| Where signed values survive | `pipeline/src/lib.rs:739–746` calls `local::white_balance`. Even a neutral matrix floors each channel in `pipeline/src/local.rs:27–45`. Check signed R and sampled pixels **before** this floor. Apply it in the reference before `adjust_scene_pixel` multiplies exposure at `pipeline/src/finish.rs:827–829`. The later colour work and U8 dither are at 525–555, 631–675 and 705–788. Use an isolated CPU native control for that transfer. `E/media/render.rs:661–683` can choose GPU, so the runner has to observe the real branch. |
| Source levels, LC-23 | `E/media/source.rs:18–32,58–99,114–120,342–373` distinguishes 512 px Thumb, 2560 px Preview and Full. Requested edges through 520 px choose Thumb, then through 2560 px Preview. Crop affects the choice. H keeps the whole width. `E/media/cache.rs:201–227,345–369` permits a Thumb derived from an already decoded larger source. Use independent sessions and the test `FileLoader` to make the exact input known. This fixture measures adapter reuse and leaves production resampling untested. |
| Rendered caches, LC-08, LC-13 | `E/media/session.rs:13–26,47–118,350–396` supplies `thumb_job` and `loupe_job`. A loupe key omits size. `E/media/render.rs:308–375,539–550,582–596` can fit a larger cached view. `E/cmd/previews.rs:16–17,104–117,574–577,710–713` builds the largest grid bucket plus a standard or 1:1 view. The usual standard starts at 2048 px. It is configurable. These tests sample each source tier, the standard and 1:1 paths, and every grid bucket. |
| Memory versus disk | `preview/src/lib.rs:46–49,98–108,176–213` uses a generation and memory before disk. `preview/src/disk.rs:42,199–210,266–274,541–557,608` stores a quality-90 subsampled JPEG. H compares fresh and memory RGBA8 directly and disk delivery against the pinned JPEG round trip. It needs an observed disk write and real read. A memory hit from a previous decode cannot stand in for one. |
| Reload, LC-01, LC-02, LC-23 | `E/files/probe.rs:161–164,232–280` probes dimensions, metadata and content hash. `E/media/quick.rs:181–186` prefers that hash but can fall back to path and length. `E/cmd/convert.rs:486–499,602–660,785–791` updates content and copies. `E/cmd/reload.rs:89–108` forgets decoded sources for the changed IDs and commits a batch. `E/media/cache.rs:269–274` drops all three levels. A settings-only hit is a counterexample for a future adapter. The pin already includes content in its view and thumbnail keys. |
| Copies and history, LC-01–04 | `catalog/src/model.rs:337–372` stores independent settings, versions and history. `E/cmd/organize.rs:119–136,154–188` clones the record, allocates an ID, clears versions, starts copy history and stacks it. `E/lib.rs:847–885,1197–1213,1253,1559–1592` handles commits, Undo, Redo and `develop_op`. `catalog/src/lib.rs:865–896` allows partial failure. `catalog/src/journal.rs:459` writes the snapshot. The test requires a clean refusal and the subsequent edit to succeed. The proposed local placement remap follows [app §4](../../../apps/lightcraft.md#L357). |
| Export, LC-09, LC-10, LC-13 | `E/export/prepare.rs:21–29,175,214–224,306–320` computes cropped native dimensions and dispatches `export_job` before encoding. `E/media/session.rs:656–699,709–718` increases the requested source size and replaces a reduced source. `E/export/place.rs:5–18` distinguishes ordinary atomic replacement from the synced writer. The reimport fixture deliberately takes `write_file_durable`. A PNG warm hit is on the proposed entry, followed by a new file. |
| PNG and metadata, LC-09, LC-20 | `E/export/encoding.rs:132–155,189–200,327–380` makes opaque RGB, writes a profile and metadata, and bakes orientation. `catalog/src/keywords.rs:616–657` emits both flat and hierarchical paths for an exportable keyword. `codecs/src/encode.rs:147–159` passes DPI, ICC, XMP and EXIF to the shared writer and restores the EXIF packet. `meta/src/exif.rs:25–30` and `meta/src/xmp.rs:71–78` use shared metadata writers. |
| Reimport, LC-14, LC-15, LC-24 | `codecs/src/png_codec.rs:18–64` can prioritize HDR cICP over an ICC profile. `E/files/load.rs:292–297` converts pixels and turns them. `E/files/probe.rs:5–42,136–149,232–280` handles fields, capture time, rating and orientation. `E/import/job.rs:136,446–467,514–557` checks Add and merges embedded and external packets. `E/import/commit.rs:233–245` and `E/sidecar.rs:340–366` apply them. `E/cmd/library/import.rs:115` finishes the batch. `catalog/src/query.rs:21–26,242–254` supports the query checks. A conflicting sidecar can change the result, so the destination must contain only the PNG. |

**Resolution distinction.** The app lock at lines 1925–1927 pins `craft-image-codecs` at `b2d2a1e948c4`. I matched tree entries in `plugins-craft-libs` to blobs in the local Cargo Git database. At that pin `crates/image-codecs/src/codecs/png.rs:733–756,1360–1404` reads density and writes rounded pixels per metre. 254 ppi is 10,000 px/m. `crates/metadata/src/edit/resolution.rs:489–503,766–772` need not add missing XMP density. `crates/metadata/src/exif.rs:966–994` and `xmp.rs:1208–1226` bind orientation, rating and time. The catalogue stores pixel dimensions. I found no catalogue DPI index. Check density and ICC on disk, plus oriented dimensions, indexed metadata and converted pixels on Add. The whole frozen file comparison binds even fields omitted from the explicit parser list.

## Feasibility witness

**Measured in scratch.** The dependency-free Rust probe is `~/.cache/p14-1213/src/main.rs`, SHA-256 `2dadac07a6ecdfcc5bd2d75fdf5112feb252b924c69b09c4e53981e51a351ac3`. I built it there with `cargo build --release -j 3 --offline`. Run `target/release/lc082` with `reference`, `fixture`, `orders`, `matrix` or a fault name below. Files there include `run.log`, `orders.log`, `negatives.log`, `matrix.log` and `witness.sha256`. Replay from the values and H's formulas. The seeds explain how I generated them.

The generator adds hexadecimal `9e3779b97f4a7c15` modulo 2^64 before H's mix, draws the two salts, then uses remainders modulo 7 and 2 for each strength numerator, modulo 6 for d in ascending order, and Fisher–Yates from index 5 down to 1. The exact numerators recover each i,j by division and remainder of the excess over 732, 812, 902 by five. Digits 0 through 5 mean S,E,F,Y,O,V. The last permutation of each sequence is the admitted one. Earlier ones put a class without an eligible third value last. No numerical redraw was needed.

| Seed | F0 salt | F1 salt | S numerators | d in output px | Permutations in order |
|---|---:|---:|---|---:|---|
| 1401 | 6939333445358923724 | 5019493146557763238 | 747,843,917 | +1 | 401532 132045 354201 |
| 1402 | 15354478257809698431 | 18078777441012823496 | 732,822,907 | +3 | 134025 410523 421503 214035 214503 153420 |
| 1403 | 18257199826964549687 | 17947108123999954884 | 762,832,908 | +3 | 104523 351402 315420 |
| 1404 | 5278023633043237679 | 10752182371173229080 | 757,842,932 | −2 | 052431 |
| 1405 | 7494783966242916355 | 3556703801485843619 | 747,838,908 | −3 | 350124 251304 431025 305124 531402 053421 |
| 1406 | 3450299016914965066 | 15971721114686781581 | 743,842,903 | +3 | 210345 104532 034512 135042 103425 124503 501423 054213 312540 |
| 1407 | 15163747823131125780 | 17218733215495592270 | 732,837,908 | +3 | 451230 |
| 1408 | 2058927459792275528 | 13328903194287076158 | 762,812,912 | −2 | 520134 305214 120435 031524 031245 514203 245301 |

### Draw 1401 in full

H fixes all remaining values, including the TIFF directory, plate addressing, viewpoints, date, geometry, packet fields and histories. For this draw Z is exactly (0.780853271484375, 0.7689361572265625, 0.751190185546875). The master pick maps to original (768,6) for Full and Preview and (771,9) for Thumb. The copy adds 1536 to x. The main walk moves down one output pixel, switches to the copy, turns 180 degrees, rewrites F0 to F1, sets strength 0.843, then sets −1 EV. Undo returns to 0 EV. Fork at +1 EV. Restore E, S, F, O, V and Y in that order. The unused strength fork 0.917 is admitted too. All files below were written in scratch and hashed with SHA-256.

| Input or plane | Digest |
|---|---|
| F0, 14,155,946 bytes | `deaf00cfb53dd7ae476a74c12cff2bdc597b93a36724e1bb372bbc7a6d899bc3` |
| F1, same length | `278765bc13b0a383d38b5a839178d7fd68b81e91e185419810265371667f2870` |
| F0 with the fine pair exchanged | `8e0ea68426ff259895953827839afccbaeb1ba1952120509aa63f279d8596ced` |
| F0 with left pick changed | `4b8312b0b396b612dc612de669f6644920f3f10a1db9755cd786da4329155084` |
| F0 with right pick changed | `77b50bf50d18acb8c4ebe60d9940999afe153e8b6d92ef61e71f6e5749892043` |
| Full P0, little-endian RGBA32F | `ced8726c58ee2a29e37885b4277b4615e3e87ce9a3ec4e9d951e1814a1625f59` |
| Full R0, master at 0.747 | `22e8e37129ffbb5d8b92cb164b5eff658fb5596904c9c968ac07b703293dfc6d` |

A separate byte comparison found only the two listed RGB samples changed in each of the three F0 variants. The probe checked the generated F0 and F1 strip samples against all three P grids. Full P0(0,0) is approximately (0.3358963, 0.20026106, 0.4441136) and R0 approximately (0.49608544, 0.5507175, 0.32187212), both opaque. The two grey endpoints give stored RGB (1.30725, 1.2605624, 1.2138749) and (−0.56025, −0.60693747, −0.653625). The first near-zero block returns about 0.000011398315 per channel. Those printed values are illustrations. The integer recipes and byte hashes fix the replay.

| Sink | Source dimensions in px | Delivery in px | Draw 1401 minimum witnessed C separation, rounded down |
|---|---|---|---:|
| G128 | 512 × 64 | 128 × 8 | 0.00135594 |
| G256 | 512 × 64 | 256 × 16 | 0.00521846 |
| G384 | 512 × 64 | 384 × 24 | 0.01144622 |
| G512 | 512 × 64 | 512 × 32 | 0.01533943 |
| L512 | 512 × 64 | 512 × 32 | 0.01533943 |
| L2048 | 2560 × 320 | 2048 × 128 | 0.01502361 |
| L2560 | 2560 × 320 | 2560 × 160 | 0.01508657 |
| L3072 | 3072 × 384 | 3072 × 192 | 0.01506173 |
| PNG | 3072 × 384 | 3072 × 192 | 0.01506173 |

**Admission counts.** The probe builds full P and R, and samples independent C at both ends of every comparison. It also renders complete baseline and all-edited C planes. A search can stop once it finds a difference above 0.015. Otherwise it searches the whole required region. Admission uses the unrounded f32 maximum found and requires more than 0.00002. Thus the numbers bound the change from below. Each Y comparison checks every output row, and O checks every row and column. The smallest witnessed change across all eight draws was over **0.00114554**. A whole-frame equality check on real deliveries remains mandatory.

* For each of 72 draw and grid combinations, 6 × 32 binary edges plus 2 × 32 × 2 third-value contrasts give 320, or **23,040** total. This includes both possible last classes at every binary setting of the others.
* Isolated tests give 6 starts × 3 coordinate systems × 6 moves × 2 directions of traversal, plus 12 orientation and 8 ordinary out-and-back checks, or 236 per combination and **16,992** total. Duplicate physical moves at equal scales count as repeated tests. The six starts cover all four value pairs in each of ten column pairs.
* Six kept edits, Undo, two comparisons for the fork, and six reverse changes give 15 comparisons each, **1,080** total. Setup and companion F transitions are already in the binary set. This counts numerical checks, not application deliveries.
* There are also 144 active pick-only comparisons on C and 32 fine-pair checks on the full return, two records per applicable grid and draw. The opposite traversal has the same absolute difference. The inactive pick edit is outside the crop and its filter support. At full size the fine pair lands at (1536,98) and (1537,98), well above the white-balance floor. Reduced levels omit row 194 and the pair occupies a single aligned box. These invariants explain why the additional controls work.
* Each G and L has two delivery paths. PNG adds one, so H asks for **17 separate walks per draw**, plus the two preview-to-export promotions. The Rust model shares pre-encoding admission across memory and disk. It never counts a disk read as measured.

## Falsification

`reference`, `positive`, `good-file` and `matrix` exited 0. Each named fault below exited 1 on draw 1401. The first 17 also failed all eight draws in `matrix` (136 of 136 comparisons). These are controlled wrong implementations in scratch. They are not reported LightCraft bugs.

| Wrong model | What failed on 1401 |
|---|---|
| `stale-source` | Omit F from a warm L2048 key. The first red at (0,0) stays 0.53061783 instead of 0.35744584. |
| `grid-copy` | Omit V on G128. Red stays 0.51415634 instead of 0.37409383. |
| `stale-edge` | Keep the second output row on a −2 px G256 move. Pixel 256 fails. This is the missed-band fault from P04 and P06. |
| `undo` | Return the abandoned last result at the fork. Red 0.2590436 differs from 1.0361744. |
| `ev`, `orientation` | Drop the native setting or turn from the key. Red 0.5231422 survives where 0.2615711 or 0.53938365 is required. |
| `upscale` | Enlarge L2048 to the export grid by nearest neighbour. The first red is 0.53061783 instead of 0.5231422. The full P and dispatch checks also reject a different resizer hidden by matching dimensions. |
| `reduced-key` | Reuse the old full result after the two-pixel swap. Full entry pixel 597504 fails. |
| `clamp-input`, `floor`, `ceiling` | Clip P or one side of R. The top-border sample at index 1525 exposes all three. |
| `flush` | Clear magnitudes below 0.00002. The 0.000011398315 witness at index 553248 exceeds the tolerance. |
| `half`, `round5`, `round10` | Reduce P to binary16 or round strength to 0.005 or 0.01. Each fails at the first return pixel. |
| `bypass`, `fixed-pick` | Return the negative or use constant A after the border-only rewrite. The latter keeps red 0.49608544 instead of 0.33238283. |
| `ppi`, `rotate` | Write X density 9,999 px/m or EXIF orientation 6 under a valid chunk CRC. Reopening the file fails the density or orientation check. |

`good-file.png`, `ppi.png` and `rotate.png` are real minimal RGB8 PNGs with the same IDAT data. I independently checked chunk CRCs, decompressed all three data streams to 1,769,664 bytes each and verified the IDAT SHA-256 `53ddba4f336d519ce51f68cdbd8b24dc0927e05ab884439bf7c8e117cf98d991` on all three. Their source is quantized C for a field-isolation test. This probe implements stored DEFLATE, CRC and the two field checks. The gate's full ICC, EXIF, XMP, native sRGB conversion, JPEG, actual writer read, Add and query proofs remain unrun.

## MX1 · All 19 classes

Numbers follow the [finding table](../MX1-finding-classes.md#findings-by-class). Clause names refer to the reviewed line.

| # | Risk | Closure or limit |
|---|---|---|
| 1 | Known answers | H Plate draws two dense fields after freeze. The pick-only change replaces even the two known bases. Finite support remains. |
| 2 | Omitted key | Walk covers S,E,F,Y,O,V. Capture binds full bytes and F, including the fine swap. |
| 3 | Partial damage | Driver checks both signs in three units from six starts. Admission tests every row for Y, and both axes for O. |
| 4 | Undo collision | Walk ends only in S or E. Third value must differ from the predecessor and abandoned result. |
| 5 | Collapsed history or poisoned retry | B checks independent history, Undo, Redo, compaction and reopen. Guards checks clean retry. General failed draft recovery is outside the slice. |
| 6 | Hit damage hidden downstream | Oracle and Capture check complete R before crop and white balance, plus sealed origin on reuse. |
| 7 | Blind move | Admission excludes any missed C margin, including isolated controls and returns. Equal initial copies have a separate binding check. |
| 8 | Quantizer grid | Plate and Oracle force distinguishable half rounding of input, difference and result. Every S is off both decimal grids. |
| 9 | Arithmetic under tolerance | Oracle specifies f32 ordering and a signed flush pair. Sign of zero and sub-tolerance errors alone receive no credit. |
| 10 | Missing boundary | Four edge marks, fixed per-channel endpoints, each bucket and all small crop steps. The frame kernel never reads outside P. There is no guest padding choice or interior tile seam. H requires observation of this shape. Native resampling follows its own truncation rule. |
| 11 | Self-attested consumption | Capture observes executing branches and actual buffers through presentation or placement, including U8 storage and JPEG decode. |
| 12 | Ignored guard field | Guards changes one binding or actual payload at a time, including a wrong identity over equal pixels. |
| 13 | Wrong sink or reopen | Routes requires separate hits and first deliveries. B reopens the journal. File imports the placed PNG. |
| 14 | Payload-only success | File binds complete bytes, packets, orientation, colour, density, dimensions, time, catalogue fields, no sidecar, and positive and negative searches. |
| 15 | Undeclared operation | The credited supplied-input Wasm kernel uses declared operations. Only the host performs the edit, Reload, export and Add. |
| 16 | Rules outside the hash | The three cases, H, oracle, controls, file rules, capture and null are inline. The report supplies evidence. |
| 17 | Unreplayable witness | Exact salts, choices, permutation attempts, formula and hashes above. The runner must keep the actual frozen input stream. |
| 18 | Ambiguous units or domain | Routes, Oracle and Native transfer separate n, w, the original grid, signed R, floor, gain, U8 and JPEG. |
| 19 | Indistinguishable algorithms | Border-only and fine-pair edits distinguish constant picks and reduced identities. Probe faults above test additional alternatives. |

## Validation and limits

At 19:16:59 UTC the installed `tools/xtask/target/debug/xtask` ran from plugins-home on copied joins and gates in `~/.cache/p14-1213/`. Only line 83 of 101 in the study changed. It retains all ten prior seams. The six additional existing seams cover file placement, catalogue query and import, keyword export, source cache and Add revalidation.

* `joins docs <copy-of-joins>` exited 0. Only counts for LC-10, LC-14, LC-15, LC-20, LC-23 and LC-24 changed, each by one. LightCraft still has 100 rows, 55 paper, 38 partial, 3 blocked, 4 host-only and zero verified.
* `joins docs --hash lightcraft LC082 <copy-of-joins>` printed `e7a152ea069ef3cf`. With this manifest `joins docs --gates lightcraft <copy-of-joins>` exited 1 naming both missing reviews. Two temporary accepting files made it exit 0 with one LG1/LC-R1 row. I deleted both immediately.
* `seams <copy-of-joins> ..` exited 0 with **780 verified**. No seam definition, installed join, project note or application changed.

**Proof owed.** This establishes a feasible linear witness and a reviewable contract under X66 and X67 (1)–(14). The runner must still observe real app and kit execution, cache provenance, all first deliveries, native transfer and file comparisons, refusal, permissions, persistence and history. For 180 degrees the probe reverses a symmetrically filtered plane. The native path turns before filtering. Summation order can differ. Both use the stated absolute tolerance for that plane. No native bit-parity or performance result is claimed. Reviewers should check actual capture access and deterministic metadata serialization before considering delivery.
