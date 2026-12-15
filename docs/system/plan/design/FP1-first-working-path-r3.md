# FP1-r3 · First working path · 15 December 2026
Design only. D04 r2 governs. V07 (V) overrides examples. X = unaccepted D04 r4 candidate, G = PK-GUIDE,
T = PK-FIRST r2, L = PK-REL r2, H = PK-CHAIN-GLOW, R = R04d. FP1 24418803ccf476f3, RV-FP1 0211281998dac981.
No installed proof or release credit. R04c uses 058cceed680aedff.
## One walk across successive gates
A proves one fresh private Try on an existing eligible raster per editor. Use one bounded host-only
CPU invocation and one preview recipient. Keep every other result consumer closed.
Qualify the private-preview fence before running. Keep the native P0 sequence and the EC.G, FC.G and PC.G
prerequisites in release order, including EC.G's exit inventory before private use. Open only the qualified
preview recipient in A. Each other supported route opens at its own gate.
Use one fixed partition and no reusable Glow result cache. Guard any native upstream lookup actually used.
B is independent design. C first permits one explicitly qualified in-session Apply, then permits durability
and release at their own gates. Before Apply, compare eligibility at the native action boundary and serialize
the compare with the swap, history and cache publication. Refuse an intervening history restore. Until
carrier and writer proof, isolate EC/FC placements from save, autosave, copy and other recipients.
PC compares post-mask alpha and verifies native scratch readback before preview or adoption. File reopen
is a separate durability check. Expose the exact registered finish before use. Offer it only under the
approved policy and generated recipe opt-in. Confirm the named finish once per placement before Apply
for this walk, subject to owner decisions. Apply adds one undo step; Cancel or refusal adds none.

1. **A** Run `craft-ext new glow --id <owned-id>`. Keep entry glow, generated Craft.toml without colour key
   and the pinned harness. G:25–32.
2. **A** Edit only src/lib.rs. Check independent edge words, pack locally and record the digest.
   Drop the identical package into each editor, initially Off. G:34–54,167–185.
3. **A** Inspect ID, digest, version, control, operations, costs and access. Select a plain EC raster,
   FC SDR clip or PC RGB U8 Background with a dark stroke. G:93–112.
4. **A** Enable this digest separately per editor even in development. No file, network, edit or conversion
   grant. Denial precedes pixel access. X:153–158.
5. **A** Choose Try Glow. Read the offer or named repair. Exercise Cancel as a separate exit: it clears
   the private picture and adds no undo step.
6. **C** After in-session qualification, start a fresh Try. On its successful path confirm the named finish
   once for the placement and Apply once. Undo once and redo.
7. **C** At durability qualification, save and reopen an isolated copy. Recover EC/FC build and strength
   or PC bake and locks. Open normal durable writes only after this check and the route's other gates pass.
8. **C** Disable the build and reopen. EC/FC go inert until exact reapproval. PC pixels remain.
9. **C** Change threshold .8 to .9, test .85 and approve separately. Migrate only reviewed live placements.
   Undo restores data alone. Restart PC from originals. G:188–257.
AU2 before P6 (G:263–278). Give a fresh author only steps 1–5. Record guesses, actions, repairs and tests.
R04d-m5-simplicity.md:7–25 rubric gives 19 concepts, 17 bundling port and extent. Setup 3, edit/preview 11,
test 2, enable 1, package 2. Broad 20/18 is a comparator only. Neither count measures usability.
## A · One author file
```rust
use craft_plugin::prelude::*;
#[derive(Inputs)]
struct Glow {
    #[param(default = 1.0, range = 0.0..=1.0)]
    strength: f32,
}
fn glow(source: Image, p: &Glow) -> Result<Image> {
    let bright = source.bright(white(0.8));
    Ok(source.light(bright.blur(Px(24.0)), p.strength, Halo))
}
craft_plugin::plugin! {
    effect "glow" => glow;
}
```
13 nonblank, nine generated, four authored lines (attribute, field, bright, return), one control.
The first Glow uses one Inputs derive and saves dimensionless strength [0,1], default 1. Sigma is
fixed at 24 stored px in the recipe. Crop Halo at the frozen frame, fill exterior clear, use the
full denominator and preserve hidden native words after validation. Zero strength is exact identity.
For every strength greater than zero, add strength times the spread RGB to the source RGB. Compute Halo
coverage as source alpha plus (1 − source alpha) times spread alpha, independent of positive strength.
Keep saved-sigma Glow as a second rung in D28 with its own schema. Never reinterpret either saved
value as the other. Keep the closed recipe and no silent fallback; carry other signed duties in their phases.
B7 countersigned by both leads (by 09:34 UTC).
Use distinct schema IDs. Packaging rejects dynamic bodies. Result builds a closed recipe, with host failures.
At a clear neighbour with spread (.4,.4,.4,.5), strengths 0, .5 and 1 give clear, (.2,.2,.2,.5) and full spread.
Explain the alpha jump in details. D41-host-operations.md:83,93,101–102.
## A · Six shared guarantees, one veto each
1. **Kit validates** fixed ID, entry, strength, ports, operations, versions and finishes. Refuse unknowns
   before access or identical bytes can diverge. Host kernels only. X:34–57,219–236.
