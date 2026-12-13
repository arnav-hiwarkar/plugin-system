# RB39 · PhotoCraft PC035 round 2

**13 December 2026 UTC · P5/PC-R1 · Independent paper review and scratch measurements.** Two wrong implementations pass with probability 1 over eight admitted draws. A guest can cap its computed straight RGB inside the credited endpoints. A TIFF writer can give the correct pixels the wrong physical resolution. The original RB29 faults are distinguishable on the revised fixtures, and RB30's numerical replay is reproducible. [Candidate row](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P11-photocraft-gates/photocraft.tsv:34) · [Manifest](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P11-photocraft-gates/gates-photocraft.tsv:2)

**Source.** The specified `xtask joins docs --hash photocraft PC035 docs/system/plan/work/P11-photocraft-gates` command printed `def0deee96229f14`. I recorded the findings from the candidate before opening the writer's report. I applied the status rule and X67 through item (13). [Initial findings](/home/ash/.cache/rb39-1213/initial-findings.md) · [Status rule](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/joins/README.md:41) · [X67](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/LEDGER.md)

## Requested falsifiers

| Wrong implementation | Result and deciding clause |
|---|---|
| TIFF writer floors negatives, caps at white, or writes an integer TIFF | **Fails on every admitted draw.** H compares the writer input and independently decoded straight RGB at positive alpha and associated C without flooring or clamping. It requires F32 and ExtraSamples=2. Re-expanding clamped U16 samples into float32 still fails the pixel comparison. |
| TIFF writer stamps 1 px/in on both axes | **Passes on every admitted draw.** H checks one image, pixel grid, orientation, linear ICC, float32 RGB, ExtraSamples=2 and decoded pixels. It leaves physical resolution unchecked. Equal X and Y resolution preserves the specified square pixels. |
| Guest caps its computed straight return to `[−0.24,1.24]` | **Passes on every admitted draw.** H fixes the source endpoints and checks the return, but repair pulls both endpoint samples inside the cap on every dispatch. Applying the same cap to the input before repair **fails** the guest-return comparison. |
| A warm host misplaces the S dirty strip when S moves in the same direction as a translated layer | **Fails on every admitted draw for the credited +1 px case.** H explicitly warms the layer at +1 px, then moves S from 256 to 257 px. Canvas column 256 corresponds to layer column 255. Repainting local column 256 leaves canvas column 256 stale, which H requires to change at rows 3 and 259 before comparing the first delivery. The transpose exchanges axes. Placement is absent from the covering array. This particular pair is exercised by the separate warm control. |

## TIFF delivery and resolution

**Source.** The CPU `file.saveACopy` route calls `save_doc`, which encodes and then writes bytes. With flat F32 RGB and transparency, the pinned TIFF codec writes RGBA32Float and unassociated alpha, embeds the document ICC when selected and leaves finite signed and above-white samples intact. The mandated decoded comparison is the identity on straight RGB, followed by alpha association for C. CV13's EffectCraft EXR floor does not carry over to this TIFF. The reference and actual sink agree on the numeric domain. **Measured** on the seed 1213 TIFF fixture, the maximum associated error was 0.197308412 for flooring at zero and 0.197308439 for capping at one or round-tripping through clamped U16. The threshold is 0.00001 per channel. [PhotoCraft 6f2c920b2f23, save.rs](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:265) · [Pinned TIFF trace, craft-libs fe49a1892664](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P11-photocraft-gates/report.md:48) · [CV13](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/CV13-gates-confirm.md:7)

**Passing writer.** In `TagSet` construction, override `dpi` to `Some((1.0, 1.0))` while leaving every pixel and other tag correct. At PhotoCraft `6f2c920b2f23`, a fresh document starts at 72 px/in in `crates/doc/src/lib.rs:1152`. The flat source puts the document's resolution on both axes in `crates/io/src/flat.rs:1728–1735`. At craft-libs `fe49a1892664`, `crates/image-codecs/src/options.rs:340` enables metadata by default. `crates/image-codecs/src/codecs/tiff/encode.rs:310–315,637–641` writes inch units and the X/Y rationals. Its paired `decode.rs:291–310` reads ICC and converts the two resolutions using that unit. PhotoCraft installs the horizontal result as `Document.resolution_dpi` in `flat.rs:1132–1134,1346–1348`. A re-opened 264 px-wide TIFF from the wrong writer is 264 in wide at its stored resolution. At 72 px/in it is 3⅔ in wide. ICC and orientation already have explicit H checks. [PhotoCraft import metadata](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/io/src/flat.rs:1128) · [PhotoCraft export metadata](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/io/src/flat.rs:1728)

