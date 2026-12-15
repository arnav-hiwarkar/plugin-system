# D04-r5c · One private Glow preview
15 December 2026 · Astra Medium · Candidate for independent review and both leads. D04 r2 remains in force.
This patch specializes r2:13–56,60–65,107–139 for A alone. Nothing here opens a route, freezes a format,
changes policy or claims measured speed. A3-O1/O2/O3 remain open (r2:176–184). No build or editor run.
Inputs · D04-contract-r5-candidate.md 035f85da602b618e and R05-contract-r5-review.md b2bf2ecb09344983 (m1–m4).
## Evidence key · line numbers, SHA-256 prefixes
Design files under plugins-home/docs/system/plan/design, matched locally. F and C mean the signed r3 texts.
|Key|File and digest|
|---|---|
|r2 / X|D04-contract.md 4e20d1182b488353 / w5/A13/D04-contract-r4-candidate.md 47edf7e1352fdc4a (held)|
|F / C|FP1-first-working-path-r3.md c6513e29f6748a27 / CP1-copy-map-and-gate-r3.md 2b9a58b8384f8839|
|V09 / V08 / V07|V09-first-path-vote.md ebb9bb3a8b18cafc / V08-a15-countersign.md 915dd11f68790a05 / V07-first-picture-rulings.md 0391a0ff0e562739|
|A / c / d|A15-astra-ballot.md b438082bfb43b162 / R04c-contract-r3-review.md 058cceed680aedff / R04d-contract-r4-review.md 55e9d058757230c4|
|K / KR|PK-KIT-RECIPE-r2 707165d68e72a840 / RV2-PK-KIT-RECIPE 2cfaa24c41f51063|
|S / SR|PK-SDK-REF-r2 a424583e15a16d62 / RV2-PK-SDK-REF 52f0c34b08ace530|
|J|PK-ADAPT-SHARED 392bbe4765668154 (unreviewed)|

Packet key NAME resolves to ~/.cache/craft-design/w5/NAME/NAME-final.md. V09:67–81 and F:183–225
control scope over V08:11–22, A and X. K and S excerpts below are proposed for A only (KR:16–26,
SR:9–15). J supplies challenges, pending review. Later imports apply only at their named gates.

## Additions to r2 · six guarantees and their checks
### G1 · Kit validates (F:70–71,189–190, A:30,53,96–97, V08:74–79, c:409–415, d:37,45,68–71)
|Clause and source|Required behavior|
|---|---|
|F:70–71|1. **Kit validates** fixed ID, entry, strength, ports, operations, versions and finishes. Refuse unknowns before access or identical bytes can diverge. Host kernels only. X:34–57,219–236.|
|S:32–36|**Recipe checks.** Image handles reference graph nodes. `bright`, `blur` and `light` borrow their receivers, so `source` is reusable. Build and pack check the whole grammar without evaluating the body. They accept only the shown wiring, declared slot, registered literals and `Ok(image)` wrapper. A branch, loop or `Err(loop {})` gets a source diagnostic. `Result<Image>` uses `Infallible` for the error type. The grammar check establishes closure. The host independently validates the sealed declaration and exact operation versions before access.|
|K:43–53, F:43–55|The author references a symbolic strength slot. Generate entry, ports, schema, wiring, sigma and mode. Result builds a declaration with host failures. No runtime author error branch or new capability. The package binds its owned ID, exact build digest and this declaration. Entry and ports are fixed by shape. <br>`Glow1 = (glow, strength:f32[0,1]=1, finishes, bright@1(t), blur@1(24), light@1(strength,Halo))` <br>`out = light(source, blur(bright(source,t),24), strength,Halo)` <br>The second line defines wiring only. No node IDs, graph parser, extra ports, branches, assets or callbacks. Finishes are a generated subset of {exact, EC255, PC255}, nonempty, unique, in that order. Integer membership explicitly opts in, subject to editor policy. The host binds exactly one per Try. All image ports are same-grid associated Image. A uses t = f(.8) (K:54).|
|K:55–59|blur@1 fixes full stored sigma f32 to {24} px on both axes. light@1 takes only the finite in-memory f32 strength in [0,1] and singleton enum Halo. Check the in-memory schema and strength on each Try. A writes no placement. Changing t changes build identity even under equal package version. Changing legal arguments, arithmetic, edge rules, pass semantics or output words requires a new operation version. Changing wiring, shared signal or input schema requires a new shape. Preserve old pins or refuse. Never reinterpret or choose nearest.|
|K:63–72|Bound declaration size, record count and names before allocation. Validate complete framing first, skipping bounded operand spans. Unknown fields with sound framing wait for structure checks. After shape and identity, walk all present headers in order, even extras. Stop at the first unsupported name or version. A known name in the wrong slot waits for structure. Check operand types structurally, then echoed values. No alias, fallback or native substitution. Steps 1–5 consume bounded, already supplied data only. The packer lowers only the fixed expression and rejects dynamic code. Host repeats checks independently on immutable bytes. No register, Enable, target lookup, grants, decode, dispatch, writes or preview before static success.|
|K:76–86,287–294|Use K:76–86 in order subject to the A override below, with A:29 display text for matching failures. Steps 1–5 precede F1, 6 captures, 7 resolves after B1, 8 admits, 9 checks production, 10 checks output and 11 publishes. The one jointly checked variant has no guest fallback or extra grants. For A, step 5 accepts only the exact binary32 words for 0.8 (0x3f4ccccd). Reject every other threshold before activation or target access. The .9 build is a later guide fixture. Verify immutable package bytes against the exact identity used for Enable. Approval applies only to those bytes. A well-framed blur@0 still fails at step 3 even at zero gain, and truncation fails first. Check opaque neutral linear .85 at gain 1 for bloom. Reject the .9 build even if its version matches. For this A threshold failure replace the K:80 diagnostic with ‘Expected bright threshold 0.8.’|
### G2 · Editor freezes (F:6–11,21–30,72–73, A:14,59,61,63,69,73,89–91,96, V09:20–23,79–81)
|Clause and source|Required behavior|
|---|---|
|F:6–11|A proves one fresh private Try on an existing eligible raster per editor. Use one bounded host-only CPU invocation and one preview recipient. Keep every other result consumer closed. Qualify the private-preview fence before running. Keep the native P0 sequence and the EC.G, FC.G and PC.G prerequisites in release order, including EC.G's exit inventory before private use. Open only the qualified preview recipient in A. Each other supported route opens at its own gate. Use one fixed partition and no reusable Glow result cache. Guard any native upstream lookup actually used.|
|A:53,69,73, V09:79–81|Owner L-049 precedes installed work. EC needs every S1–S96 irreversible locator or earlier stop before G. Keep clean native controls. Refuse affected clipboard and browser plugins by name. No history viewer. Keep EC G's seven native behavior notes and regressions. Inventory transfer from r2 requires a separate vote (A:73). Keep OD-17 stops named where applicable (A:89).|
|F:72–73, K:88–92|2. **Editor freezes** target, time, value, generation, demand and recipient. Fix the Try ticket at the original editor-owner action. B2 derives independent expected decode from that immutable snapshot before fetch. Queueing and reissue carry the original occurrence, target and approval epoch. A changed binding needs a new explicit Try. Enable is separate from Try, once per digest per editor including development. Install and reinstall Off. Allow only eligibility metadata after approval until reservation. MissingEntry at capture, MissingInput at resolution. Regrant never revives pending work. Refuse an unguardable recipient at step 7 with “Cannot guard Glow preview.” Never defer this check to delivery. An exact-only declaration rules out integer finishes. Inspect the generated list and expose the named policy-approved return before use. Queue Try, select a same-PTS clip, then dispatch. Refuse stale work without fetching the replacement.|
|A:61,63,89–91,96|Local only. Show development approval. No file, network, edit, copy or conversion authority. Silence grants nothing. Check only current-raster read and private preview rights at every use. Compare enqueue and current epochs before reissue. After revoke and same-digest regrant report “grant changed since queued” (A:61). A call observing Denied after grant loss ends Revoked (d:44).|

