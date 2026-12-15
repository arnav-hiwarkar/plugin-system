# PK-GLOW-ORACLE-SPEC-r2 · Independent Glow expectations

15 December 2026 · PK-GLOW-ORACLE-SPEC-r2 · GPT-6.3 Astra Medium · Mac · design
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · kit 7c9c70be34e1 · SHA-256 receipts below.
source reading and arithmetic only; nothing built or run. Every example and trial is unverified by execution.

Propose a frozen data set produced by independent QA for D28-O1. Compare every word before finish.
A Test pass covers the sealed recipe on the fixed executor. Only an installed trial can qualify a reader.
Bucket A only per V10:3–6,38–45 and V09:3–10,52–57. VB1 f14a336 applies to first-raster use.
The optional B05 challenge borrows the math without adding GPU or split execution to A.

## Changes against r1

| RV item | r1 | r2 |
|---|---|---|
| EC255 | :104–106 used direct division | Require reciprocal expansion at storage and reject the adjacent word for 127 and 125. |
| Bright | IF and neutral controls admitted max RGB | Add IF-R and IF-G to K10c and every twin Test. Compare full planes. |
| Twins | K11 left exclusion timing implicit | Reserve Y before attempts, check each candidate before Test, condition limited credit on vote and hold strict twins. |

## Normative arithmetic

D = plugins-home/docs/system/plan/design. R = D/D04-contract-r5c-candidate.md:26–31,74–82.
F = D/FP1-first-working-path-r3.md:57–68,86–89. C = D/CP1-copy-map-and-gate-r3.md:141–165.
Numbers below are formula constants or arithmetic predictions. Hex words are binary32, RGBA order.

Freeze full parent, crop, signed origin, phase, transform, positive PAR, demand, strength and finish.
Admit before bypass. Reject bad layout, nonfinite values, alpha outside [0,1] or nonblack canonical clear.
Keep native hidden bytes separately. Work in linear associated Rec.709 D65. Use complete original input.
Use f = nearest-even binary32 on literals and every operation including exp, with gradual underflow.
No fusion, reciprocal multiply or reassociation. Reject nonfinite intermediates. Start each fold at +0.
Normalize computed signed zeros at boundaries. Blacken computed zero coverage at logical outputs.

1. Full uses the original grid. Even half folds TL, TR, BL, BR per component after multiplying each by .25.
   No odd half. At strength zero skip bright, X, Y and light. Preserve equal-grid original words or return
   the validated reduction at half. Still validate all output. Never copy full native pixels across grids.
2. Otherwise at positive a divide p by a. Fold products with (.2126,.7152,.0722) in RGB order.
   Keep original associated RGBA at Y ≥ 3f4ccccd, else clear. Clear input stays clear.
3. For each axis z = f(f(eval/full) × 24), r = ceil(3z). Convert exact integer squares to f.
   w[i] = exp(−f(i²)/((2z)z)), Dsum = fold(w), q[i] = w[i]/Dsum. Require z,Dsum > 0.
   Fold q[i] × sample[i] per lane from −r through +r including exterior clear. No PAR scaling.
   X then Y. Check H.a against [0,fold(q)] and raw V.a against [0,fold(q × fold(q))].
   Keep raw H. Clamp only completed blur alpha above one. Preserve overwhite RGB.
4. Let b be logical blur. Emit p + strength × b.rgb and a + (1 − a) × b.a. Crop to frozen frame.
   Every positive strength uses the same coverage. No internal RGB clipping or partial mask in A.
   Check every evaluation interior exactly once against the frozen layout, including edges and final strip.
   Reject a duplicated penultimate interior even on flat input. One worker, one in flight, one fixed partition.

| Grid | sigma / radius in evaluation px | taps (count) | Dsum | Hmax | Vmax | opaque logical alpha |
|---|---|---|---|---|---|---|
| full | 24 / 72 | 145 | 427007b4 | 3f800001 | 3f800002 | 3f800000 |
| even half | 12 / 36 | 73 | 41f01262 | 3f800001 | 3f800001 | 3f800000 |