**Why it passes.** The wrong tag values are present before the accepted encoder bytes receive their hash. Drain and publication preserve those bytes and their hash. No case changes document resolution or reads it back from the TIFF. G can still refuse every injected fault and preserve its prior destination. Every original pixel, stage capture, receipt binding and null stays valid. This has probability 1 across eight admitted draws. **Measured** in the scratch 264 × 264 TIFF, changing both resolution numerators from 72,000 to 1,000 with denominator 1,000 changed six bytes. All 69,696 independently read RGBA tuples and the checked tags agree. The digest changes and the parsed resolutions are 72 and 1 px/in. This is the unchecked metadata class in RB44. [TIFF probe](/home/ash/.cache/rb39-1213/src/tiff.rs:228) · [Fixture hashes](/home/ash/.cache/rb39-1213/SHA256SUMS) · [RB44](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/RB44-sc-review.md:22)

**Minimal fix.** Set the fixture document resolution to 72 px/in explicitly. Require the independent TIFF decoder to find both resolution rationals equal to 72 px/in and `ResolutionUnit=2` (inch) on every accepted file. Mutate only those numerators as a rejection control. The mutation remains a square-pixel image with an identical sample payload.

## The guest's return never reaches the credited endpoints

**Passing guest.** Compute the specified four-neighbour repair with exact supplied reads. After computing each finite straight channel, apply `clamp(−0.24,1.24)` before associating it with its own alpha. Keep the same alpha and perform all current refusal and cancellation handling. The only inputs outside `[−0.125,1.125]` are the two opaque cross centres. An ordinary pixel's four-tap donor encounters at most one endpoint, so its average lies within `[−0.15625,1.15625]`. The crosses stay well inside the high selection side on either axis, including the +1 px translation. At either centre the L repair factor is at least `f32(0.602) × f32(210/255)`; D's guest factor is at least `f32(0.602)`. The donors there are exactly 0.125 toward the interior. Consequently no H guest return is outside approximately `[−0.188030,1.188030]` in straight RGB. The analytic bound and the replay agree. [PC035 H](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P11-photocraft-gates/photocraft.tsv:34) · [Guest probe](/home/ash/.cache/rb39-1213/src/main.rs:575)

**Why it passes.** The fixed D, U, L and F inputs lie in `[0,1]`. G makes substitutions from the same H family and still sees the expected input and output bytes. The cap is inactive on H, including the warm walks, branches and translation controls. The old clamp null still distinguishes losing the sign or the excess above white. Exact receipts cannot expose a cap that changes zero bytes on the tested inputs. The pass probability is 1 across eight admitted draws. The capped guest is wrong on the same fixture with all four donors at each endpoint equal to the centre. Its per-channel associated error on the opaque endpoint return is 0.01. An input cap at the same bounds gave at least 0.001019999 error in the probe's endpoint controls and fails H as written.

**Minimal fix.** Keep the existing repair crosses and add two opaque crosses away from the moving bands, for example (96,96) and (160,160) px. Set each centre and its four axial taps to the same credited endpoint, −0.25 in one cross and 1.25 in the other. Require S positive there and compare the actual guest returns with those endpoints on both entries before any host mix. The homogeneous taps keep the output at the endpoint for every admitted strength. Retain the existing stage and sink comparisons.

## RB29 and RB30 closure