**Seven gates in order** (r2:17–38,53–56, F:189, X:148–174, K:81–86,205–206, c:406–408, d:39,55–61).
Keep one state per occurrence × evaluation generation × route. One named terminal reason and observing gate.

|Step and r2 gate|Owner and decision|Failure home|
|---|---|---|
|Freeze · capture F1|At the original Try action the editor owner thread checks activation, fixes immutable snapshot, principal, pin, incarnation, Try, epoch, time, value, requested region, scale, quality, layout and recipient|NotHosted, Off, MissingEntry, Denied initially or outside grant|
|Bound · declare B1|Kit seals closed graph, ordinary own input, reach, edges and empty external write scope|UndeclaredAccess, BadPlan, RangeAboveCeiling|
|Bound · resolve B2|Editor derives independent expected decode from F1 and ordered parents, cut and offer from metadata, rejects unguardable exits now|Unsupported, MissingInput, Cycle, Unsupported recipient (“Cannot guard Glow preview.”)|
|Bound · admit B3|Kit seals costs and reserves before fetch. No automatic retry at half|OverBudget(needed,limit,unit), refuse unknown or unavailable reservation|
|Bound · B4|Guard before each native lookup and lend after reservation. Verify bytes, success and ordered parents before lending. A bad hit misses.|Ineligible without fresh route|
|Run · B5 then R1|Kit checks actual arguments, direction, origin and operation before each private host submission. Compare independently expected and actual plane, producer, origin, dimensions, strides and decode before kernels or shortcuts (K:84)|InvalidOperation, Failed(worker, resource or device loss), wrong source|
|Run · check R2|Kit validates nonempty demand, every evaluation-grid interior once, native storage and actual reread|Invalid(output or empty demand)|
|Hand off · H1|Guard any upstream insertion H1 as well (CacheIntegrityFailure on mandatory failure). No Glow insertion.|CacheIntegrityFailure|
|Hand off · publish H2|Editor consumes the destination-bound proof once under G6|RefusedByHost(reason)|
|Throughout · E1/E2|E1/E2 apply throughout. G6 determines the winner. RoundLimit and guest trap have no producer in A.|Revoked, Cancelled, Stale|
### G3 · Editor binds (F:74–75,86–88, A:27–34,40–42,46,69,72,85,87–88,91, V07:14–26)
|Native changes and qualified cuts|Required A observations and refusals|
|---|---|
|F:74–75,86–88, V07:20–26|3. **Editor binds** cut, grid, profile and return or refuses by name. Exact rejects integer routes. Linear .5 otherwise risks code 128 instead of sRGB 188. V07:14–27. Print four lines first — verdict and action, target and crop, interpretation, then named finish and loss. Expand actual profile name, locks including position, preview input, mapping, PAR, mask, clamps, operations, access and estimated passes and peak by schedule. No colour key or author finish flag. Explain the alpha jump (F:67–68). Show a changed binding as stale even on a blocked panel. Use A:29 literally only when its premise holds. Bind and print the recipient's registered presentation mapping and downstream clamps. Refuse an unknown mapping. Compare canonical, finished native words, registered reread and applicable display cuts against independent expectations: binary32 and native stored words exact, at most one displayed code on qualified U8. Charge the actual presentation path. Linear .18 on the qualified sRGB8 mapping displays about 118, never 46.|
|A:29|Print “Embedded sRGB profile. RGB clips and alpha stays unchanged.” For a changed binding print “STALE — The Glow binding changed. Choose Try Glow again.” For an unreadable tag print “BLOCKED — Glow cannot read the embedded RGB profile.” For a different sRGB file print “BLOCKED — No Glow return is registered for this sRGB ICC file.”|
|EC E1/E2 · F:95–111, K:218–224, A:72|Plain layer before padding at Glow. Require complete declared raster, approved unmanaged Bpc8, linearize and blend off, registered sRGB D65, effective Gamma 2.2. Show stored Gamma when different. Stored 2.3 with effective 2.2 may stay. Effective 2.4 stales and fresh refuses. Divide, decode, reassociate. EC255 clips and rounds half up without dither (X:500), rounds alpha first and caps encoded associated RGB. Encoded .4995 → 127/255 below .499 on the very next read, threshold output zero. One finish, zero legacy quantizer or GPU effect calls.|
|FC F1/F2 · F:119–130, K:212–213,226–228,310–312, A:40|Plain SDR 709 exact associated float before Motion. Both region and general arms request original full non-proxy CPU plane. Check producer, observed PTS, indexed occurrence and dimensions. Reject same-size same-PTS substitutions independently. Refuse interpolation, partial masks, wide and HDR. Name TEMPORAL_UNAVAILABLE, LINKED_AUDIO_UNAVAILABLE or PICTURE_UNVERIFIED at bind as applicable.|
|PC P1/P2 · F:138–148, K:214–216,230–238,268, V07:14–18|Full-resolution RGB U8 canvas with square pixels only, built-in sRGB. Strict sibling resolver consumes embedded bytes whenever tagged, otherwise configured working RGB. Bind resolved source and digest, format, finish recipe and ordinary revision at every use. No fallback or implicit file open. Name bad lookup, invalid or unmatched tag, Gray or unqualified profile before pixels. Refuse pixel/full lock and partial selection. Keep factory Background position and transparency locks.|
|PC · K:170–173, A:42,88|FP1-r3:145–148,174–181. Decode straight sRGB U8 to linear then associate. For changed pixels divide at positive alpha, saturate straight, encode sRGB, Q(v)=floor(f(f(v*255)+.5)) for each saturated code fraction including linear alpha. No dither. Check locked float alpha before any store, including injected 0→.001. Check again on reload against native input. On native zero→zero preserve hidden RGB. PC255 uses straight RGB. On unlocked U8 colour check encoded Q within 0.5 + 2^-16 codes (V08:39–41).|
|All · X:470,497–500|Copy all original words for canonical identity. Newly transparent stores black. Never remix stored channels. At full coverage use the effect endpoint once before finish (X:470,497–500, F:146–148, A:88).|
### G4 · Kit admits (F:76–78,89–90, A:31,34,65,87, r2:107–139, C:21–47, K:240–279)
|Clause and source|Required behavior|
|---|---|
|F:76–78, K:240–243|4. **Kit admits** one worker and one request in flight. Bound full parent, halo, scratch, transfers, checks, every lane read including repeated taps and peak bytes before decode even for tiny views. Refuse with need and limit. D04:107–140. Charge every recipient read, conversion, allocation, copy and transfer through final release. A separate decoded RGBA32F plane adds 16M bytes while live, plus M pixel writes and reads. A packed PC copy adds 4M bytes and its traffic. Streaming verification alone cannot pay for delivery. Refuse if the recipient cannot bound these costs or cannot take only the checked result.|
|C:21–47, K:250–283|A evaluates the whole frozen source rectangle on the qualified full grid or complete even-half grid. The recipient may show a subview of that checked grid, but the viewport never defines the calculation, sigma, half-cell alignment or clear boundary. Only taps outside the frozen raster on the evaluation grid are clear. Bind both grids and the recipient view before admission. In the dense ledger, M is the area of the complete evaluation grid, P=16M B, N is the full parent area, and k=2r+1. For the dense positive-gain schedule reserve 16N + (half only P) + 2P + 4(k+1) bytes before extras. Count 2kM RGBA terms and every actual lane read, check, staging operation and recipient cost. Refuse a viewport that cannot use this schedule. Keep PC half closed. Include input validation and reload even when fused. Baseline full/half sweeps EC/PC 7/8, FC 5/6 are estimates only. PC half is budget arithmetic only. Charge 4 more bytes than K:282 for C:27's denominator. FC UHD half needs 132,710,400 + 3 × 33,177,600 + 296 = 232,243,496 B before extras. For the reservation witness hold every other offer fixed and ample, including separately accounted extras. At the listed subtotal minus 1 B refuse before fetch.|
|r2:126–129,134–139; device visits at 195|Apply each relevant cap independently. Do not reset charges at tiles. Use the lowest applicable offer for peak, atomic output, deadline, taps, conversions and scans (K:274–279). Refuse overflow, unbounded work or missed reservation. Hold through last use. Charge actual A presentation resources against all applicable host offers. Item 195 retains the device-kernel visit limit when that route applies.|
### G5 · Kit checks (F:79–80,86–88, A:42,85,88,97,99, V08:35–41, KR:24,43–53)
|Clause and source|Required behavior|
|---|---|
|F:79–80, K:96–101|5. **Kit checks** private finite associated linear Rec.709 D65 binary32, layout, alpha, each evaluation-grid interior once and registered scratch store/reload. Partial frames can look complete. X:464–470. I = signed finite linear Rec.709 D65 associated binary32 RGBA, one is diffuse white. Alpha in [0,1]. Reject nonblack canonical clear. Preserve native hidden data apart. Freeze signed half-open source crop, origin, transform, phase and positive PAR. Use stored pixels even at PAR 2:1. Crop output there. Start from the complete parent. For half on even dimensions fold each 2×2 block in row order with each component multiplied by .25 before addition. Do this before bright. Only full and even half here. Verify original alternating words on FC checker. A pre-reduced .5 proxy would also produce no bloom. Use a clear 161×161 full raster, gain 1, opaque white at (79,80), viewport [80,81)×[80,81). Test the off-viewport impulse on exact FC and require 0x39917904 on all four channels of the displayed interior before display mapping.|
|K:103–132|Use K:108–129 verbatim for bright, axis, blur and light. Generator convention for all expressions below. f rounds nearest-even binary32, gradual underflow. Round literals and every primitive including exp to f. No fusion, reassociation or reciprocal multiply. Fold from +0 in listed order. Use exact integer squares before conversion. Reject nonfinite intermediates. Normalize computed signed zeros at logical boundaries. Never clip internal light. Read outside as transparent black. Keep every denominator tap. At zero strength bypass all four kernels after admission and source checks. Copy original words on equal-grid bypass. Still check the private result.|
|K:108–129|At a > 0 take c = p/a and Y = fold(.2126*c.r, .7152*c.g, .0722*c.b). Keep (p,a) for Y ≥ t, else clear. For X then Y take z = f(length/full_length) × 24, r = ceil(3z), w[i] = exp(−f(i²)/((2z)z)), D = fold(w), q[i] = w[i]/D. Require positive z,D. Fold q[i] × sample[i] per channel at offsets −r through +r. Use raw X as Y input. Apply light per S:40–43.|
|K:140–146|For validated coverage, Hmax = fold(q) and Vmax = fold(f(q × Hmax)), ascending over the entire axis. Positive weights and monotone rounded products and sums bound each prefix by the all-ones prefix. White interiors attain both bounds. Check raw finite H.a in [0,Hmax] without modifying H. Check raw finite V.a in [0,Vmax]. Refuse violations. Only at completed blur set V.a above one to one. Keep RGB unchanged by this clamp. Blacken computed zero coverage at logical outputs including reduction. No tolerance for external inputs, transparency locks or independent word comparisons. At half and zero strength return the validated canonical reduced source. Equal-grid bypass preserves originals.|
|K:153–161, V08:35–38|At full strength, opaque white 161² at (80,80) retains blur RGB 3f800002 and light RGB 40000001, alpha 3f800000. A one-ULP ceiling rejects legal V. Separately fill only y=0 white on clear 161². At (80,72), only q[-72] = 39421e94 contributes. f(q[-72] × Hmax) gives alpha 39421e96 through light before finish. Clamping H gives 39421e94. Both pass a range check. Require exact words. Full D = 60.00752258300781 with each weight computed as binary32 exp and summed left to right from offset −72. Normalize before multiplying. At Y=.8 pass, below threshold return clear from bright (K:159–161).|

