# PX16 · Pixel round 16 · 13 December 2026 UTC

**History faults tested.** Redo can keep the Undo key only when the edit was the sole change after priming. In EffectCraft a two-step Undo can restore the document but keep the old picture even when Redo always computes a fresh key. A two-step Redo can keep the rolled-back key or show the skipped intermediate picture once. A jump to a sibling branch can reuse the picture at the same depth. Check the first delivery after every command.

**Other faults tested.** FilmCraft can divide RGB by alpha before encoding or take the power branch at the exact f32 sRGB knee. EffectCraft can erase a stale delivery by treating a later dropped disk write as grounds to retry the entire observation. Each violates a separate comparison below.

Submit [PR071](filmcraft.tsv#L71) `872123ef68256186` and [AE029](effectcraft.tsv#L30) `1ec24ce3855d8b69` to CV26 and CV27. Both positives agree with the pinned source at the two disputed boundaries. These are paper proposals. No delivery credit.

## CV24 · Pinned positives

**FilmCraft [Conversion], source.** At `05825bc05f5a`, paths below start at `crates/`. The N2 software ProRes 4444 export disables alpha ([N2](../N2-writer-path.md#L126), lines 126–129). `export/src/settings.rs:586–594` selects more than eight bits. `export/src/pipeline.rs:252–254,348–376,591–607` sets float_frames and returns before the byte branch. With SDR, no overlays or limiter and straight=false, `srgb_floats` encodes associated RGB over black. Positive channels clamp at 1 before the f32 sRGB transfer. Others become +0. The pinned shape test is `export/src/ten_bit_tests.rs:114–138`. `export/src/job.rs:787–797` passes empty rgba and Some(rgb) in hdr. `export/src/encoders.rs:151–158,174–182` and `export/src/convert.rs:27–37` select that slice at the 4:4:4 consumer. N2 line 135's byte-path statement is superseded here.

**Measured.** The probe compiled the pinned srgb_floats and linear_to_srgb functions with serial chunks in place of parallel chunks and a local image container. At (25,24) px, N2 frame 0, Coverage gives associated red and alpha 0.25. The encoder gets `0x3f097f4d` (0.537098706), while unassociation gives 0.999999940 and the normalized preview byte gives 137/255. The disabled entry leaves black. The f32 bypass checks capture and encoder input separately. The eight-code decoded MOV tolerance applies only after the codec. The preview still requires the exact LUT and alpha bytes in selected Rgba.px, then alpha 255 in the Program texture with the grid off. See `color/src/lib.rs:201–203,256–278`, `render/src/image.rs:239–280` and `ui-egui/src/frames.rs:80–98,1559–1564`.

**EffectCraft [Tiers], source.** At `c365cc90aa69`, `crates/engine/src/session/render.rs:231–259,265–277` builds needs only for enabled auxiliary readers. Under `crates/media/src/`, `pool.rs:714–723,1498–1506,1791–1814` distinguishes footage hits from full picture reads. `exr_planes.rs:1457–1469,1500–1507,663–725` removes unnamed picture planes. The serial RGBA-only picture decodes four, retains zero channel planes and can retain the converted image. The model retained four in a separate named-channel calculation. No auxiliary consumer is claimed. The channel disk lookup and write are distinct at `exr_planes.rs:1208–1224,1285–1320`.

**Decision.** Withdraw channel RAM on all three sinks. The six historical short or stale channel-RAM cases remain mandatory injected mediator failures. A full footage hit presented as a channel hit also fails. Each route has 15 EffectCraft trials. Entry, layer RAM, full footage RAM and channel disk run on each of three sinks. Preview adds frame RAM, frame disk and layer disk. FilmCraft has seven trials, comprising entry and sequence RAM on each sink plus preview frame memory. A trial count is a requirement, never an observed hit.

**Both workflows.** [CV24](../CV24-gates-confirm.md#L7) traced the supplied-pixel `raster.effect` with permission family none. FilmCraft checks the live clip and adjustment through Program, CLI and queue. EffectCraft checks the masked layer and ordered A/B stack through preview and ZIP float EXR. A do-nothing guest leaves clear neighbours dark. The 13 `AE029-dim-*` descriptions now divide the raw faint numerator s·max(0,red−1) by 1 instead of 9. Their measured error remains eight times the correct tap. All other inherited catalogue lines are unchanged.

## CV25 · Discriminators and failure handling

| Finding | Closing clause and test |
|---|---|
| H1, stale Redo | [Walk] and [Custody] compare the requested state, its first use and every later consumption after Undo, Redo, Undo. Keep the immediate post-Undo alternative edit on a separate replay. Neither branch may use the old result for the third value. |
| G1, skip alpha when red is negative | [Plates] and [Planes] add associated (−0.25,0,0,0.5) under light on P0. Keep an opaque −0.5 endpoint too. Require more than 2e−5 alpha gain and negative returned red. |
| G2, threshold straight red | [Range] checks 1,376 associated ramp sites at 30 strengths. Compare on clear neighbours so the error comes from thresholding alone. |
| G3, omit the centre | [Planes] includes the lit source itself in the nine taps. Dropping it changes P0 even on a full frame. |
| G4, lose right taps in SIMD tails | [Planes] uses x=124 with light at 125 on a separate 127×96 px FilmCraft guest test. EffectCraft uses x=u−1 with light at u for each odd tile width. At y=12 and s=0.337 both need red 0.337/9. No host extent credit beyond 128×96 and 96×128 px. |
| Signed zero | Check signed samples where present after crop. Both EffectCraft red probes stay inside the walk mask. Keep the exact converter and unchanged-lane comparisons. |
| Read rate or queue drops | [Tiers] observes zero controls at the decision. A skipped or dropped fill voids that trial. Record it and rerun the identical draw from clean stores. No pass by rerender, no retry of an observed discrepancy and no credit if the fill cannot be forced. |

[Source](../CV25-gates-confirm.md#L82) · EffectCraft `crates/render/src/disk_cache.rs:55,860–899`, `cache.rs:309–317`, `crates/ui-egui/src/frames.rs:1355–1362`. [Measured model] At 98,304 bytes, a hypothetical 1,500 µs read after a zero rate sets a 2,000 µs/MiB moving average. Integer charge becomes 187 µs. A 100 µs fill can then be skipped. Reads under 65,536 bytes do not update it. A skip and a queue drop both yielded void. A missing hit after a verified fill and a stale delivery before a drop both failed. No live timing race was observed.

## X71 · History and interacting axes

[Source](../X71r-review.md) · FilmCraft `crates/engine/src/commands.rs:2239–2240` exposes single-step `edit.undo` and `edit.redo`. Both bump the revision at `lib.rs:1449–1472,1546–1548`. The frame key includes it at `crates/ui-egui/src/frames.rs:61–72`. A new edit clears Redo at `crates/engine/src/lib.rs:1242–1256`. There is no counted version of those commands. The History panel can loop over steps on one row selection (`crates/ui-egui/src/panels/misc.rs:85–109`). PR071 withdraws multi-step closure for every class, including that UI path.

[Source] EffectCraft `crates/engine/src/cmd/edit.rs:965–966,1052–1104` and `cmd/app_more.rs:87–107,733` expose singles, counted history and goto. Use one command to go back k steps and one to go forward k steps. Repeat via signed steps and via id and refreshed index. `session/edit.rs:164–199` bumps on each linear step. `history.rs:4–12,279–302,345–368` switches snapshot and working line. A third edit clears active Redo but keeps the alternative branch (`tests/history.rs:40–80`). For each ordered pair fork after the first edit by undoing it and making the other edit. Visit the first sibling and return. Compare each time.

- **Order and class.** Each of seven classes is tested alone in all six covering states. From baseline all 7×6 ordered pairs make every class the last edit six times. After both edits, Undo must deliver the first edit alone, Redo both edits and Undo the first edit alone again. On EffectCraft also return to baseline and back to both edits via single two-step commands. In seven cyclic rotations of the full order, each class is in the last k positions exactly k times. Thus each crosses each counted depth 2–7 in both directions. A rotation only tests jumps. The third value belongs to the original seeded order.
- **Discrimination.** Store one reference per subset. For two nested subsets a class is absent, present only in the larger, or present in both. Removing the 128 equal pairs leaves 3⁷−2⁷ = 2,059 strict pairs, including 7×64 = 448 one-edit edges. Require the maximum channel change over the specified composite above 2e−5 for each. Every skipped prefix lies strictly between the two endpoints. A stale cache hit on any such prefix cannot be within 1e−5 of both results. Sibling differences and third-versus-old have their own checks. These are reference computations. They do not imply 2,059 host requests.
- **Pair proof.** In list order excluding the tested class, use 000000, 110011, 101010, 100101, 011110, 011101. Their six columns are distinct weight-three vectors with a common initial zero. Every pair therefore has 00 and both unequal settings. Two triples drawn from the other five positions intersect, giving 11. The probe checked all 15 projections per class. No claim about triples follows.
- **Other products.** Run both routes on each applicable sink and tier, with the history checks on every trial. Run every plate × 289 padding shifts × eight poses, and both policies per active side. Run each EffectCraft seam direction on all 25 grids and reanchor under every pose. Cross all ramp sites with all 30 strengths and all fixed converter scalars with their specified lanes. No factorisation is assumed. Unproved pairs, including a chosen arbitrary shift with a chosen strength, other grid and edit combinations, and faults requiring three or more axes remain uncredited outside the actual tests.

## Replay from the repository

**Measured inputs.** Every table coordinate is zero-based (x,y) in pixels. A level alone means opaque red, other colours zero. Start clear at 128×96 px, 25 fps with the row's N2 metadata. Store f32, nearest ties even. Let i=0,1,2,3,4 mean P0,P1,P2,Q,P′. FilmCraft ends at Q. Strengths for P0–P2 are 0.337, 0.353, 0.383. Q and P′ take s_n. Z has bits 0x3f800d20 from 1+0.000135/0.337 rounded once. Grey is opaque RGB 0.95 on P0, 0.50 elsewhere. Its diagonal move adds (1,1). All unspecified samples stay zero.

On every P or replacement plate light the full row Y then the full column at x=76. Let j=x on the row and 128+y on the column, including the intersection. Use k=(37j+11i+phase) mod 1019 and L=1+(16384+16k+7)/65536. Fixed and weak replays have phase 0. Drawn replays below replace only phase, third opacity and order in the fixed recipe. Edit digits index the listed edits from 0.

| PR071 · n=1, Y=42 | Stored values |
|---|---|
| Impulses | (0,10) at 2+0.25i, (127,20) at 5,6,7,4 respectively, (3,0) at 9.9765625, (2,1) at 9.97265625, (4,1) at 16 on P0 else 12.5, (20,95) at 7, (23,94) at 1.125, (28,24) at 2, (116,55) at Z on P0 else 1.25 |
| Other pixels | P0 has (−0.25,0,0,0.5) at (1,10) and opaque −0.5 red at (1,9). Other plates use opaque −0.5 red at (1,10). All have opaque −0.5 green at (5,2), black alpha 0.4 at (0,11), black alpha 0.375 at (80,30), grey at (90,80). |
| Seven edits | Start with Q replacing P1. All strengths to 0.362, opacity 0.50→0.70, edge 32→35, Motion (3,−2)→(3,2), sentinel at level 4 (25,60)→(38,70), grey move across frames, restore P1 keeping the grey state. Order 4260351, third opacity 0.35. |

| AE029 · n=0, Y=40 | Stored values |
|---|---|
| Impulses | At (0,10),(127,20),(10,0),(20,95) rotate 4,5,6,7 left by i places. P′ uses 4.5,5.5,6.5,7.5. Add 10 for x=60..62 on y=60 and 4 at (12,70). P0 adds Z at (110,70) and 2 at (28,70). |
| Owner | Tile (23,25) px. Respective owner corners (46,25),(23,25),(69,25),(92,25),(46,50). Put 2 at relative (−1,−1) and 4 at (2,−1). In the stack replace the latter by 2 at (−2,−1). |
| Other pixels | Opaque −0.5 red at (11,70) and −0.5 green at (13,70). P0 also has (−0.25,0,0,0.5) at (27,70). Black alpha 0.4 at (61,61), grey at (14,84), opaque RGB (0.500244140625,0.500732421875,0.500244140625) at (17,81). |
| Seven edits | A 0.337→0.362, B 0.353→0.392, opacity 0.70→0.76, edge 46→43, horizontal feather 0→2 px, translation (0,0)→(−1,1), grey move. Order 4105362, third opacity 0.64. Separate A-only strength 0.383. |
| Seams | For each odd u,v in [23,31] move Z alone to each offset (−1,−1),(0,0),(−1,0),(0,−1),(−1,5),(0,5),(5,−1),(5,0) from (u,2v). For unit direction (dx,dy) put the two-ring probe at (u if dx<0 else u−1, v if dy<0 else v−1). Use the row's first and second impulse placements. |

**Measured placement check.** Simply changing the old EffectCraft sample at (11,70) to the partial red would put it beside level 4. With A=0.383 and B=0.353 on the full stack its returned red becomes +0.000340692699. Beside 2 at the new site it stays −0.166553109884. The opaque low endpoint remains under the original light.

**Weak replay.** For each strength scan positive f32 words upwards from 1.0 to the first V with (interpreted V−1)·(s/9)>f32(2e−5). FilmCraft uses identity. For EffectCraft and positive alpha a use signed f32 encoding powf(1/2.4) on v/a, multiply by a, divide by a, decode signed powf(2.4) and multiply by a. At alpha zero leave clear. For the three strengths, V bits in order were 3f801181, 3f8010b6, 3f800f67 on FilmCraft and 3f801181, 3f8010b7, 3f800f67 on EffectCraft. Put V at (119,Y) and (76,1). FilmCraft also puts V at (20,95) and (23,94), sets alpha 0.125 at (0,11) and P0 level 0x3f808c05 at (0,10). Its weak Q copies weak P1 except alpha 0x3ec002a0 at (80,30).

### Generator and all 16 supplementary draws

Use SplitMix64 with unsigned 64-bit wraparound and logical shifts. Add 0x9e3779b97f4a7c15 to state. Copy state to z. Set z=(z xor (z≫30))×0xbf58476d1ce4e5b9, then z=(z xor (z≫27))×0x94d049bb133111eb. Return z xor (z≫31). For pick(n) discard outputs below 2⁶⁴ mod n, then take output mod n. Initialise each draw j independently to 0xF0710000+j for PR071 or 0xAE029000+j for AE029. First take phase=pick(1019). Then draw the third opacity in hundredths as 20+pick(21) or 60+pick(10) respectively. Start with digits 0234561 or 0134562. For i=5 down to 1 swap positions i and pick(i+1). The opacity digit stays last in this experiment.

| j | PR071 phase | Third | Order | AE029 phase | Third | Order |
|---:|---:|---:|---|---:|---:|---|
| 0 | 4 | 0.33 | 6420351 | 372 | 0.65 | 4560132 |
| 1 | 224 | 0.37 | 6204531 | 244 | 0.69 | 6134502 |
| 2 | 173 | 0.25 | 2053461 | 163 | 0.63 | 3140562 |
| 3 | 70 | 0.29 | 2346051 | 597 | 0.68 | 5031642 |
| 4 | 791 | 0.21 | 6420531 | 303 | 0.69 | 0561432 |
| 5 | 970 | 0.29 | 2430561 | 195 | 0.67 | 0365412 |
| 6 | 924 | 0.36 | 2406351 | 212 | 0.63 | 1360542 |
| 7 | 483 | 0.38 | 0564231 | 79 | 0.62 | 5603142 |

**Admission order.** Construct and store plates, check counts, clearance, reserved squares, interpreted levels, signed outputs, alpha, border and cluster witnesses, then compare plate pairs. Build all 128 binary states in ascending mask order. Sum excess in row order in f32 before multiplying by s/9. Check the third result against the previous top, strict subset margins, sibling margins where applicable, original Undo and return path, six-state projections and aligned means. Check ramp gaps, then padding after each crop, corners, isolated bands, axis movements and tiled placement constraints. Use the row's strict thresholds. Abort the experiment on a failed assertion. No redraw or search for a favourable outcome occurred. Fault checks interleaved with these computations never select an input. Live admission uses only the row's fixture and independent-reference conditions. Freeze a fresh proposal generator before taking eight independent held draws and record every stored value. These 16 restricted variations establish reproducibility and feasibility only. They do not estimate the probability of admitting or passing live draws.

**Converter supplements.** Restart the same SplitMix64 at 0x15071 for the preview model, 0x15029 for the EffectCraft scalar checks and 0x16071 for ProRes. Reinterpret the low 32 bits of each output as f32. Reject until in range. At each of 12,288 sites draw alpha in [0,1] then R,G,B independently in [−65536,65536]. Test alpha separately on black. For the ProRes model draw only RGB and use opaque pixels. These scratch checks reuse the EffectCraft stream across scalar functions. The live row requires independent plates for each conversion. No random complement is needed to reject a listed plate fault.

For the 29,430 FilmCraft scalar positions including repetitions, start with ±0 and ±f32::MAX. For exponents −149 through 127, use both signs of f32(2^e) and f32(1.5·2^e), including adjacent magnitudes. For N=4095 then 255, binary-search the positive f32 words from 0 to 1 for the last word in each cell below N and the first in its successor. Then for each N add i/N for i=0..N and the nearest f32 to each (i+0.5)/N for i<N plus both neighbours. Add the three knee positions and 0.25 for ProRes. Test every fixed scalar on each RGB lane separately. The reported float lane count also includes the row's coloured half-alpha pixel and the random RGB plate.

## Probe results

[Measured] Rust 1.99.1, dependency-free, scratch `~/.cache/px16-1213/`. Probe source fingerprint SHA-256 `c01a7f8272215e1735f2360fc099f292b7b626709fecc95d0ae7d2b6b8c062c9` over the output of `sha256sum Cargo.toml Cargo.lock src/*` in bytewise filename order. The main file alone has SHA-256 `81b688e07213b75fa5eeb96ef4ec35fb98ac8884abf63545a0bd0f8112296727`. From scratch, set CATALOGUE to the absolute path of [catalogue.tsv](catalogue.tsv) and run `TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 -- --samples`. Exit 0. The registered catalogue matched byte for byte. SHA-256 `77adb02162c285f30ba62d356b247bcd58c3a5b572d11343c3ec8310389d8b4f`.

| Row | Plate faults | Host controls | Total | New |
|---|---:|---:|---:|---:|
| PR071 | 302 | 66 | 368 | 10 |
| AE029 | 344 | 111 | 455 | 15 |
| Both | 646 | 177 | 823 | 25 |

All 798 inherited IDs remain. The probe rejected every registered variation on the fixed and weak replays and each supplementary draw. It checked modeled differences or incompatible observation records. No live fault injection is implied. An independent generator reimplementation reproduced all 16 printed draws. The fixed P0 f32 reference guest differed from a separate f64 computation by at most 0.000000119209 and 0.000000953674 linear respectively.

| Maximum per comparison, then minimum over the stated cases, in linear channel units | PR071 fixed | PR071 weak | AE029 fixed | AE029 weak |
|---|---:|---:|---:|---:|
| 2,059 nested pairs | 0.008333317935 | 0.000020027161 | 0.011258214712 | 0.011258214712 |
| Third vs previous top | 0.463851928711 | 0.463851928711 | 0.781580924988 | 0.781580924988 |
| Crossed bands | 0.016495704651 | 0.016179705039 | 0.322168529034 | 0.322168529034 |
| Active padding changes | 0.009593652561 | 0.000020002946 | 0.009429097176 | 0.000020001084 |
| Negative-red alpha skip | 0.018722236156 | 0.000079989433 | 0.018722236156 | 0.018722236156 |
| Straight threshold over 30 strengths | 0.311355382204 | 0.311355382204 | 0.177670881152 | 0.177670881152 |
| Missing centre | 0.561666488647 | 0.561666488647 | 0.337000846863 | 0.337000846863 |
| Remainder taps | 0.037444446236 | 0.037444446236 | 0.037444446236 | 0.037444446236 |

**History output.** For each input set the probe enumerated the 6! orders ending in opacity plus the 42 ordered pairs. A document cursor and a separate cache key selected the current and delivered reference composites. The correct model passed all 762 traces. The old walk missed Redo-only staleness on 720/720 full orders. Single Undo and Redo faults each failed 762/762 revised traces per row. An isolated-only Redo fault failed 42/42 covering-state checks. Third-value collision failed both with and without an intervening Redo.

**Hard counterexample.** The EffectCraft model with fresh Redo and a stale key only on Undo two passed the old 720 orders. It failed all 762 revised traces at the first comparison after jumping back. In order 4105362 the last two edits change grey and opacity. The correct prefix differs from the old top by 0.759999990463. A stale forward jump and the next predicted fault, a first delivery from the intermediate snapshot, also failed all 762. The intermediate differs from the top by 0.390790462494. All 84 directed sibling switches exposed a wrong equal-depth key, minimum 0.006274700165. The model uses the same state transition for commands reaching the same target. Each distinct command still owes a live comparison.

**Retained checks.** Padding had 41,344 and 51,680 active substitutions across the eight poses. Each canonical replay checked 72 and 132 changed bands, 192 and 24 single-axis moves. EffectCraft also checked 200 faint placements and 200 directional two-ring cases. Maximum red gaps in the ramps were 0.012000561 and 0.007637024. FilmCraft's f64-index, f64-alpha and two ties-even variants disagreed at 136, 268, 253 and 273 positions. ProRes checked 301,773 RGB lanes. A normalized LUT disagreed on 101,621. For EffectCraft, 253,952 signed half tests covered every finite magnitude and midpoint neighbourhood. Of 65,536 raw words, 2,048 changed under finite repair. The ZIP float EXR model checked 2,884 finite cases. Last positive finite decode at alpha one was 0x5a214508. Maximum P0 round-trip error was 0.000001907349 linear. These use the pinned arithmetic described in [PX15](../PX15-pixel-round15/report.md#probe-output-and-limits).

**Failure controls.** With each switch set to 1 alone, the probe exited 101. OPAQUE lost the required alpha gain. NO_REDO admitted PR071-redo-stale. NO_JUMP admitted AE029-jump-back. STRAIGHT broke the pinned export bits. RAM expected four retained channels and observed zero. MOVE_TIE broke the half-word comparison. OMIT_MIN_NORMAL admitted AE029-half-0-2. The catalogue equality check also rejected an earlier 821-entry build against the expanded file. The final run checked the frozen 823 entries.

## Scratch verification and limits

[Measured] From plugins-home, `tools/xtask/target/debug/xtask joins docs` with and without the scratch joins directory returned identical 787-line reports, SHA-256 `7a6f07b83babdb5c8b10a89856039f7b48f1940ceda569da0f204e5a29872302`. The only changed field in each complete study is acceptance for the named row. The [FilmCraft](gates-filmcraft.tsv) and [EffectCraft](gates-effectcraft.tsv) manifests each name CV26 and CV27 for four gates.

Each `joins docs --gates <study> <scratch joins>` exited 1 with both reviews absent. The only diagnostics were the two missing files on each gate. Each exited 0 after both scratch files received exactly the two matching accept lines for the hashes above. Both stand-ins were removed. `xtask seams <scratch joins> ..` printed `seams 780 verified`. The real reviews remain outstanding.

**Unverified.** No host, guest module, runner, cache implementation, GPU, MOV codec, EXR file writer, installed build or reopened project ran. The model measures arithmetic and fault discrimination. It cannot establish delivery, real cache admission or destination custody. Keep [RN2](../RN2-runner-contract.md#one-record-and-eight-decisions) and [RN2r](../RN2r-review.md#L56) controls open. No credit for unlisted tiers, forced timing that cannot be reproduced, general edit adjacency, narrower bands, arbitrary content triggers, errors always under the stated margins, other colour domains, wide effects or dirt. No external research.