2. **Editor freezes** target, Try occurrence, time, value, expected decode, generation, demand, recipient
   and approval epoch to prevent clip substitution. Reinstall starts Off. X:153–161.
3. **Editor binds** cut, grid, profile and return or refuses by name. Exact rejects integer routes.
   Linear .5 otherwise risks code 128 instead of sRGB 188. V:14–27.
4. **Kit admits** one worker and one request in flight. Bound full parent, halo, scratch, transfers,
   checks, every lane read including repeated taps and peak bytes before decode even for tiny views.
   Refuse with need and limit. D04:107–140.
5. **Kit checks** private finite associated linear Rec.709 D65 binary32, layout, alpha, each demanded
   interior once and registered scratch store/reload. Partial frames can look complete. X:464–470.
6. **Guard use.** Editor compares expected parents against actual production and checks live rights, target,
   demand and binding before native lookup, submission and each transfer. Only private leases cross waits.
   Serialize single-use handoff with invalidation. Revoke beats Cancel beats Stale. Fence now, clear views,
   stop dependent output and drain before retirement. Probe every closed exit for zero handoffs.
   In C undo/redo to identical pixels must kill pending Apply. X:161–174 amended by R:53–59.
AM1:142–149,161–165,177–195. Freeze crop, origin, phase, transform and positive PAR. Area before straight
Y≥.8 at positive alpha. S5 once on associated RGBA before finish where admitted. Compare independent golden
words at full and half with 2:1 PAR. Show verdict, action, target/crop and binding with expandable details.
T:210–232 estimates full/half sweeps EC/PC 7/8, FC 5/6 before mask or staging. Sigma/reach 24/72 → 12/36 px.
FC UHD 3840×2160×16 = 132,710,400 B before half output 33,177,600 B. Sweeps cannot bound work.
## Native changes by editor owner
Observed seams below use repo-relative paths under crates/ at the named pin. Rows are proposed work units.
Rollback first fences new requests, drains leases and discards private state. Retain originals and isolate
new saves. Re-enable native-only behavior on clean documents. Never send an affected file through a blind reader.
### EC · plugins-effectcraft 212e73e0a0af
E1 render/src/pipeline.rs:795–806 rebases after :1464–1505,1646–1670 build input. See render/src/layers.rs:780–792.
E2 project/src/settings.rs:235–269, render/src/color.rs:46–64, render/src/pipeline.rs:948–967, raster/src/lib.rs:45–53.
For A use a plain raster layer. Freeze its declared source rectangle and grid independently of
native buffer padding, effect controls, ROI and ink. Bind the input at the Glow slot before padding.
At unit scale place an opaque white impulse on the boundary of a smaller offset raster in a larger comp.
With strength 1, probe the adjacent clear in-frame pixel and the first outside coordinate before EC255:
require positive float Halo alpha inside and clear outside under the declared crop. Repeat with a wider
padded backing buffer and require identical crop and in-frame words. Require a full declared parent or
refuse. Qualify adjustment separately using comp-below, with an ROI-edge twin.
At the Glow slot require approved unmanaged Bpc8 with linearize and blend off, effective Gamma 2.2
and the registered sRGB D65 pair. A 2.2-to-2.4 change stales a queued result; fresh 2.4 refuses.
A stored 2.3 with unchanged effective 2.2 may retain eligibility. Observe encoded associated EC255
immediately on the next read; 0.4995 at its encoded finish becomes 127/255, below 0.499. Count one
finish and zero legacy effect-quantizer or GPU-effect calls at this slot. Native compositing is separate.
Show effective and differing stored Gamma. Decode unassociated and reassociate. Round alpha first and cap RGB.
Detach E1/E2 and compare native stack words, offsets and dispatch.
C E3 engine/src/cmd/effect.rs:273–300,932–945 and engine/src/history.rs:4–12. Bind group occurrence, build
and strength in one snapshot. After carrier proof duplicate two builds sharing ID/version, edit one and check
pins and values after undo, redo and reopen. Disable inserts and retain inert groups.
C E4 export/src/encode.rs:424–425 → export/src/pipeline.rs:1006–1024 → export/src/out.rs:26.
Native open can truncate and cleanup can unlink. Stage privately. Check seeded bytes after open, partial writes
and Cancel. Only commit exposes one complete movie. Hold affected writer on failure. Separately regress clean
native skip, overflow and bytes at P0.
### FC · plugins-filmcraft 9a5b06ca4b9f
F1 render/src/lib.rs:615–681,714–778 and frame/src/lib.rs:128–137 (informational PTS).
F2 color/src/spaces.rs:415–424, render/src/image.rs:1 and render/src/mask.rs:189–201.
At both fetch branches require the full non-proxy CPU plane and its verified source, observed PTS and
indexed occurrence before canonical area reduction and before Motion placement. Hold interpolation
until each contributing decode is independently bound and checked. Run the half checker through the region-eligible arm and separately through the general fetch arm.
In each, require a checked private Try result, a full-scale adapter request, original plane dimensions
and alternating canonical parent words, then .5 after area reduction and no bloom. Reject an already
reduced checker. In each arm inject an equal-size plane with the same PTS and a different indexed
occurrence or producer and require refusal before any result handoff.
Use exact associated float for admitted plain SDR 709. On a bound return check .5 before display and
refuse wide/HDR before running. Hold partial effect masks for A. When admitted, a k=.5, unequal
endpoint fixture must return source+.5(effect−source), not source+.25(effect−source).
Detach and verify native scaled requests, plain fast path and masked paint.
C F3 project/src/effect.rs:1–5,30–39,130–145,224–225, project/src/track.rs:234–236 and render/src/lib.rs:673.
Bind per-clip occurrence and build beside native scalars. Missing builds block even plain fast paths.
After typed carrier proof edit/save in an older sibling and reopen in the intended reader. Require exact pin
and value or keep writing closed. Disable placements and retain inert records.