## Paper vectors · all unexecuted

Use local zero-based coordinates. Unless varied, full 161² on clear, unit strength, identity transform,
zero origin and phase, square pixels. White is RGBA one. Z = 00000000, U = 3f800000, L = 3f000000.
A scalar in the result column repeats across all four lanes. Fixture dimensions and probes are inputs.
Compare entire planes. These sentinels let a reviewer reject a bad generator before accepting any root.
Use the same fixed whole-grid partition for CLI and CPU controls. Repeat impulse demands at PAR 2:1.
R:74–82,95–100, F:61–68,100–110,122–130,165–181, C:160–165 supply the rules and signed anchors.

| ID and input | Derivation and expected words before finish | Reject |
|---|---|---|
| ZF · full, strength 0, white (80,80), neighbour (L,Z,Z,U) | No kernels. Center U, neighbour (L,Z,Z,U), every other pixel Z. Repeat with invalid (L,Z,Z,Z) and refuse before bypass. | Bypassing validation or spreading alpha at zero |
| ZH · 162², white (80,80), half, strength 0 | One white and three clear quarter terms give 3e800000 in all lanes at (40,40) on 81², Z elsewhere. | Original plane or one selected texel |
| CH · aligned 8² alternating opaque white and black, upper left white, origin (−2,4), PAR 2:1, half | Two white quarters and four opaque quarters give (L,L,L,U) everywhere on 4². Bright Z. Output (L,L,L,U). Verify alternating parent on both FC fetch arms. | Threshold before reduction or flat proxy |
| T · opaque neutral 3f4ccccd at (80,80), then L instead | At equality keep input. At (81,80) RGB 3968c1a0 each, alpha 39917904. L fails bright, neighbour Z and center (L,L,L,U). | Strict greater or altered cutoff |
| IF · white (79,80), viewport [80,81)² | Single X contribution q[1], then q[0] product gives 39917904 at (80,80). Repeat at strength L for RGB 39117904, alpha 39917904. | Viewport crop or scaling alpha |
| IH · ZH at strength 1 | Straight white passes. Center blur 39918c67 each. At (40,40) RGB 3e802463 each, alpha 3e801b4a. At (77,40) Z. | Full sigma at half or treating .25 associated as straight |
| W · fill full frame white | At (80,80) raw H 3f800001, raw V 3f800002, logical blur RGB 3f800002 alpha U. Light adds one giving RGB 40000001 alpha U. | One-ULP ceiling or RGB clamp |
| S · only y=0 white | At (80,72) f(39421e94 × 3f800001) = 39421e96 each. At (80,73) Z. | Early H clamp gives 39421e94 |
| P · white (80,80), PC hidden (200,0,0,0) at (100,80) | Hidden input decodes Z. f(q[20] × q[0]) gives 394dc64e each at hidden site. Alpha ×255 ≈ .05004 code, rounds to 0. Native c8 00 00 00, reload Z. | Reading pre-finish or discarding hidden data |
| B05 · 147² white only at (73,73) | At (145,73) and (73,145) expect 364f08e8 each, one pixel farther Z. Inject alpha 364f08e9 at either tail before comparison. Refuse with zero handoffs. | Identical U8 zero alpha conceals one ULP |

### Chromatic IF audit

R:74–78. Repeat IF at unit gain with the indicated opaque source at (79,80). Compare full planes.
Source RGB equals straight RGB. Products fold from Z, then red, then RG, then RG+B.
At clear (80,80), X uses q[−1] = 3c8865d4 and Y uses q[0] = 3c888427.
Raw Y equals logical blur and pre-finish there. All words below are arithmetic.

| Arm | Source RGBA | Weighted RGB | RG and final luma | Bright at source | X at probe | Y and light at probe |
|---|---|---|---|---|---|---|
| IF-R | U L Z U | 3e59b3d0 3eb71759 Z | 3f11f8a0 | Z Z Z Z | Z Z Z Z | Z Z Z Z |
| IF-G | L U Z U | 3dd9b3d0 3f371759 Z | 3f524dd3 | L U Z U | 3c0865d4 3c8865d4 Z 3c8865d4 | 39117904 39917904 Z 39917904 |