|Stored scale (K:148–151)|Sigma / reach / taps|D|Hmax|Vmax|Logical opaque alpha|
|---|---|---|---|---|---|
|Full|24 / 72 / 145|427007b4|3f800001|3f800002|3f800000|
|Half|12 / 36 / 73|41f01262|3f800001|3f800001|3f800000|
### G6 · Editor guards use (F:81–84,189, A:14,28,32,59,69,89,97, X:150–174, d:38–39,55–63)
|Clause and source|Required behavior|
|---|---|
|F:81–84|6. **Guard use.** Editor compares expected parents against actual production and checks live rights, target, demand and binding before native lookup, submission and each transfer. Only private leases cross waits. Serialize single-use handoff with invalidation. Revoke beats Cancel beats Stale. Fence now, clear views, stop dependent output and drain before retirement. Probe every closed exit for zero handoffs.|
|K:192–194, F:81–84|Use one worker, one in flight, one fixed partition and no reusable result. At lookup, submission, each transfer and actual use recheck live approval epoch, build, generation, target, occurrence, time, value, demand, binding, independently expected parents and recipient. Only private leases cross waits.|
|K:196–204|After validating the entire float result, store privately once and verify native words and registered reload against the expected return. Freeze that exact storage with its layout, generation and finish. Give the recipient only this immutable checked result. On PC its only input is the checked PC255 scratch. Read through the registered decoder there. Never expose the pre-finish plane to the recipient. For exact FC the checked float result itself is the storage. At the serialized send compare the actual leased object and view with those checked. Refuse substitution with “Cannot guard Glow preview.” Keep all Glow output and staging private until first accepted present. Guard any ordinary native upstream cache insertion under H1. Count no Glow transfer to a shared cache or closed consumer. Serialize each live comparison with the corresponding actual lookup, transfer, upload, deferred flush, submit or present. Bind production evidence to the native pixels when produced. Never enqueue rejected writes to a shared queue. A first read or enqueue does not settle the Try. Invalidation before present drops the picture and spends no handoff. Present first settles once. Observe the actual recipient’s first read of the checked storage and view before display transforms. Compare those decoded words against the independent expectation, then check the registered display cut.|
|K:205–207, A:69,89|Fence immediately, clear views, stop dependents and drain leases before retirement. While the Try is pending Revoked beats Cancelled (including timeout) beats Stale. On changed binding only, show “STALE — The Glow binding changed. Choose Try Glow again.” No marked stale exception. A missing build clears affected views. Stop the reached sample and layer by name.|
|J:48–63,90–99 · R05 H2|Apply Revoked, Cancelled, Stale in that order while pending. Guard subsequent redraws under current authority. On loss fence at once, clear and stop dependents. Before reuse or release require both completion of readers and device work and either an ordered clear acknowledgement or proven teardown. If the chosen reader or any in-scope overlapping capture cannot be fenced or proved disjoint, refuse at B2. OS capture scope stays with the owner.|
## Deciding witnesses · installed evidence still owed
|Owner and sources|Smallest distinguishing check|
|---|---|
|Kit D28-O1 · C:141–145,152–165, V09:52–57, X:654|Aligned 8×8 checker at (−2,4), PAR 2:1, half .5 with no bloom. Compare independent full/half clear impulse, strip, zero and positive Halo on one fixed partition. Require all canonical channels and FC 0 ULP, U8 exact stored and ≤1 displayed code. Duplicate penultimate interior for last and reject despite equal length.|
|EC · F:98–110, V09:24–26|Offset smaller raster, unit boundary white impulse at strength 1. Float neighbour inside positive, first outside clear, wider padding unchanged. Peak 1/D² ≈ .000278 rounds away in U8.|
|FC · F:122–130, V09:27–28|Both arms must show alternating full input and actual .5 read before display. Reject already reduced checker even if output matches.|
|PC FP1-G · F:157–159,162–167,174–181, K:235–238,300–306|Pause twins before handoff, switch working RGB to Adobe RGB. Tagged presents once, untagged Stale then fresh blocked. Change tag digest alone to stale. Invalid tag or bad lookup blocks before pixels. Locked 0→.001 and quarter-alpha blue over hidden red 255 refuse before store. Opaque Background changes stroke RGB with both locks and every alpha 255.|
|PC unlocked · K:170–176,300–303, KR:48–53|Clear 161², white (80,80), gain 1. At (100,80) require alpha 394dc64e, hidden (200,0,0,0), canonical clear on actual read. Inject (200,0,0,1)→clear and require native black. Swap in pre-finish plane or change only view and refuse.|
|Every editor · F:81–84, C:160–165, K:304–306, J:51–63|Force offer and budget failures, Cancel before completion, invalidate after check before present, then combine with Cancel and revocation in both orders. Require E1 precedence and zero handoffs. Present first wins once, later loss clears. Probe every closed exit including deferred flush. Pause after first checked read and again after queueing, before present. Invalidate in each gap. Require zero actual presents on refusal and one if present won before the loss. Require zero history, Apply, save, autosave, copy, export and shared-cache handoffs even on success. Hold a reader across a clear acknowledgement and refuse reuse until completion. Inject an early clamp in the actual recipient read where the final display clamps to the same code. Reject it even when an observer reread and display agree.|
|EC, FC, PC · signed controls|Repeat EC boundary impulse with a wider backing and require identical crop and in-frame float words. In each FC arm require .5 with no bloom and inject a same-PTS, same-size wrong indexed occurrence and a wrong producer separately. In FP1-G keep the ordinary revision fixed when mutating the consumed tag digest. Seed hidden red 200 and check both native scratch and canonical reread. Cancellation or refusal leaves the document and history untouched. Detach the adapters and run the signed native controls for EC stack words/offsets/dispatch, FC scaled/plain/masked paths and PC preferences (F:111,132,151).|
## Reversibility · proposals under F:12–19,93–94,195–199, K:54–59, A:55–56,62,94, V08:49–54
|Last point to revise freely|Change and refusal path|
|---|---|
|P2 wire proof after unlike-host challenges|Revisit source spelling, bounds, tags, diagnostics, operation precision, signal, cut, finish and proof encoding. Regenerate and reapprove changed builds. New operation version for changed words, new shape for changed wiring or shared meaning. Reject unknowns before access.|
|P3 typed reader proof · A94, OD-3, S:29|Decide retention, carrier, schema IDs, occurrence and pin encoding. Restore checks the schema ID before the value. Missing saved strength is invalid on restore. Read old meaning exactly or preserve inert bytes and block use. Withhold writes if old or sibling editors strip bytes on edit and save. Never reinterpret sigma as gain. No automatic upgrade.|
|First approved write on each route|Revisit confirmation, adoption, migration and storage before that write. Require explicit reviewed migration with original preserved and undo where applicable, otherwise refuse. Later protected writes require their own floor.|
|Every revision|Reprice scheduling, leases, layout and native choices whenever they change. Repeat parity and races. On failure fence, drain, discard private state and return to clean native inputs. No silent weakening of G1–6.|
|First accepted present|Clearing cannot undo that observation. A creates no durable document commitment.|

