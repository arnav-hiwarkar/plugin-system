# FP1 · First working path · 15 December 2026

**Design only. Hold implementation and release claims.** D04-contract.md:11–56 revision 2 governs.
X is the unaccepted r4 candidate. V07-first-picture-rulings.md:13–28 overrides conflicting examples here.
Initial dispatch hashes matched. See A15 correction below.
R:5 cites R04c bd883946e8d31ec9. Use assigned 058cceed680aedff. AM1 line numbers follow current copy.
Paths below are repo-relative. Design basenames resolve under plugins-home/docs/system/plan/design/.
Private packet references use their assigned filenames, shortened as follows (no repo copy asserted).
X = D04-contract-r4-candidate.md, G = PK-GUIDE-final.md, T = PK-FIRST-r2-final.md,
L = PK-REL-r2-final.md, H = PK-CHAIN-GLOW-final.md, R = R04d-final.md, V = V07-first-picture-rulings.md.
All changes, SDK syntax, checks, actions and estimates below are proposals or predictions. No installed proof.

## One walk across successive gates
These are stages, not click counts. A is one disposable preview per editor on an existing target.
C extends it through Apply and reopening only when that editor qualifies. B work can proceed independently.

1. **A** Scaffold once with `craft-ext new glow --id <owned-id>`. Keep entry glow, generated Craft.toml
   without colour key and pinned harness. G:25–32, H:39.
2. **A** Edit and save only src/lib.rs below. Check the independent edge fixture, pack once locally,
   record the digest and drop that identical file into each editor, initially Off. G:34–54,100–102,167–185.
3. **A** Inspect static ID, digest, version, control, operations, costs and required access before Enable.
   Select EC layer, FC video clip or PC RGB Background with a dark stroke. G:93–112, T:61–67.
4. **A** Enable this digest separately in each editor, including development. No file, network, document
   edit or conversion grant. Denial stops before pixel access. G:93–101, X:153–158, R:42.
5. **A** Choose Try Glow once. Read the bound offer beside the private preview. Cancel leaves no history.
   **C** Only with no raster target, explicitly choose Try Glow with sample instead. Repair an ineligible
   existing target. T:69–76,139–146, V:19–20.
6. **C** Apply once per placement. Confirm the named clipped and rounded finish on EC/PC, pending OD-31
   and owner frequency decision. FC uses Apply Glow. Adopt any staged sample with it. G:104–117, V:27.
7. **C** Undo once, redo, save, reopen. EC/FC recover the exact live placement and strength, PC the baked
   layer and locks. No approval travels with the file. G:188–207, L:384–387.
8. **C** Disable A and reopen. EC/FC show an inert entry and clear affected output. Restore and enable
   exact A to retry. PC baked pixels remain. G:212–234, R:55–67.
9. **C** For build B change the fixed threshold .8 to .9, test an opaque .85 patch, inspect, pack and
   enable B separately. Only migrate a reviewed live occurrence if supported. Undo restores A data only.
   For PC start again from original pixels. G:236–257 adapted because strength now owns gain.

AU2 plugs in at G:263–278 before P6. Give an unseen author the guide alone, record guesses, extra actions,
repairs and tests per editor. Use R04d-m5-simplicity.md:7–25 across all texts. Broad walk 3+11+2+1+2+1
= 20 concepts, 18 bundling port and extent. Omitting smart choice gives 19/17 by subtraction, untested.