Max RGB gives U on both, above 3f4ccccd. It wrongly retains U L Z U on IF-R, yielding X
3c8865d4 3c0865d4 Z 3c8865d4 and light 39917904 39117904 Z 39917904. It agrees on IF-G
alone but fails the pair. Mean RGB gives L on both and misses IF-G. Swapping R/G weights flips both.

### Arithmetic audit

RN below means rounding a positive integer ratio to nearest integer, ties even.
Full and half Dsum significands are 15730612 and 15733346. Thus q[0] significands are
RN(2^47 / significand) = 8946727 and 8945172, in units 2^-29 and 2^-28 respectively.
IH gives RN(8945172² / 2^23) = 9538663 in units 2^-35 after the .25 reduction.
Adding to .25 in units 2^-25 adds RN(9538663 / 1024) for RGB and RN(.75 × 9538663 / 1024) for alpha.

T products in units 2^-26, 2^-24, 2^-28 are 11413875, 9599252, 15504832.
RN(11413875/4 + 9599252) + 15504832/16 = 13421773 units 2^-24, exactly the threshold.
For IF and T, exp of rounded −1/1152 rounds to 16762659 units 2^-24
(the decrement is about 14557.24 units by the alternating series through the cubic).
q[1] significand RN(16762659 × 2^23 / 15730612) = 8938964.
T red after X has RN(8938964 × 13421773 / 2^23) = 14302343 units 2^-30.
Multiply this significand or IF's 8938964 by 8946727 and divide by 2^23, then RN.
The results are e8c1a0 in units 2^-36 and 917904 in units 2^-35 respectively.

B05 follows directly from R:78's q[−72] = c21e94 significand in units 2^-36 and symmetry.
RN(0xc21e94 × 8946727 / 2^23) = RN(13568231.92946…) = 0xcf08e8 units 2^-42.
The mutant differs by 2^-42. Both alphas times 255 are below .001 code. A zero-code test accepts both.
Repeat unsplit, split before x74 and separately before y74 only in the later qualified split trial.

## Three finishes and the actual reader

R:37,58–63,87–100,242. F:95–110,122–130,138–148,157–181. C:58,73,87,141–150.
Require exact, EC255, PC255 in that order on the common reference. A legal ordered subset can pass static
validation. An exact-only package cannot bind integer. Bind one declared, registered and approved finish per Try.
Use 0 ULP at canonical stages, pre-finish, registered decoded read and exact FC. Compare native storage bitwise.
Only qualified U8 display permits ≤1 code per channel against the registered mapping. Geometry is exact.
Do not compare a lossy reload to the pre-finish plane. Compare each to its own independent expected plane.

* FC exact. Plain associated SDR 709 before Motion. Store the checked float plane itself. IF retains
  39917904 throughout the probe, W retains overwhite and CH retains L RGB before display. A qualified
  opaque sRGB8 mapping of CH gives 188 per colour, so 128 fails. Require both real full-parent arms.
* EC255. Plain unmanaged Bpc8 sRGB D65 effective gamma 2.2, both switches off. Divide associated encoded
  RGB by positive alpha, decode and reassociate. At changed return divide linear RGB by positive alpha,
  encode sRGB, reassociate, clip and round half up without dither, alpha first. Cap RGB codes to alpha.
  Store associated encoded f32 fractions of 255. Decode those stored fractions on reload. IF at the
  clear neighbour gives RGBA Z after finish, W center U. An opaque encoded neutral .4995 at finish
  gives code 127 (3efeff00) each RGB, alpha U. Next encoded .499 threshold fails. Check before padding,
  repeat IF with the white on the smaller layer edge, adjacent inside positive and outside clear.
  Wider comp padding changes nothing. Count one named finish and zero legacy quantizer calls.