Observed locators under crates/ at the pins (F:95–97,119–121,138–146). EC 212e73e0a0af
render/src/pipeline.rs:795–807 rebases. FC 9a5b06ca4b9f render/src/lib.rs:632–653 can return early.
PC f488dbacd4bb engine-core/src/cmd/color_cmds.rs:508–523 falls back. plugins/src/apply.rs:194–217
repairs and mixes channels. The proposed guards above are unproved.

## Later phases
B permits parallel design. C gates a supporting route. A numbers refer to ballot lines.
Each A-number imports the corresponding signed A15 B/C text, or the named later tail of a mixed A row, at its
own gate. Each F:191–198 row imports the complete corresponding row of the pinned F text verbatim by reference. Its label is an index and the signed wording controls. A75 on the F:196 row and A24–26 on the D32 row are cross-references to their primary ballot rows. This preserves the Apply effective-restore
veto, c5 at F:197, d3 at F:192, and owner holds. Require both unlike-host challenges at P2 before wire freeze
(A:62). Keep K-13 at P7, Change at P8, Armed at P9 and sound beyond P6. No measurement or release work qualifies
A by implication.
|Clause|Entry gate|Chapter|
|---|---|---|
|C · A15 VAL B9–12|affected exits|D40,D47,D48|
|B · A16 VAL B10|live audio P9|D40,D32|
|C · A17 VAL Source|live sources|D40,D47|
|B · A18 VAL Models|model gate|D48|
|C · A19 STORE V06|P3 carrier|D19,D20|
|C · A20 STORE G1|first Apply|D19,D08|
|C · A21 STORE Transfer|transfer|D19,D07|
|C · A22 STORE PSD|PSD choice|D19,D08|
|C · A23 STORE Evidence|before G1|D19,D20|
|B · A24 SOUND V06|P9|D32,D11|
|B · A25 SOUND B9–12|P9 EQ|D32|
|B · A26 SOUND Reset|P9 reset|D32|
|C · A35 FC V06|P5|D07,D11|
|C · A36 FC X5|P0 / P5|D07,D11,R47|
|C · A37 FC B2–3|P2 / P5|D07,D47|
|C · A38 FC B6|footage gate|D07,D34|
|C · A39 FC GPU|before P6|D07,D11|
|C · A43 PC F-M3|nested use|D08,D30|
|C · A44 PC F-V4|writer gate|D08,D47|
|C · A45 PC Landing|F0A|D08|
|C · A47 PC H2|nested display|D08,D30|
|C · A48 FOOT V06|through P6|D34,D07|
|C · A49 FOOT B4|protected write|D34,D07|
|C · A50 FOOT N3|P5|D34,D47|
|C · A51 FOOT Media|linked children|D34,D08|
|C · A52 FOOT F11|footage gate|D34,D19|
|C · A54 FOUND Copy|first copy|D35,D19|
|C · A55 FOUND N1|before writes|D35,D19,D11|
|B · A56 FOUND N1|P3 research|D35,D19,D07|
|C · A57 FOUND N4|shared reuse|D35,D40|
|C · A58 FOUND N3|variable scheduling|D35,D45|
|C · A60 REL P0|P0|D11,D06|
|C · A62 REL Order|P1–P6|D11|
|B · A64 RASTER B4|reductions|D45,D04|
|C · A66 RASTER B6–8|P5|D45,D47,D08,D07|
|B · A67 RASTER Budget|bounded edition|D45,D14,D41|
|C · A68 RASTER PC101|writer gate|D08,D07,D46|
|C · A70 EC K1–2|P5 enqueue|D06,D11|
|B · A71 EC K3|peer gate|D06,D46|
|B · A74 EDIT-R V06|P8|D44,D19|
|C · A75 EDIT-R F2|first Apply|D44,D19,D04|
|B · A76 EDIT-R F8–11|P8|D44|
|B · A77 PEER-R V1–3|peer gate|D46,D22,D28|
|B · A78 PEER-R V4–7|peer gate|D46,D13b|
|B · A79 PEER-R V8–9|peer export|D46,D22,D28|
|B · A80 PEER-R V10–11|peer gate|D46,D04|
|B · A81 GEN-R Custody|Keep|D43,D47|
|B · A82 GEN-R Profiles|media gate|D43|
|C · A83 GEN-R Codec|MOV gate|D43|
|B · A84 GEN-R Replay|Keep replay|D43|
|C · A86 SIG-R C4|first Apply|D42,AM1|
|B · A92 OWNER RC3|codec / audio|OD1,OD2|
|B · A93 OWNER OD-32|media trial|OD1,D43|
|C · A94 OWNER OD-3|before P3|OD1,OD2|
|C · A95 OWNER Circulation|circulation|OD1,OD2|
|B · A98 SURFACE Peer|peer gate|D28,D46,D22|
|B · F:191, c1/d1 metadata, F2, H3, armed miss, Fit|First use per branch|D04,D13b,D42|
|B · F:192, c3/d2/d3 validity, offer, D and K-16|Before reuse vote|D40/R40,D47,D42/R42,D19,D13b|
|B · F:193, c4/d3 reversal and graph|Before regrade|D44/R44,D11|
|C · F:194, c5/d1 E4, COUT v2|P0 / P5|D06,D11,D47|
|C · F:195, c3/c5/d2 X1a, X14, A59/63|P1 / P2|D11,D13b|
|C · F:196, d2 E3/F3/P3 including A75 effective-restore veto and queued Apply, A27–28/32/42/46/72|Reader P3 / Q then P4|D06–08,D19,D42|
|C · F:197, c5/d2 K-11, A14/40/69/73|P5 / P6|D07,D11,D47|
|B · F:198, c1/d2 ChangeTicket, Outcome, joins|P8 / durable Result|D04,D19,D44|
|B · F:199, A53/65/91/96|P7 temporal, GPU, PR051 / matte / P8 / P9|D13a,D14,D45,D44,D48,D32|
|C · F:31–39,201–208, A30–34/87–90/97/99, V07:19–21,27–28|Later guide, optional sample/duplicate advice, confirmation, second schema, FP1-G P1/P2/P4/P5, AU2 before P6. The saved-sigma D28 rung has a separate schema and never reads strength as sigma|D28,D41,D42,OD1/2|
|C · F:104,130–131, A41–42/46/85/88|Adjustment, mask, PC half, U16/depth and reopen proof|D06–08,D42|
|C · C:124–175, V09:63–65|P6 speed qualification L-026|D10,D11,PK-PERF|
|P2 · provisional kit annex · K:43–53,63–72|P2 after both challenges|Kit · Private encoding proposal only. Accepted headers use literal names and version 1. Proposed envelope limits for this shape are 65,536 declaration bytes, 32 records and 64 ASCII bytes per name (letters, digits, underscore, dot or hyphen, nonempty). Use flat length-delimited records, exact byte counts and unsigned 32-bit versions including zero. No recursive operands. Revisit spelling and encoding after both challenges.|
|D28 · shared API · X:407–420, A:96|Later API|D28 · Derive the six permission families at build and check concrete scope at every use. No extra A grants.|
|r2:130–132 / P7 · device route|Device route|P7 · Retain the 2^28 device visit cap where applicable. Charge actual presentation resources in A.|
|D28-O1 · PC unlocked extension · K:170–176,300–303|Extended fixtures|D28-O1 · On clear 161² at gain 1, replace the single white pixel with opaque white at every point of the square. White square 79–81 on both axes yields code 1 at (82,80), reread 3b808081.|
|D32 · A24–26, d:37–38,43,62–67|Beyond P6|D32 · Future sound obligations apply beyond P6.|