### PC · plugins-photocraft f488dbacd4bb
P1 engine-core/src/cmd/color_cmds.rs:442–453,508–523,976–989,2052–2058 and
engine-core/src/cmd/adjust_cmds/replace_color_range.rs:111–116. Add a strict sibling to native fallback.
Resolve built-in sRGB directly when an untagged RGB U8 document selects it; resolve embedded bytes
when a tag is present. Bind source, resolved digest, format, finish recipe and ordinary revision.
A present invalid/mismatched tag, broken working lookup or unqualified profile refuses by name.
An external working profile cannot cause an implicit file open. Gray remains unsupported.
P2 plugins/src/apply.rs:12–16,194–217,224–236, doc/src/lib.rs:1200–1211 and
engine-core/src/cmd/extra_cmds.rs:109–114,141–144. Use qualified sRGB RGB U8 canvas only. Decode straight,
associate, then divide, encode and PC255 clip/round without dither. Refuse pixels/full lock and partial
selections. Verify locked alpha again on reload. Never remix stored channels.
C P3 engine-core/src/session/execute.rs:334–340,371–374,409–433. Guard before `before_action_edit`.
For durability use engine-core/src/cmd/file_cmds/save.rs:315–326 and file_cmds/paths.rs:41–46.
Drop scratch on Cancel. Remove the strict sibling and check native preferences. Disable Apply and use
Undo or original to recover a bake.

## One guide fixture FP1-G · G:145–185, H:26–41, A13-m2b-pc-default.md:19–40 corrected by V
LIMITS.md L-046:113, O-012:203. A checks scratch and handoff. C adds Apply, then separately save/reopen.
No warm transfer exists here. That conditional test belongs only to a future reuse proposal.
In A, use otherwise identical tagged and untagged sRGB twins. Pause each original Try before its private
handoff, change only working RGB to Adobe RGB and release. The tagged Try hands off exactly once. The
untagged Try returns STALE with no handoff, and a fresh Try names the unqualified profile.
In C, repeat with a paused qualified queued Apply before the native action boundary. The tagged Apply
adopts its checked raster exactly once. The untagged Apply returns STALE with zero writes and no history
change. In a seam test change the embedded digest with ordinary revision fixed and require STALE. On
a fresh Try, a malformed tag and a bad working lookup each refuse before pixel access.