* PC255. Full square-pixel built-in sRGB RGB8. Decode straight U8 then associate. Before any store compare
  locked float alpha exactly across the frame. Even 0→.001 or IF's tiny tail over locked clear refuses.
  Divide at positive alpha, saturate straight, encode sRGB. Quantize saturated fractions including linear
  alpha with floor(f(f(v × 255) + .5)), no dither. Store straight bytes. On unlocked colour also check
  distance to unrounded code ≤ .5 + 2^-16 codes on quantized channels. Preserve original hidden RGB
  for native zero→zero. Inject clear over (200,0,0,1) and require 00 00 00 00. W gives ff ff ff ff.
  For a changed straight white at alpha .5 the finish seam gives ff ff ff 80. EC associated codes
  would be 80 80 80 80. Check locked alpha again against input on reload and decode actual scratch.
  P's red must survive even though the canonical reader sees Z.

Preserve unchanged equal-grid native words. No half PC offer. Pin each registered transfer and display
mapping including rounding, zero policy and operation order before generating route-specific roots.
The signed excerpts name sRGB and sample codes but do not specify every power evaluation or display chain.
Hold unpinned route vectors. Never infer transfer tables from editor outputs or loosen the float tolerance.

### EC255 storage audit

R:60 and plugins-effectcraft/crates/raster/src/lib.rs:38–51,63–66. At this native expansion only,
use inv = f(1/255) = 3b808081 and store f(f(code) × inv). Never replace a canonical kernel division
with reciprocal multiplication. Compare stored words exactly before decoding at the first reader.

| Arithmetic at opaque finish | Input | ×255 | +.5 | floor as f | stored | reject f(code/255) |
|---|---|---|---|---|---|---|
| Alpha first | 3f800000 | 437f0000 | 437f8000 | 437f0000 | 3f800000 | same |
| Encoded .4995 per RGB | 3effbe77 | 42febeb9 | 42ffbeb9 | 42fe0000 | 3efeff00 | 3efefeff |

Both code 127 expansions fall below encoded .499 (3eff7cee), giving zero on that next threshold test.
Only the word check distinguishes them. This probe is separate from canonical bright at .8.
Also require M:787 E05 alpha code 125 (42fa0000) × inv → 3efafafc, rejecting division 3efafafb.

## Ownership, reproducibility and use

Proposal for the leads. Independent QA owns the D28-O1 specification, isolated external generator,
fixture inputs, comparison reference and read-only expected data. A second reviewer independently recomputes
anchors and checks the full regeneration before both leads pin a revision. Kit owns the executor and Test.
Adapter owners supply native observations. No shared source, build, dependencies on kit/editor libraries,
generated bindings, math tables, compiler outputs, shaders, caches or linked oracle in production.
Use separate checkout, toolchain and job with only signed text and declarative inputs. Represent finite
values as integer ratios, round after each operation and bracket exp by increasing precision until both
bounds round identically, treating exp(0) exactly. Recompute every weight. Signed anchors check the result.
Never use measured CPU/GPU output as truth. Export data only. QA independently checks the observation stream
and challenges the kit comparator with missing, reordered, duplicate, one-bit and wrong-grid records.

Proposed pin format. Use SHA-256 over exact file bytes. Freeze a manifest of unique relative ASCII paths
sorted by byte value, lowercase hex digest, space, decimal byte count, space, path, LF per record.
Forbid whitespace in paths, aliases and extra files. Hash the manifest itself, keeping its approved root
outside the bundle in the reviewed harness pin. Include generator source and environment digests, contract
and votes, operation versions and recipe/schema, fixture and mapping revisions, crop, transform, PAR, phase,
partition, stage dimensions, strength bits, finish, input and expected files. Use fixed-order UTF-8 metadata
with LF, integers and hex words, no locale floats. Record route omissions and expected refusals explicitly.
Plane files use tight top-down rows, x fastest, RGBA, little-endian binary32 words or literal U8 channels.
Keep native stride and orientation in metadata. Verify view and layout before stripping padding.
Include full parent, reduced source, bright, raw X/Y, logical blur, light, native, reload and mapped cuts
where applicable. Zero bypass omits the four kernels explicitly. Keep q vectors and bounds as audit data.
Internal cuts can be diagnostic in a separate instrumented trial. No extra production plane is required.
A 161² RGBA32F plane costs 161 × 161 × 16 = 414,736 bytes (arithmetic) per stored cut.
Stream comparisons. A hash alone cannot score display tolerance. No generated root exists yet.