## Changes from r2 to r5b
|r2|A-only delta|
|---|---|
|13–31,165–169|G1–3 specialize the seven gates to a closed declaration, one immutable Try and three explicit native cuts.|
|107–139|G4 charges the fixed schedule through retirement. G5 specifies exact words and scratch checks.|
|35–65,71–105,170–174|G6 closes other recipients and clears lost views. Keep the positive inventory for later qualification.|
|141–161,176–184|Zero guest calls here. Runtime choice and objections stay open.|

## What an author can rely on · proposed A guide (F:21–30,38–68, S:7–60, SR:9–15,35–37)
This guide describes the proposed tools. Start with `craft-ext new glow --id <owned-id>`. The template supplies
the entry, SDK pin and test harness. In `src/lib.rs`, edit the attribute, field, bright step and return.
The scaffold supplies Craft.toml with owned ID and no colour key. Install the identical tested package Off in
each editor (F:21–28).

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
**Inputs and registration.** The recipe prelude exports `Inputs`, `Image`, `Result`, `Px`, `white` and `Halo`.
`Inputs` generates a Strength slider from the finite `f32` field. Its stable key is `strength`, unitless, default
1, inclusive range [0,1]. `plugin!` registers `glow` with one current-source Image and one output. Each Try binds
the symbolic `p.strength` slot.

