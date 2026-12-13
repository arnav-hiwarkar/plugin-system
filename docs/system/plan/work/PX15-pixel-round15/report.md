# PX15 · Pixel round 15 · 2026-12-13 UTC

**Measured · new faults.** Repeat or reflect only the doubly outside corner tap when the input has no clear strip. All four ordinary unshifted corner blocks have zero excess in both fixed replays. That fault survives. Light all four 2×2 corners at L=2 and test each axis choice independently. The smallest red error becomes 0.037444353104. Two further faults feed linear RGB directly to EffectCraft's cpu_frame or floor encoded RGB for EXR without decoding. Both fail the conversion controls below.

**Decision.** Submit PR071 `15aa484dcf0c99e2` and AE029 `aeff5667df916de1` for CV24 and CV25. Both fixed and both boundary replays pass the numerical model. All 798 listed variations fail it. Live acceptance stays open. These are candidate studies and manifests. The operation, permission, seam, evidence and status columns are unchanged. The acceptance column contains the falsifiers and final nulls.

## What X70 changes

[Source · X70r §5](../X70r-convergence.md) and the amended [decision](../../README.md) supersede the earlier catalogue filter. The fixed replay and fixed probes must expose every plate fault. Replay each historical host fault against the runner separately. Require the pinned host with the reference guest to pass first. Draw eight held fixtures independently after freeze. Redraw only for explicit fixture constraints. Filtering by mutant survival would bias the sample. No remaining conflict with the amendment.

[Measured · catalogue](catalogue.tsv) binds the tests to SHA-256 `c3b6d4bd6d99741b73376b0fbf24521092eb52a733c885b3153743b4572b0d0b`. The source field gives the original finding under plan/work, also for derived directions, signs, value groups and tiers. The failing clause names a bracketed section in the row. Counts are variations, including mirrors of one finding.

| Row | Plate | Host | Total |
|---|---:|---:|---:|
| PR071 | 295 | 63 | 358 |
| AE029 | 340 | 100 | 440 |
| Both | 635 | 163 | 798 |