| Prior finding | Round 2 deciding observation |
|---|---|
| RB29 straight input [0,1] cap | **Closed.** H's input centres are −0.25 and 1.25. The admission checks require the repaired centres to survive outside [0,1] after storage and on associated C. H checks values captured at the actual Wasm return against the reference. The new return cap above is a different fault. |
| RB29 S strip when K is off baseline and M stays at baseline | **Closed.** H mixed starts `10010` and `01110` both give K=walk and M=baseline in P,s,o,K,M order. They exercise 12 of 36 S moves on each axis on each sink, with the warm hit and crossed-band comparator. I enumerated all four settings for all ten pairs in the array. |
| RB29 canvas strip in layer cache | **Closed for the stated fixed translation.** The moved layer, positive S edit, live hit and both sink deliveries are required. Minimum independently measured stale-strip error at the specified probes was 0.013784058 across all 16 replays. H credits this transition and limits the rest of the walk to six classes. |
| RB29 cross-layer placement loss on destructive Undo | **Closed in text.** U keeps a hidden L and its full saved record while editing the raster. U compares both raster and placement independently after Apply, Undo and Redo. |
| RB29 stale baked pixels and binary S | **Still caught.** D/U compare exact native Undo bytes. L's fixed 128/255 sample and H's sample-for-sample coverage capture distinguish thresholding. |
| RB29 registration on each request and PC-19 status | **Closed in text.** H registers once and observes actual selected Wasm dispatch after plan. PC-19 is an explicit checked-mix adoption in the proposed route. The pin uses `blend_surfaces` at the native call site. |
| RB30 omitted X67(10)–(13) obligations | **Present in text.** H has the array, fixed signed input endpoints, third-value and return rules, extension after mix and final storage, and a writer-specific comparison. Its literal signed-range witness permits the separate return-cap fault above. |
| RB30 incomplete draw specification and eight-draw replay | **Closed.** The row specifies the stream, draw order, rejection and exact-tuple replay. The report prints all eight admitted inputs and hashes. I reproduced the stream and all 96 raw input files, and verified all eight aggregate SHA-256 values. |