**Pixels.** The host binds associated linear Rec.709 D65 binary32 RGBA. Bright uses straight luminance at
positive alpha and keeps pixels at or above the threshold. Blur uses sigma 24 full-grid stored px, or 12 evaluation px at even half, with clear exterior
and the full denominator. Halo crops to the frozen frame. At zero strength the full grid preserves original words and half returns the validated reduction.
At positive gain `g`, output RGB is
`source.rgb + g × spread.rgb` and alpha is `source.a + (1 − source.a) × spread.a`. On clear with spread
(.4,.4,.4,.5), strength .5 gives (.2,.2,.2,.5) before finish (arithmetic). Coverage jumps from clear at zero.

**Inspect and Try.** From the project root run `craft-ext build`, `craft-ext test --expect glow-a` and
`craft-ext pack` in order. Stop on failure. Run `craft-ext inspect <artifact>` on the path pack prints.
Compare with the intended build. Inspect prints the generated finish list. For this identical three-editor reference package verify exact, EC255 and PC255 are present. The editor still offers only a registered, approved finish. After installation, Enable its exact digest in each editor.

```text
UNBOUND — Glow built. Enable this build and choose Try Glow in the editor.
ID <id> · version <version> · entry glow · digest <digest> · SDK pin <sdk-pin>
Schema <schema-id> · Strength f32 = 1 [0,1] · threshold <t> white · fixed sigma 24 px · cropped Halo
Current source only · no extra grants · no guest calls · target, finish and bound cost pending
```
For missing or invalid bytes, start line one with BLOCKED, give the reason and repair, and exit nonzero.
Stop there. Do not offer Enable.