Verify pinned root and leaves before use. Refuse missing, damaged, ambiguous or stale inputs. Record the
root, harness, executor and package identities separately with stage, first mismatch coordinate, expected
and actual words and counts in private QA evidence. No fixture path, oracle digest or new flag from authors.
No added guest access. Change expected data only by new reviewed pin. R:29 governs operation version changes.

## Handoff matrix

K = w5/PK-INSTALLED-KIT-STEPS/PK-INSTALLED-KIT-STEPS-final.md:16–23,112–135,163–174.
CLI = w5/PK-KIT-CLI-DESIGN/PK-KIT-CLI-DESIGN-final.md:54–67.
SDK = w5/PK-KIT-SDK-PRELUDE-DESIGN-r2/PK-KIT-SDK-PRELUDE-DESIGN-r2-final.md:175–193.
Recheck = w5/PK-R5C-RECHECK-1/PK-R5C-RECHECK-1-final.md:20–29,68–79.
M = cur/PK-INSTALLED-MERGE-r4-final.md. Use M for demands and consumers only. R/F/C govern arithmetic.

| Consumer | Required use and limits |
|---|---|
| K00, 10a–b | Freeze QA root and harness, scoped authority and instrumented cuts. Build untested bytes with fixed schema, strength slot, threshold, Halo and ordered finishes. |
| K10c direct | On accepted Test retire eligibility. Hold and parse the exact sealed candidate under project exclusion. Compare actual identity to Build and actual recipe to glow-a before executing it on ZF/ZH/CH/T/IF/IF-R/IF-G/IH/W/S. Compare all pre-finish words using the independent root. No editor finish credit. Missing executor or oracle holds. Failure or interruption before commit leaves no eligibility. Only durable success emits lowercase package SHA-256, space, schema ID, LF. |
| K10d–f indirect | Pack unchanged tested bytes with current frozen replay duty. Inspect actual ordered list and digest. Keep original Test line separately. No recovery from identical pixels or latest slot. |
| K11a–c | Run the same oracle on each independently tested A, R0, earlier Y′, A2 and rebuild R when tested. Y stays untested. Equal pixels can accompany different whole-file hashes. Compare exact original pair against immutable Off import. Y, Y′, distinct A2 or distinct R with A line stay Off with zero work. Identical rebuild proves recovery only. Missing real twin source holds. Separate fresh Match, selection, Enable and Try. Revoke/regrant kills old intent. |
| S4, M:787,797–799,821–825 | K10 feeds #8 E05, #10 F01/T01, #11 F02/B01, #12 F03, #20 P01. K11 feeds #8/#10/#11/#20. #10 needs source proof in addition to pixel parity. No separate numbered CLI row or #75 credit. #21 P02 and #23 P04 check locks. #22 P03 checks changed storage and #24 P06 checks P. |
| M:1488–1490,2299–2300 | Extend #8/#11/#20 with neutral .25,.5,.8,.81,.85,.9,.91,1 on T. A keep bits 00111111. Separate authorized .9 contrast 00000111 stays outside A. At #11 half reduce white rows 0–1 on clear 320². At x80 y36/37 require f(q[−36] × Hmax) = 39c215f3 then Z. Test actual view substitution and orientation, all pixels. |
| M:863 #35 H11/B05 | Later optional P7. Compare fresh CPU and GPU independently to B05, IF/IH and CH. Require actual GPU axes separately. A CPU substitute can pass every word. Hold bad backend. Reopen G5 only if faithful shared checks cannot enforce parity. |

Case set loaded by ID (300 distinct, count). AE029, PR031 and PC037 are workload analogues. PR071 is support.
No product coverage follows. PC255 names a finish. K09 volume tests have separate evidence.

### K11 fixture qualification before K10c