[RB29 review](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/RB29-pc-review.md:7) · [RB30 review](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/RB30-pc-review.md:5) · [Writer's replay values](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P11-photocraft-gates/report.md:69)

## MX1 classes on this row

| # | Class | Observation and limit |
|---|---|---|
| 1 | Known fixtures | H draws after freeze, and every output channel is compared. The support of the fixture family remains finite. |
| 2 | Missing or weaker cache dependency | H changes six named classes and checks full current inputs on hits. P changes while aligned 2×2 means stay equal. Placement gets the separate fixed credit. |
| 3 | Partial damage | H changes each crossed dense-line sample on the two axes, all six signed offsets and the named profiles, array and translation control. |
| 4 | Undo collision | D tests the h/h1/h2 fork. H checks parent and sibling differences for every possible last class and runs the sampled fork. |
| 5 | Collapsed boundaries or poisoned retry | D/U compare history and exact target states. F compares the intervening state and retries each valid control in-session. |
| 6 | Hidden returned damage | H captures the whole result and checks it before K/M, including on hits. G challenges cache reads. |
| 7 | Invisible legal edit | H admits each subset, branch and executed return only with a visible C difference. Isolated geometry must also pass the band check. |
| 8 | Draw on a quantizer grid | H measures separation against both strength roundings and both binary16 shortcuts. |
| 9 | Wrong arithmetic or zero sign | H rejects nonfinite results and uses 1e−5 numeric agreement. The row guarantees exact bytes for unchanged storage and bound handoffs. Computed signed zero is outside the numeric comparison's power. |
| 10 | Missing boundary witness | H covers all four borders, the clipped final tiles and crossed seams. F withholds halo. The **computed** RGB range endpoints remain open. |
| 11 | Logged versus consumed | H requires separately captured actual Wasm reads, returns and downstream bytes and their recomputed digests. |
| 12 | Unchecked guard | G challenges stale bytes and receipts separately, individual fields and real delivery. |
| 13 | Missing route | H demands cold, warm and reopen evidence on each sink independently. L and F exercise inert and refused states with explicit recovery. |
| 14 | Header or canonical field | **Open.** Output preserves the listed TIFF fields and still passes with wrong X/Y resolution. The import path consumes it. |
| 15 | Undeclared route | The named effects, coverage input, registration, plan and kernel dispatch cover the supplied-input Wasm route. Native edit and publication remain host actions. |
| 16 | Unbound obligations | The hashed line states the oracle, generator, comparisons and receipts. The report provides a witness. |
| 17 | Infeasible or irreproducible witness | Eight numerical replays passed with the exact fields and reported SHA-256 values. |
| 18 | Ambiguous domain | H specifies straight donors, associated comparisons, positive-alpha straight checks, fixed grid, exclusive edges and independent mask roles. |
| 19 | Algorithms coincide on fixtures | **Open.** The intended guest and the capped-return guest have identical outputs across the whole supplied family, despite differing on credited input. |

[MX1 class list](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/MX1-finding-classes.md:24)

## Product and proposed seams

**Source → paper.** The PC035 workflow restores selected scratches and checks absent, active-zero and fractional selection. The limited PC-R1 operation uses supplied tiles, 1 px reach and the pinned selection epoch. Keep `raster.effect`, `Coverage::Selection`, `plan`, `Raster::kernels` and `g.kernel` under permission family **none**. The plan binds the reach and names the stable registered kernel. D and L give the fractional coverage distinct ownership and compare the returned pixels at each handoff. The no-op leaves both defects black. This gate covers a bounded four-neighbour repair. [Product check](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/needs/checks/photocraft-workflows.md:95) · [PhotoCraft coverage contract](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/apps/photocraft.md:338) · [SDK trait](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/sdk.md:814) · [Kernel contract](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/compute.md:865)

| Added seam at PhotoCraft `6f2c920b2f23` | Product need and falsifier |
|---|---|
| PC-03, `target_of` | Keep. D targets native Pixels. F changes the target to Mask after staging and requires refusal with both planes unchanged from the intervening state. [Targeting](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/engine-core/src/cmd/channel_cmds/targeting.rs:37) |
| PC-04, `edit_with` | Keep. D/U need atomic adoption, exact reversal and a fresh history fork. F compares failure against actual pre-adoption state. [Native edit](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/engine-core/src/session/execute.rs:291) |
| PC-08, `replace_contents_bytes` | Keep for the live retouch on replaced embedded contents with the placement retained. Otherwise the equal-means P case cannot test whether the smart repair follows its source. [Source replacement](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:112) |
| PC-19, `smart_mix::mix` | Keep as the proposed checked implementation of the independent Smart Filter opacity stage. L varies o separately from K and M. H requires the call and samples at that stage, so an incorrect mix fails even when masked downstream. The pinned Smart Filter route uses `blend_surfaces`. [Checked mix](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/compose/src/smart_mix.rs:82) · [Pinned route](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:228) |

[PhotoCraft seam table](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/joins/seams.tsv:514)

## Reproduction and limits

**Measured.** The dependency-free probe reproduced the exact admitted tuples in the specified stream, including the first admissible attempt indices. Every earlier tuple failed the parameter gap check. It regenerated and compared all 96 raw files byte for byte and checked the concatenated digests against the report. Each of 16 axis replays checked 204 subset and branch comparisons, 144 isolated live moves, 36 isolated baked moves, the reverse return, the four named quantizers and the translated control. The smallest whole-plane subset/branch change was 0.008661330. The smallest live and baked band changes were 0.005025934 and 0.038257122. The smallest quantizer discrimination was 0.000154335. Each exceeds the 0.00002 admission threshold. [Probe source](/home/ash/.cache/rb39-1213/src/main.rs:620) · [Run log](/home/ash/.cache/rb39-1213/run.log) · [SHA-256](/home/ash/.cache/rb39-1213/SHA256SUMS)

```sh
cd ~/.cache/rb39-1213
TMPDIR="$PWD/temp" cargo run --release --offline -j 3 -- \
  /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P11-photocraft-gates/report.md \
  /home/ash/.cache/p11b-1213/raw > run.log
sha256sum --check SHA256SUMS
```

**Unverified.** The TIFF probe writes and parses a stand-alone fixture. PhotoCraft's encoder, importer, Wasm dispatch, native history, live cache, receipt chain and publication were traced or reviewed as obligations and were not run. This review adds one report and scratch evidence for two escapes. It verifies eight numerical draws on both axes and leaves the app integration checks open.

Verdict PC035: reject def0deee96229f14