Inspect reads the packed bytes alone. Development says “Enable this development build” on line one.
Open details for operation versions, signal and gain, crop and border, access and cost estimates (S:56–63).

Choose a plain EffectCraft raster, a FilmCraft SDR clip or a PhotoCraft sRGB U8 Background with a dark stroke.
Choose Try Glow. Read the editor’s offer or named repair. A successful Try shows one private picture.
Cancel while pending yields no picture. After success, dismissing the preview clears the view and leaves that Try settled. The document and Undo remain untouched. A changed build starts Off.

The template has 13 lines, nine supplied. The walk counts 19 concepts, 17 with port and extent bundled
(F:38–40). Eleven SDK names are a separate count. A fresh author still needs to test this walk.
## Decision appendix · X compared with A
|X lines|Difference and deciding evidence|
|---|---|
|Stricter 19–32,69–144,157–170,185–266,273–285,332–404,424–446|Family axes, groups, probes, peers, reuse schemas, edits, durable and armed machinery and promotion exceed one fixed evaluation. X:286–288 already allows fresh. d:37–43,50, F:189–199. Stricter 39–56,463,471–472,475–493,504–513 · Saved radius and mode count, placement-aware CLI, unconditional working/gamma invalidation, extra resident planes as a floor and lifetime retention overreach. X:504 is only an example. PC color_cmds.rs:508–523, d:45, SR:26–37, KR:71, V09:29–33,60–62.|
|Stricter 515–647,648–665,688–730,741–752|Catalogue breadth, all twelve fixtures, signing/runtime, carrier and writer obligations, cross-family review and coverage reversal cannot gate private Try. d:46–51,62–72, c:416–420. P0 and G remain.|
|Looser 39–57,215–217,413–418,445–457,463,511–513|Typed author failure, implicit finish latitude, preview approval shortcut, dynamic promotion, eight-line inspect and missing failure order. Require closed headers, distinct schema, explicit Enable and verdict first. d:37,44–45, KR:25, SR:9–15,26–30. Looser 125–131,150–174,273–288,306–321,659–660,746 · Retiling, hits, historical exception, timeout ambiguity, missing serialized final use and ancestry as reversal. d:38–41,51,55–63, KR:26, V09:52–57.|
|Looser 463–473,482–492,497–502,657,662,695–698|Gain and intermediate alpha, arbitrary scale, partial mask, sample, broad depth/profile and HDR offers, stored-only lock and generic cut tests miss early returns, repairs and wrong rereads. KR:24–39, V09:24–33, d:45,49,68–71.|
|Looser outside A 65,167–170,321,337–362,576–647,707–716|Sound fallback, future joins, owner holds, browser, reader floor and durable publication gaps remain with later gates. d:19–25,42–43,48–50,55–67.|

## R05 change table
|R05 item|r5b lines|Status|
|---|---|---|
|H1 · full grid and impulse|69–70, 74|applied|
|H2 · present and invalidation|89–91, 100|applied|
|H3 · threshold and identity|28–31|applied|
|G2 · original action / G3 · presentation|37, 45–47 / 58|applied|
|Native controls / EC G and A guide|95–101 / 36, 207–261|applied|
|Later preface and mixed tails|116–122, 181–192|applied|
|Wire / restore and retention / taxonomy|28–30, 193 / 29, 106 / 38, 194|applied|
|Device visits / X comparison / PC code 1|70, 195 / 262–268 / 99, 196|applied|


## Revision r5c (lead, integration only)

The lead applied the seven residual edits of R05b (sha256 `eb476c3e2cca2ac8…`) literally to r5b (`cd4903269f0af863…`): lines 5, 31, 69, 70, 89–91, 100, 119, 190, 211, 234–235, 242 and 258, and restored the r5:118 appendix row after the last appendix row. Residual 3 is placed after the last .9 sentence of line 31. No other text changed.