## A · One author file
```rust
use craft_plugin::prelude::*;
#[derive(Params)]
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
Delta from X:38–50 and A11-m2-glow.md:7–19 by request. Fixed sigma, unitless gain limited here to 0–1.
Px constructor and scalar syntax illustrative. Result is closed recipe construction pseudocode only.
Packaging rejects dynamic bodies. Runtime failures belong to the host. No guest callback or catchable error.
D41-host-operations.md:83,93,101–102 gives zero gain identity. Positive gain scales light only.
At a clear neighbour with spread (.4,.4,.4,.5), strength .5 yields (.2,.2,.2,.5), zero yields clear.
Show that coverage discontinuity in details. Never use a clipped white centre to judge the slider.
The earlier sigma template is a different schema. Do not reinterpret a saved sigma as strength.

## A · Six shared guarantees, one veto each
1. **Kit validates the closed recipe** (X:34–57,219–236). One stable ID, entry, strength, source → out,
   static operation versions and allowed finishes. Refuse unknowns before access or equal bytes can mean
   different effects. Host kernels only, zero guest execution. No general-purpose module loader needed here.
2. **Editor freezes intent** (D04-contract.md:24–31, X:153–161). Capture immutable target, occurrence,
   effect-time value, actual upstream decode, generation, demand and recipient. Enable exact package and
   approval epoch. Reinstall starts Off. No ambient capabilities. Otherwise a second clip can use the first.
3. **Editor binds the visible offer** (X:463–473, V:14–27). One exact cut, grid, profile and verified return
   or named refusal. Integer finishes require declared opt-in and policy approval even to offer. Otherwise
   .5 linear becomes code 128 instead of sRGB 188. Exact-only refuses these integer routes.
4. **Kit admits all work first** (D04-contract.md:107–140, PK-PERF-final.md:28–42,94–103). Bound full
   parent, halo, scratch, transfers, checks, worker count, total work and peak live bytes against host limits.
   Refuse over budget with need and limit. A small preview could otherwise hide a full decode.
5. **Kit evaluates and checks privately** (X:464–470,498–499, R:43). Require finite associated linear
   Rec.709 D65 binary32, exact layout, valid alpha, each demanded interior once, unchanged native words
   preserved and registered store/reload checked. Otherwise even a partial frame could look successful.
6. **Editor guards actual use** (D04-contract.md:33–55, X:161–174 amended by R:53–59). Compare expected
   ordered parents independently against production and re-resolve target, demand, binding and live rights
   at lookup, submission, insertion and every transfer including warm hit, conversion, queued Apply and swap.
   Only opaque private leases cross waits. At each recipient serialize fresh single-use comparison and
   send/swap with invalidation. Refuse unguardable exits. Otherwise revocation can lose in the queue.
   One terminal reason per occurrence/generation/route. Revoked beats cancelled beats stale. Initial denial
   is Denied. Fence now, retire after work stops, clear affected views, stop dependent output. No stale pixels.

Use AM1-operations-signal-amendment.md:142–149,161–165,177–195 (read fb92963b3bb7059e).
S1/2/8 and O3/5/6 apply. Signed fixed crop, origin, phase, transform and positive PAR, stored px.
Full parent first, area before straight Y≥.8 at positive alpha. Clear outside, full denominator.
S5 once on associated RGBA before finish where admitted. Hold disputed PC selections. S3/4/6/7 and
O1/2/4 wait for keys, numerical coverage, depth, picker, cube, ramp and edge respectively.
Four lines max per offer (verdict, action, target/crop, binding). Expand for the above, locks, digests,
clamps, grants and cost. Fused CPU estimates without mask or staging per T:210–232, V:25 follow.
Full/half sweeps EC and PC 7/8, FC 5/6 (four kernels + scan, two conversions where needed, one reduction
at half). Sigma/reach 24/72 → 12/36 px. Zero guest copies. Show additional actual work and peak bytes.
FC UHD full 3840×2160×16 = 132,710,400 B before half output 33,177,600 B. No speed claim.

## Native changes by editor owner
Observed seams below use repo-relative paths under crates/ at the named pin. Rows are proposed work units.
Rollback first fences new requests, drains leases and discards private state. Retain originals and isolate
new saves. Re-enable native-only behavior on clean documents. Never send an affected file through a blind reader.

### EC · plugins-effectcraft 212e73e0a0af

|ID and observed seam|Change and prerequisite|Rollback|Pass only if|
|---|---|---|---|
|A E1 render/src/pipeline.rs:795–806|After EC.G, bind source frame before padding, comp below for adjustments, independent of effect bounds|Detach adapter, native rebase|Smaller layer crops Halo at source, adjustment at comp edge|
|A E2 project/src/settings.rs:235–240,254–269, render/src/pipeline.rs:948–967, raster/src/lib.rs:45–53|E1 plus approved unmanaged Bpc8, linearize and blend off. Show Working Gamma 2.2 and stored value if different. Explicit sRGB D65, unassociate/decode/reassociate, EC255 encoded associated finish once, alpha rounded first, RGB capped. Skip legacy GPU and second quantizer|Restore native stack for native effects|Effective gamma change stales. Unmatched 2.4 blocks. Next read sees finished words|
|C E3 engine/src/cmd/effect.rs:11–32, engine/src/history.rs:4–12|After carrier proof bind exact build and strength to a native group with independent occurrence and one snapshot|Disable inserts, preserve inert groups|Duplicate changes independently, undo and reopen restore the right pin|
|C E4 export/src/encode.rs:424–425 → export/src/pipeline.rs:1006–1024 → export/src/out.rs:26|P0 native sentinel first, before G. File::create truncates and cleanup may unlink. Stage privately from open through cleanup. P5 kit needs guarded switch|Disable affected writer, keep seeded original, never restore destructive open for kit|Cancel after staging keeps old bytes, commit first exposes one complete movie|

### FC · plugins-filmcraft 9a5b06ca4b9f

|ID and observed seam|Change and prerequisite|Rollback|Pass only if|
|---|---|---|---|
|A F1 render/src/lib.rs:615–617,648–681|After FC.G require full CPU fetch on both branches before Motion, observed timestamp and indexed occurrence. Reject proxies|Restore native scaled fetch|Half white/black checker gives .5 before threshold, no bloom. Wrong equal-size frame refuses|
|A F2 color/src/spaces.rs:415–424, render/src/image.rs:1, render/src/mask.rs:189–201|F1 plus plain SDR 709. Return exact associated float, prevent double effect mask. Hold wide/HDR pending registered rounded 2020 pair|Native mask path only|.5 stays .5 pre-display, wide blocks, no second mix|
|C F3 project/src/effect.rs:1–5,30–39,130–145|After typed carrier proof add per-clip occurrence and pin beside native scalar lane. Hold unknown definitions before render/src/lib.rs:673 can skip them|Disable new placements, keep records inert|Older sibling edit preserves pin or writable route stays closed. Missing build never renders clean|

### PC · plugins-photocraft f488dbacd4bb

|ID and observed seam|Change and prerequisite|Rollback|Pass only if|
|---|---|---|---|
|A P1 engine-core/src/cmd/color_cmds.rs:442–453,508–523,976–989,2052–2058, engine-core/src/cmd/adjust_cmds/replace_color_range.rs:111–116|After PC.G add strict session sibling. Untagged RGB/Gray consumes working space, tagged consumes embedded. Validate presence before parse. Refuse malformed, mismatched or failed working lookup by name. Never use free helper. Bind source, digest, format and recipe|Remove Glow resolver, leave native preferences alone|Gray still unsupported. Invalid tag never becomes working sRGB. Tagged twin test below passes|
|A P2 plugins/src/apply.rs:12–16,194–217, doc/src/lib.rs:1200–1211, engine-core/src/cmd/extra_cmds.rs:109–114,141–144|P1 plus qualified built-in sRGB RGB U8 canvas only. Straight decode and associate, then divide, encode and PC255 clip/round without dither. Reject pixels/full lock, hold partial selections. Check transparency before store and after reload. Never repair alpha or remix stored channels|Drop scratch, retain legacy filter path for native edits|One opaque Background stays alpha 255 with position and transparency locked. Both alpha probes below pass|
|C P3 engine-core/src/session/execute.rs:334–340, engine-core/src/cmd/file_cmds/save.rs:315–326|P2 plus reader and save proof. Guard before edit_with history hook. Swap raster, caches and history together. Stage save separately|Disable Apply, native undo or original copy, existing bakes remain pixels|Queued stale Apply adds no dirty or undo state. Accepted edit reopens as one unchanged-size layer|

## One guide fixture FP1-G · G:145–185, H:26–41, A13-m2b-pc-default.md:19–40 corrected by V

|Setup|Action|Required observation|LIMITS.md|
|---|---|---|---|
|Matched embedded and untagged sRGB RGB8 twins, same pixels, warm and cold|Queue Apply, change working RGB to Adobe RGB (1998) compatible without editing|Only untagged goes STALE, no write. Fresh Try blocks by name. Embedded stays valid. Replace tag and stale it too. Invalid tag or broken working lookup blocks on fresh Try|L-046:113, O-012:203|
|Transparency locked, alpha zero, full mask, injected post-mask .001|Try then Apply if reachable|Refuse whole result before store even though .001×255=.255 rounds to zero. No history. Quarter-alpha changing twin also refuses|O-012:203, L-046:113|
|Unlocked straight hidden red 200 at alpha code 0, white impulse 20 px away|Apply positive tail, reopen and reveal native RGB|Alpha ≈.00019624 → code 0, red stays 200. Image reads clear. Separate synthetic code 1→0 finish stores black|O-012:203, L-046:113|

V08-a15-countersign.md:31–40 specifies binary32 exp and left fold of rounded weights −72…72,
D=60.00752258300781 (quoted, independent D28-O1 still open). Compare independent catalogue words
before native returns at equal demand, two tile splits and worker counts, 2:1 PAR and half input.
Reject nonblack associated clear before shortcuts. The .001 injection tests the finish independently.

## Removed from the base and review disposition
A = blocks a private picture on the relevant route. B = independent design now. C = before release of
the affected feature, including mandatory earlier native checks. This partition changes no release order.
R04c-contract-r3-review.md:406–421 items c1–5 and R:53–70 items d1–3 split by obligation below.

|Bucket|Review items and owner destination|
|---|---|
|A|c1/d1 kit maps capture F1 → declare B1 → resolve B2 → admit B3 → run B5/R1 → check R2 → publish H2/E1–2. B4 before lending, H1 before insertion, no reuse needed. Keep X:153–174 reasons with MissingEntry at capture, MissingInput at resolve, later grant loss Revoked. No historical exception.|
|A|c2/c3/d2/d3 six guarantees, E1–2/F1–2/P1–2, host-only Result, independent goldens, visible estimates, exact dev approval, FP1-G. Leads retain X:69–81 protections for applicable routes. P0 fences precede each adapter. Revoke/regrant never revives queued work.|
|B|c1/d1 kit optional metadata branch after capture, declare metadata scope → resolve → admit → lookup → checked dispatch/run/check → guarded private handoff → final B1–5. Repeat within shared bounds. No free probes. Child F2 intersects rights, Job H3 checks review generation, armed miss requires new F1. Refuse unregistered Fit mappings.|
|B|c3/d2/d3 leads reconcile D40/R40, D47, D42/R42, D19 r3/r4, D13b r3. Add validity and offer rows to 14 duties. Separate 7 guest/16 native fields, canonical absent messages for native, authority outside digest. Correct X:306,319,321 and separate procedure from F6/F7. No saved production reuse until K-16 and new vote.|
|B|c4/d3 D44/R44 audit 13–47 possible of 406, no multiplier, seven named PC routes pending evidence of eighth. Rejoin 30-gap reversal to statuses. Missing ancestry always holds route. No coverage credit. Reconcile V06 and co-lead signatures, rehash and replay graph.|
|C|c5/d1 native P0 proceeds independently of contract vote under owner authority. E4 sentinel per file retains native skip/overflow. First kit export P5 only. Apply guard 6 to every retry, flush staged set and COUT v2 receipt, switch one root, persist directory, recover or refuse. No kit skip/overflow or existing sequence destination. Race cancel/revoke both orders and regrant.|
|C|c3/c5/d2 L:289–324 P1 EC signed X1a separate rung-2 Wasmtime interpreter containment proof, no speed credit. D11 interim in-process proposal subject to OD-5, isolation and signing. P2 FC X14 catalogue, guest negatives, unlike-host vectors before wire freeze. Measure cold/warm peaks and tails per PK-PERF-final.md:121–161.|
|C|d2 E3/F3 P3 reader first. No protected references or raised floor through P6. Require floor at first future protected write. P4 PC bake (row P3) after Q, qualify depths separately. No smart filter. Hold PSD, selection, nested display and H2 scope for owner. Veto intervening undo/redo even unrelated.|
|C|c5/d2 P5 K-11 CPU centre and EC control before FC software H.264. Test wrong plane inside pipe.frame before prepare. Hold affected generic, CLI/MCP, GPU and browser paths by name. Fresh only through P6. P6 joins writers, AU2, rollback, retention, signing, scope and loss decisions. L:325–369 amended by R:46–49 and A15-astra-ballot.md:35–40,59–63.|
|B|c1/d2 optional branches below. Keep X:337–362 ChangeTicket and Outcome completeness for P8, scoped original witnesses plus current whole-head swap, no computed reads, exact captured base and Result head on joins. Durable Result proof future only. No direct document verbs in Glow.|

|B family and workflow|Addition and first possible reason to reopen base|
|---|---|
|Temporal echo on reversed clip (AU1-author-walk.md:123–201)|P7 K-13 named clock, edges and reach. Reopen if identical current occurrence and timestamp select different actual pictures undetectably.|
|Rename selected clips together (AU1-author-walk.md:202–268)|P8 private proposal and native atomic undo. Reopen if unrelated history jump passes current guard.|
|AI subject matte|Later immutable model pack, weight grant, backend, cancellable Job. Reopen if model swap survives producer comparison.|
|Audio stereo master gain|Beyond P6, P9 armed stream, silence on loss, explicit rearm, EQ after seek proof, no guest audition. Reopen if invalidation cannot order callback use.|
|GPU blur|P7 device budget, submission guard and fences. Reopen if equal certified inputs differ by backend without a detectable identity change.|

Peer picks, reductions, generated assets and advanced templates stay in A15 Carry in chapters.
Keep syntax, labels and private representation reversible through P2 wire proof, carriers until P3
reader proof and each finish until its first approved write. Version later changes or refuse migration.
No freeze here. D35-common-foundation.md:187–203, D38-simple-base.md:579–597, L:305–335.

## V07 co-lead vote · V:14–28
1. Countersign resolved source plus digest, format, recipe and ordinary revision.
2. Countersign every transfer including warm and queued adoption.
3. Countersign strict native resolver, no fallback.
4. Countersign exact post-mask and reload alpha under lock.
5. Countersign hidden native zero-to-zero colour preservation.
6. Countersign explicit sample on absent target only.
7. Countersign four lines and expandable details, show position lock.
8. Countersign A15-astra-ballot.md:29 literally. “BLOCKED — Glow cannot read the embedded RGB profile.”
9. Countersign duplicate first. Convert edits active document (PC engine-core/src/cmd/color_cmds.rs:1834–1876).
10. Countersign built-in sRGB only. UI name from PC ui-egui/src/prefs/prefs_ui/fields.rs:382.
11. Countersign effective Gamma and unmatched 2.4 refusal.
12. Countersign full FC source.
13. Countersign estimates and no implicit file rights.
14. Countersign one count rubric and no colour key.
15. Countersign once per placement for this walk only, owner decides beyond.
16. Countersign FP1-G at P1 EC F4, P2 FC X14/F4, P4 PC F4/F9, P5 actual-use F7 before P6.

## A15-astra-ballot.md · 86 rows · A 27, B 23, C 36
Parentheses give ballot lines. Mixed rows assigned by earliest applicable duty. Only that duty enters A.
V08-a15-countersign.md:4–6 reverses M1 and M2 hashes. Verified M1 0add235ab0e9fe4d, M2 189b630a14733a8a.
Original d22f8cff59086ce1 differs from repo b438082bfb43b162 only at line 10. Keep all owner holds.
SURFACE Glow needs a lead amendment for FP1. Pin sigma in recipe, save strength, use X Params pending
reconciliation with A15 Inputs. Do not silently replace the signed example. Keep 18 broad bundled concepts.

|Thread|A|B|C|
|---|---|---|---|
|VAL|V04.12+V06 (14)|B10 (16) · Models (18)|B9–12 (15) · Source (17)|
|STORE|—|—|V06 (19) · G1 (20) · Transfer (21) · PSD (22) · Evidence (23)|
|SOUND|—|V06 (24) · B9–12 (25) · Reset (26)|—|
|FIRST|V05–06 (27) · W1–3 (28) · W3 (29) · W4 (30) · Picture (31) · Chain1–5 (32) · Chain6–10 (33) · Chain11–16 (34)|—|—|
|FC|—|—|V06 (35) · X5 (36) · B2–3 (37) · B6 (38) · GPU (39) · Centre (40)|
|PC|V06 (41) · F-M2h (42)|—|F-M3 (43) · F-V4 (44) · Landing (45) · S5 (46) · H2 (47)|
|FOOT|—|—|V06 (48) · B4 (49) · N3 (50) · Media (51) · F11 (52)|
|FOUND|V04–06 (53) · N3 (58)|N1 (56)|Copy (54) · N1 (55) · N4 (57)|
|REL|V04–06 (59) · K.07 (61) · Authority (63)|—|P0 (60) · Order (62)|
|RASTER|—|B4 (64) · B1–2 (65) · Budget (67)|B6–8 (66) · PC101 (68)|
|EC|V06 (69) · G (73)|K3 (71)|K1–2 (70) · K4 (72)|
|EDIT-R|—|V06 (74) · F2 (75) · F8–11 (76)|—|
|PEER-R|—|V1–3 (77) · V4–7 (78) · V8–9 (79) · V10–11 (80)|—|
|GEN-R|—|Custody (81) · Profiles (82) · Replay (84)|Codec (83)|
|SIG-R|B2–3 (85) · B6,S1,G2 (87) · Identity (88)|—|C4 (86)|
|OWNER|RC1 (89) · RC2 (90) · RC3 (91)|RC3 (92) · OD-32 (93)|OD-3 (94) · Circulation (95)|
|SURFACE|V04–06 (96) · Glow (97) · O3 (99)|Peer (98)|—|