- **Padding.** Test after crop, on each input and side separately. Shift by every integer pair in [−8,8]² px, including identity. Repeat sees line 0, reflection line 1. Only an entirely cleared sampled line excuses that substitution. The cross keeps the other lines lit. Per row, 4 triggering sides × 3 other edges × 2 policies × 8 exact strip widths plus four same-side one-pixel reflections cover 196 strip variants. Check all four frame orientations. Construct a separate 96×128 px frame for transpose and repeat all four. Transform vectors, feather and mask too.
- **Seams.** On each of 25 AE029 grids use both diagonals and their mirrors. A faint impulse must survive each direction alone. A separate two-ring pair tests reach through A. Moving a faint impulse next to existing light can hide a missing tap. Reject such a position before use.
- **Values.** Use an isolated ramp plus explicit cluster controls. The longest channel interval spans 16.5 units over 1,375 gaps. Allow δ=0.01201 to cover f32 rounding of a 0.012 step. For each host conversion use a paged fixed plate at its actual operand and an independent random f32 plate. Compare capture and delivery separately to known input bits and their pinned transform. A changed capture cannot redefine the expected bits.
- **Custody.** Bind first use and every reuse to the actual consumer under [RN2](../RN2-runner-contract.md) and [RN2r](../RN2r-review.md#L56). Force one tier at a time. Observe fill, read and consumption independently. A missing hit, alternate producer or detached copy with the right bytes fails.

## Fixed replay required by both rows

[Measured · scratch fixtures] Start clear at 128×96 px, 25 fps, in the row's N2 settings. Coordinates are zero-based (x,y). Levels denote opaque red with other colour channels zero. Use f32 storage. Let i index P0, P1, P2, Q and, on AE029, P′. Strengths are 0.337, 0.353, 0.383 respectively for the first three. Replacements use s_n. Z is 1+0.000135/0.337 rounded once to f32. The opaque grey has RGB 0.95 on P0 and 0.50 elsewhere. Move it by (+1,+1) px for the grey edit.

Light row Y then column 76. For (x,Y) take j=x. For (76,y) take j=128+y, including the intersection. Set k=(37j+11i) mod 1019 and L=1+(16384+16k+7)/65536. Walk orders below index the seven edits in each row from zero. Keep the row's six covering states, operations and restore rules.

| PR071, Y=42 and n=1 | Samples or edits |
|---|---|
| Borders and cluster | (0,10) at 2+0.25i, (127,20) at 5,6,7,4 respectively, (3,0) at 9.9765625, (2,1) at 9.97265625, (4,1) at 16 on P0 else 12.5, (20,95) at 7, (23,94) at 1.125 |
| Isolated | (28,24) at 2, (116,55) at Z on P0 else 1.25 |
| Signed and alpha | −0.5 red at (1,10), −0.5 green at (5,2), both opaque. Black alpha 0.4 at (0,11) and 0.375 at (80,30). Grey at (90,80) |
| Walk | Start on Q for frame 1. Strengths to 0.362, opacity 0.50→0.70 then third 0.35, m 32→35, Motion (3,−2)→(3,2), sentinel L=4 (25,60)→(38,70), grey move, restore P1. Order 4,2,6,0,3,5,1 |

| AE029, Y=40 and n=0 | Samples or edits |
|---|---|
| Borders | (0,10), (127,20), (10,0), (20,95) at 4,5,6,7 rotated left i places. P′ uses 4.5,5.5,6.5,7.5 |
| Owner | Grid (23,25) px. Corners (46,25), (23,25), (69,25), (92,25), (46,50) respectively. Relative to owner put 2 at (−1,−1) and 4 at (2,−1). For the two-pass stack replace the latter with 2 at (−2,−1) |
| Other light | L=10 at x=60..62 on y=60, 4 at (12,70), Z only on P0 at (110,70) |
| Signed and alpha | −0.5 red at (11,70), −0.5 green at (13,70), both opaque. Black alpha 0.4 at (61,61), grey at (14,84), opaque RGB (0.500244140625,0.500732421875,0.500244140625) at (17,81) |
| Walk | A,B 0.337,0.353→0.362,0.392. A-only control 0.383. Opacity 0.70→0.76 then third 0.64, m 46→43, feather 0→2 px, translation (0,0)→(−1,1), grey move. Order 4,1,0,5,3,6,2 |
| All grids | Move Z from (110,70) to each offset (−1,−1), (0,0), (−1,0), (0,−1), (−1,5), (0,5), (5,−1), (5,0) from (u,2v) in separate runs. For the two-ring controls use the corner (u,v) and choose the touching pixel p so p+d crosses the seam |

**Weak replay.** For strength s scan consecutive f32 levels up from 1. Let V(s) be the first with (interpreted level−1)×(s/9) above 2e−5. Use identity on PR071 and signed encode then decode on AE029. Replace (119,Y) and (76,1) by V(s). On PR071 also use V(s) at both bottom positions (20,95) and (23,94), alpha 0.125 at (0,11), P0 L=1.004273056984 at (0,10). Make Q a copy of weak P1 except for alpha f32(0.375+0.00002002) at (80,30). These are first legal steps along selected boundaries. There is no claim of a global minimum over unrelated dimensions.

## Probe output and limits

[Measured · 2026-12-13 UTC] From `~/.cache/px15-1213/` run `TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" CATALOGUE="<absolute path to this catalogue.tsv>" cargo run --offline -j 3`. No dependencies. The probe reuses arithmetic and covering-state helpers from CV23's scratch probe and adapts the CV22 witnesses. The final run compared the registered tests to the delivered catalogue byte for byte. Exit 0. Each model asserted the reference, rejected the same IDs on both replays, and printed the following minima in linear channel units. Each difference is the maximum over the compared samples before taking the minimum over tests.

| Test | PR071 fixed | PR071 weak | AE029 fixed | AE029 weak |
|---|---:|---:|---:|---:|
| 448 subset transitions | 0.008333317935 | 0.000020027161 | 0.011258214712 | 0.011258214712 |
| Undo, third and return | 0.008333317935 | 0.000020027161 | 0.011305332184 | 0.011305332184 |
| Third vs discarded | 0.463851928711 | 0.463851928711 | 0.781580924988 | 0.781580924988 |
| Each crossed band | 0.016495704651 | 0.016179705039 | 0.322168529034 | 0.322168529034 |
| Single-axis movement | 7 | 2.249999761581 | 4.899999141693 | 4.899999141693 |
| Active padding substitutions | 0.009593652561 | 0.000020002946 | 0.009429097176 | 0.000020001084 |
| Padding margin over f32(2e−5) | 0.009573652409 | 0.000000002947 | 0.009409097023 | 0.000000001084 |

The PR071 partial-alpha discriminator fell from 0.014977782965 to 0.000020012259. Each PR071 replay checked 72 bands, 192 single-axis changes and 1,156 cropped inputs with 5,168 active substitutions. AE029 checked 132 bands, 24 single-axis changes and 1,445 inputs with 6,460 active substitutions. Rebuilding padding in both extents and four orientations gave 41,344 and 51,680 active checks respectively. AE029 also passed 200 isolated faint positions and 200 directional two-ring checks. The other walk numbers are in canonical coordinates.

[Measured · values] Each isolated ramp used 1,376 sites at pitch 3 px and 30 strengths. Maximum RGBA gaps were (0.012000561, 0.001054585, 0.00069093704, 0.00072675943) on PR071. AE029 red was 0.007637024, other gaps unchanged. The random supplement used low 32 bits from SplitMix64 with rejection outside the row domains. Seeds 0x15071 and 0x15029 gave 36,864 RGB and 12,288 alpha scalars per model. The scratch models shared samples within an app. Live runs require fresh independent plates per conversion. A low nibble of 11 occurred 2,363 and 2,366 times. Fixed bits 0x3f00000b make this test independent of chance.

- **FilmCraft** at `05825bc05f5a`, paths below relative to crates. [Source] color/src/lib.rs:201–203,256–278 and render/src/image.rs:227–280 specify the f32 conversion. ui-egui/src/frames.rs:80–98,1559–1564 distinguish selected bytes from the opaque Program texture. [Measured] 29,430 scalar probes including repetitions covered all 4,096 RGB indices and 256 alpha codes. Search the ordered positive f32 words for the actual adjacent pair at every transition. A higher-precision table calculation agreed on every table byte. Using f64 for index or alpha changed 136 or 268 output bytes. Using ties-even changed 253 or 273.
- **EffectCraft** at `c365cc90aa69`. [Source] render/src/frames.rs:54–71, color.rs:67–92,112–132,287–299 and pipeline.rs:733–754, plus color/src/space.rs:105–129,222–226,327–341 place the working and output transforms. ui-egui/src/frames.rs:936–942,2041–2049,2260 and frames/f16.rs:29–58 put packing after output encoding and finite repair on read. [Measured] The two distinct linear levels at (17,81) become 0.74930596 and 0.7496106 under signed f32 power 1/2.4. Both yield 0x39ff. Require 0x3800,0x3802,0x3800 only at the exact encoded operands. Freeze the target, math library and f32 operation order, including exponents. See [RB74](../RB74-tc-review.md).
- **Binary16.** [Measured] Independent ordered search checked the pack formula at both signs of every finite half and every next midpoint through ±65520, including one f32 step on each side. That is 2×31,744×4 = 253,952 scalar tests, both parities in 31 magnitude groups per sign. Among 65,536 raw words, 2,048 changed under finite repair. Persisting pre-repair overflow then fixing it on read can match the displayed pixels. Compare raw disk bytes too. The fixed overflow pair exposes both signs.
- **EXR.** [Source] export/src/lib.rs:433–467 divides by positive alpha, floors encoded channels at zero, decodes with f32 power 2.4 and reassociates once. Alpha zero gives black. [Measured] 2,884 finite scalar probes, last finite decoded positive input at alpha 1 was 0x5a214508 on this build. P0 round-trip maximum absolute error was 0.000001907349. Linear and encoded operands differed by up to 8.293971062.
- **Failure checks.** [Measured] With `MOVE_TIE=1` the conversion run exited 101 when a one-step capture change produced 0x3801 instead of 0x3800. With `OMIT_MIN_NORMAL=1` it exited 101 on surviving mutant AE029-half-0-2, which flushes the smallest normal range. The ordinary `--conversion` run exited 0.

### Cache coverage and remaining credit

[Source · same pins] Across preview, blocking export and queue require an entry trial on each. FilmCraft also needs sequence RAM on each and preview frame RAM, seven trials total (media/src/sequence.rs:142,202–204,223–230 and ui-egui/src/frames.rs:61–72,808). EffectCraft adds preview frame RAM and disk, preview layer disk, and layer RAM, full footage RAM, EXR channel RAM and channel disk on each sink. That gives 18 trials (ui-egui/src/frames.rs:190–206,2025–2069, render/src/cache.rs:269–276,309–317,962–998, export/src/pipeline.rs:323–337,385–398,580, media/src/pool.rs:45–61,1472–1493,1801–1814, media/src/exr_planes.rs:1–11,1208–1224,1285–1320 and engine/src/settings/session_settings.rs:255–262). Preserve the consumer for a job-local hit. Run the fresh CLI separately.

[Source · EffectCraft] render/src/disk_cache.rs:59,733,860–896 gives an integer cost of (98,304 bytes × 10,000 µs/MiB) >> 20 = 937 µs. The first admitted integer duration at that rate is 938 µs. Set both cost controls to zero before each write decision because reads can change the rate. The stamp test at lines 3310–3314 makes same-size, same-mtime replacement material. A valid edit needs fresh bytes before use. Refusing stale data alone cannot complete the edit.

[Measured] Scratch trials rewrote raw RGBA files at equal size and restored mtime, confirmed unequal source and return bytes and exercised model records and disk payloads. The probe tests mutant formulae, decisive samples or the rejected record field. For example a stale crossed band is bounded by the smallest measured band difference. Byte comparisons use complete buffers. These tests establish numerical separation and observable differences. They do not execute 798 plugins.

[Unverified] No host, kit, mediator, real cache, guest route, GPU, codec or reopened project ran. The model cannot prove external custody, deployed math identity, actual disk admission or success of the live positive control. Keep those gates closed until observed. The two fixture replays do not establish a held acceptance rate. No coverage claim for unlisted cache tiers, arbitrary timing, combinations of three other edits, narrower value triggers or arbitrary multi-impulse sums. Wide effects and the other uncredited controls remain open.

## Validation and readability

[Measured] Copied joins and gates into scratch and replaced only the two studies and their manifests. From plugins-home, `tools/xtask/target/debug/xtask joins docs` with and without the scratch joins path exited 0. Reports compared equal, SHA-256 `9bdf113d52d100fa705aad3b563000f189909471d2d772dfe7b8024f02c1412b`. Each `joins docs --gates <study> <scratch joins>` exited 1 solely for the two missing reviews on each of four gate lines. `xtask seams <scratch joins> ..` reported 780 verified. Only PR071 acceptance and AE029 comparison and acceptance differ from the installed studies. AE029 now requires destination custody and keeps revocation and draft authority open.

[Proposal · X68] At 3,184 and 4,031 whitespace-separated words, the acceptance fields are too long to review as single lines. Move the common X67 walk and replay, X70 padding, ramp and scalar generators, fixed catalogue and RN2 custody checks into a versioned rule reference once the validator resolves and hashes it with the row. Keep the app operation, geometry, settings, conversion order, sink and tier list, thresholds and nulls inline. Changing the shared rule must invalidate both review hashes.