Compare all post-mask float alpha against input under transparency lock before any scratch store,
without repair. Inject 0 → .001 at full coverage; refuse before store although both U8 codes would
be zero. At full coverage also refuse quarter-alpha blue over locked hidden red (255,0,0,0).
Test the pre-store guard in both Try and qualified Apply. Pause a separate valid queued Apply before
the action hook and invalidate it; assert zero hook calls, writes, damage/cache changes, dirty or
undo changes. A successful factory Background Apply changes the expected RGB, keeps every alpha
code 255 and both locks, creates one undo step and, when saving qualifies, reopens with those same
layer bytes, dimensions and locks. Reuse the native atomic file write for qualified saves.

Use an unlocked 161×161 clear RGB U8 raster with opaque unit white at (80,80), hidden red 200 at
(100,80), strength 1 and no mask. Require positive pre-finish tail alpha 0x394dc64e and stored
native RGBA (200,0,0,0) at (100,80); read both native layer words and canonical clear on scratch
reload. Repeat through file reopen in the qualified durable route. Separately inject native alpha
code 1 with an effect result of canonical clear at the finish and require native black. Refuse
nonblack associated input at alpha zero before an identity or mask shortcut.
V08-a15-countersign.md:31–40. Binary32 expf, left fold −72…72 gives D=60.00752258300781.
Rounded x20 × y0 gives .00019624197739176452 or .05004 code. Independent D28-O1 remains open.

## Removed from the base and review disposition
The opening gates govern all rows. Keep release order. No reusable result path, sample setup or mode choice.
R04c-contract-r3-review.md:406–421 items c1–5 and R:53–70 items d1–3 split by obligation below.

|Bucket|Review items and owner destination|
|---|---|
|A|c1/d1 kit maps capture F1 → declare B1 → resolve B2 → admit B3 → run B5/R1 → check R2 → publish H2/E1–2. B4 before lending, no Glow result insertion. Keep X:153–174 reasons with MissingEntry at capture, MissingInput at resolve, later grant loss Revoked. No historical exception.|
|A|c2/c3/d2/d3 six guarantees, E1–2/F1–2/P1–2, host-only Result, goldens, estimates, exact dev approval and FP1-G preview only. X:69–81 applies. Fence all other recipients first. Regrant never revives work.|
|B|c1/d1 kit optional metadata branch after capture, declare metadata scope → resolve → admit → lookup → checked dispatch/run/check → guarded private handoff → final B1–5. Repeat within shared bounds. No free probes. Child F2 intersects rights, Job H3 checks review generation, armed miss requires new F1. Refuse unregistered Fit mappings.|
|B|c3/d2/d3 leads reconcile D40/R40, D47, D42/R42, D19 r3/r4, D13b r3. Add validity and offer rows to 14 duties. Separate 7 guest/16 native fields, canonical absent messages for native, authority outside digest. Correct X:306,319,321 and separate procedure from F6/F7. No saved production reuse until K-16 and new vote.|
|B|c4/d3 D44/R44 audit 13–47 possible of 406, no multiplier, seven named PC routes pending evidence of eighth. Rejoin 30-gap reversal to statuses. Missing ancestry always holds route. No coverage credit. Reconcile V06 and co-lead signatures, rehash and replay graph.|
|C|c5/d1 native P0 gates supported routes under owner authority. E4 sentinel per file retains native skip/overflow. First kit export P5 only. Apply guard 6 to every retry, flush staged set and COUT v2 receipt, switch one root, persist directory, recover or refuse. No kit skip/overflow or existing sequence destination. Race cancel/revoke both orders and regrant.|
|C|c3/c5/d2 L:289–324 P1 EC signed X1a separate rung-2 Wasmtime interpreter containment proof, no speed credit. D11 interim in-process proposal subject to OD-5, isolation and signing. P2 FC X14 catalogue, guest negatives, unlike-host vectors before wire freeze. Measure cold/warm peaks and tails per PK-PERF-final.md:121–161.|
|C|d2 E3/F3 P3 reader first. No protected references or raised floor through P6. Require floor at first future protected write. P4 PC bake (row P3) after Q, qualify depths separately. No smart filter. Hold PSD, selection, nested display and H2 scope for owner. Veto intervening undo/redo even unrelated.|
|C|c5/d2 P5 K-11 CPU centre and EC control before FC software H.264. Test wrong plane inside pipe.frame before prepare. Hold affected generic, CLI/MCP, GPU and browser paths by name. Fresh only through P6. P6 joins writers, AU2, rollback, retention, signing, scope and loss decisions. L:325–369 amended by R:46–49 and A15-astra-ballot.md:35–40,59–63.|
|B|c1/d2 optional branches below. Keep X:337–362 ChangeTicket and Outcome completeness for P8, scoped original witnesses plus current whole-head swap, no computed reads, exact captured base and Result head on joins. Durable Result proof future only. No direct document verbs in Glow.|
|B|Temporal echo P7 requires clock and reach. Clip rename P8 requires atomic undo. Matte needs immutable model and grant. P9 audio needs silence and rearm. P7 GPU needs budgets and fences. Reopen on undetected input changes or unordered use. No freeze before P2 wire, P3 reader or respective approved writes.|