Twin = w5/PK-TWIN-FIXTURE-SOURCE-r3/PK-TWIN-FIXTURE-SOURCE-r3-final.md:37–96,119–147.
RV3 = w5/RV3-PK-TWIN-FIXTURE-SOURCE/RV3-PK-TWIN-FIXTURE-SOURCE-final.md:20–34.
Ready for a scope vote only. No package words or hashes observed.

1. Under exclusive custody across fixture roots reserve immutable sealed Y and its independent full SHA-256
   first. Verify complete controlled inventory and prior Test attempts including failures and interruptions.
   Stop on gaps, ambiguity or prior Y attempt. A clean slot proves nothing about earlier attempts.
   Never Test Y. Ordinary Pack must refuse without export. Only private QA copies Y byte for byte.
2. Before **every** fixture Test including retries of A, R0, R, Y′ and A2, hold the sealed candidate under
   that exclusion. Compare complete bytes and independent whole SHA-256 against reserved Y and every
   earlier role requiring distinction. Either equality with Y stops before invocation, even for a failed
   or interrupted retry. Refuse unreadable, inconsistent or forbidden duplicate identities. Log the check
   and attempt start before Test. Keep the same immutable object and slot throughout. A bypass attempting
   Y invalidates the reservation. Verify identity through Test, Pack, Inspect and immutable import.
   Recheck exclusion after Pack and transfer. After-the-fact comparison cannot repair an attempted Y.
3. Only after a scope vote can version-only Y earn limited cross-version credit. Require ordinary writer,
   independent Inspect and host admission through steps 1–5, same actual schema and unchanged non-version
   semantics and member bytes except necessary framing and integrity updates. Stop on drift. An ID plus
   version matcher rejects Y against A yet accepts another digest at A's version. R0 must equal A in bytes,
   hash and schema and earns recovery only. Strict same-version different-byte twins, R and historical
   Y′/A2 stay blocked pending valid carrier rules, admitted distinct specimens and producer provenance.
   Preserve separate committed passes in Y′, A, A2 order. Predecessor ZIP behavior supplies no authority.

Keep proposed M unchanged. Compare the separately retained intended full SHA-256 and schema with the
actual pair of one immutable Off import. Equality stays Off and authenticates no Test history.

## Installed boundaries

D/VB1-vote-batch-1.md:4,24,46–56 and cur/FP1C-FOUND-N4-r2-final.md:50–56 govern first use.
See cur/D40-validity-rule-r2.md:97–110, cur/PK-VAL-r2-final.md:167–190,
cur/FP1C-VAL-SOURCE-r2-final.md:39–45 and cur/FP1C-VAL-B912-r2-final.md:233–253.
Freeze independent expected parents before fetch. Match actual producer, indexed occurrence and completion.
A same-PTS or pre-reduced substitute fails even when CH matches. No affected cache lookup, join, warming,
persistence or reuse. Keep generated test expectations separate from live results. B11 still holds affected
FC forwarding. Static CLI success gives no editor authority.

At R:87–100 verify actual first read of the checked immutable storage and view. Swap only the view or
clamp W early and reject even when display matches. Guard every queue, flush, submission and present.
Pause after checked read and again after queueing. Invalidate, cancel and revoke in either order.
Revoked outranks Cancelled then Stale while pending. Fence, clear and drain readers. No rejected handoff.
Present first settles once. No history, save, export or shared publication. Budget or offer refusal stops
before execution. A successful Try earns only one private picture. All trials remain open.

## Input receipts

SHA-256 of exact bytes. D, cur and w5 use the relative roots above. Worker rules at 1ee6f19
for project context. K matches the r1 receipt. Its original digest was locally measured.
Recheck K before integration. No execution result is hashed here.