## V07 co-lead vote · V:14–28
Countersign all 16 with the opening gates. 1–5 bind source, digest, format, recipe and revision at every
enabled transfer. Resolve strictly. Check locked alpha before store and on reload. Preserve hidden words.
6–10 reserve explicit absent-target sample and duplicate-before-convert advice for later. Show position lock,
four lines and details. Use A15:29 only for matching offers. Built-in sRGB only.
11–15 show effective Gamma, reject unmatched 2.4, fetch full FC input, estimate costs, grant no file rights,
use one rubric and no colour key. Owner decides confirmation frequency beyond this walk.
16 run FP1-G at P1 EC F4, P2 FC X14/F4, P4 PC F4/F9 and P5 actual-use F7 before P6.
## A15-astra-ballot.md · 86 rows · A 30, B 21, C 35
Mixed rows count once at their first concrete obligation. B7 above replaces SURFACE Glow (97) carry text.
Historical hash reversal corrected in V08:5–7. M1 0add235ab0e9fe4d, M2 189b630a14733a8a.
Original d22f8cff59086ce1 differs from repo b438082bfb43b162 only at line 10. Keep all owner holds.

|Ballot lines|Move|First obligation|
|---|---|---|
|40, 46, 72|C → A|Reject wrong FC plane and PC partial selection. Verify EC next Bpc8 read. Encoder, selection parity and 16-bit proof stay later.|
|65|B → A|Charge Glow taps. PR051 remains B.|
|58|A → C|Require two splits and worker counts before variable scheduling. A retains fixed-grid deterministic golden.|
|75|B → C|Invalidate on effective restore before first Apply. Keep no-op navigation valid. General P8 work stays B.|

|Bucket|All ballot lines|
|---|---|
|A (30)|14, 27–34, 40–42, 46, 53, 59, 61, 63, 65, 69, 72–73, 85, 87–91, 96–97, 99|
|B (21)|16, 18, 24–26, 56, 64, 67, 71, 74, 76–82, 84, 92–93, 98|
|C (35)|15, 17, 19–23, 35–39, 43–45, 47–52, 54–55, 57–58, 60, 62, 66, 68, 70, 75, 83, 86, 94–95|

|RV-FP1 item|FP1-r2 lines|Disposition|
|---|---|---|
|B1|6–32, 70–84, 173–187|applied|
|B2|90–103|applied|
|B3|112–123|applied|
|B4|130–135, 146–153|applied|
|B5|136–143, 155–162|applied|
|B6|164–171|applied|
|B7|39–62, 200|applied|
|N1|104–106|applied|
|N2|107–110, 184|applied|
|N3|124–127|applied|
|N4|19–35|applied|
|N5|201–202|applied|


## Revision 3 (lead, integration only)

The lead applied the six exact residuals of RV2-FP1 (sha256 `800e2d04c5a7e486…`) literally, at r2 lines 7–8, 27–29,
56, 94–96, 116–119 (from "On a half") and 148–153. No other text changed. Astra countersigns or objects in the
co-lead vote.