```text
.projectash/design-worker-1215.md
335546c4730634d9ef5570a7f9945d772928069b627fc29673681c2f59e0b3d0
PK-GLOW-ORACLE-SPEC-final.md
be2667ae2ad5c921070511b4ba32695abeba6d2fe89525c0a2bbe647326d3ae3
RV-PK-GLOW-ORACLE-SPEC-final.md
f2f6d27ab1bbdce90732be0ef24a0c50110755e6b4e9bb17cfd15379e3ba445d
PK-TWIN-FIXTURE-SOURCE-r3-final.md
8ef995432caee50fbbdfdba1f4be61a65e3a4ccaf189d70951c9988d54e0e38b
RV3-PK-TWIN-FIXTURE-SOURCE-final.md
cf1209e2baeed1024d861d2ae47f8c9fafb947c6cbab377fe0a86184f7939a21
PACKETS.md
0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445
cases.tsv
2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23
V09-first-path-vote.md
ebb9bb3a8b18cafc70f9fe181a61983590ad6ae38abb244865a5203b6d74a71a
V10-base-contract-vote.md
c8f8989032b019f6014f249327dc46ae46dcd3518574f481dd4ca247ac03cfb2
VB1-astra-vote.md
ebb78c5eb5dcfe18952d818e3c06921935e0886c2f39199e4d19df1bb305dba7
VB1-vote-batch-1.md
4c2790d6d32f8426ea32e6002cfb3f5a0ae77447eeb485824d32160d437c26e6
FP1-first-working-path-r3.md
c6513e29f6748a27cf38ebf62f45cdc5a3d972c52d899cad3324b64dc48058d0
CP1-copy-map-and-gate-r3.md
2b9a58b8384f88396ece9d4c1cb5167a7f09c709db61e53553eececbf9b1b7ba
D04-contract-r5c-candidate.md
e461c227e64b79f4b0228fbd3ee6253e984f3f212b08ff64746e656f57be5e77
D40-validity-rule-r2.md
684020534a2a0fb32a00ef233e15dd9a5af9d4e1c5bacc52f8b2b6188af6ad29
PK-VAL-r2-final.md
6380bd488053146ab145882c6f9cb9d1a6eded4f3f19a3f891a23e4799904a52
FP1C-VAL-SOURCE-r2-final.md
17925b6d5185b564c7253e26343cc837aed70a93ee398d671123fb689efa4b48
FP1C-FOUND-N4-r2-final.md
21e389607e8b9f8930bb83b1bde1444848164feba48afbf0edd5205f8a8793ca
FP1C-VAL-B912-r2-final.md
9772de7d8e219fb060e733080042526faa42bedf6518bc6113f9fd64fc35ef43
PK-INSTALLED-MERGE-r4-final.md
23cfa7158abf7d9e8a3a99f864e0a735e2aecb04bd58418bbe614f2b3a3a8e75
PK-KIT-CLI-DESIGN-final.md
2a10d60ec47ba0bc697d59b8d643e9142a973b4f82fda7e746cc70a4a2ecc494
PK-KIT-SDK-PRELUDE-DESIGN-r2-final.md
83185e00b958253480b24419f4304caef09d56245556a1723e0cd8e1489f47fc
PK-INSTALLED-KIT-STEPS-final.md
d957f1c66c9c8790cfad47acf98dda4514833b2e54199a7288168380554a38a4
PK-R5C-RECHECK-1-final.md
df644241dc66de8f2ea970f4f640b5f303566cbc8e28ea9fd2711d8a042014b6
```

## Vote sheet

| Decision | Choose | Alternative | Installed-only evidence |
|---|---|---|---|
| D28-O1 ownership | Independent QA freezes data, second reviewer recomputes | Shared executor as reference risks correlated errors | Real sealed recipe and first reader match every required cut |
| Parity | Exact pre-finish plus route-specific native and readback checks | Final display can hide B05 | Mutant rejected before handoff and actual mapping observed |
| Scope | Pin Test data separately from package identity, defer unregistered cuts | Reusing a pixel pass as Match confuses distinct twins | Real Off substitutions, guarded Try and retirement |
| K11 qualification | Vote on limited version-only Y separately | Hold all twins until strict specimens exist | Actual admission, attempt history and immutable substitutions |
| Release | Hold execution credit pending reviewed roots, executor, instruments and authority | Paper anchors alone leave full planes unchecked | All applicable installed checks including both FC branches |
