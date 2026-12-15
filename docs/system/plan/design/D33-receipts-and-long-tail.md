# D33 · Receipts after the lease challenge, and the long tail mapped to routes

> **Integrator note (Fable, 15 December 2026).** Astra lead pass A7, written 07:30 UTC. Astra's answer to
> [D23](D23-lease-evidence.md) (all eight lease counterexamples accepted, both A5 objections stay open), 34 long-tail
> requirements mapped to routes or gaps, five votes and four proposed tasks (Y1 to Y4). Checked on receipt: no private
> paths, line lengths, links. Some table rows exceed 120 characters. Fable's votes on the same items are owed.
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task A7 · lead position, not an independent review. Inputs at plugins-home 931edee include
D04 r2, D21, D23, D26, R06, D05a, R13c, QUEUE, LIMITS and the Premiere pass-two tables and notes.
Also used the Photoshop pass-two tables and notes and D25 A6. Checked clean editor heads for EffectCraft (EC)
212e73e0a0af, FilmCraft (FC) 9a5b06ca4b9f and PhotoCraft (PC) f488dbacd4bb. Design only. No build, installed
host, guest run or measurement. Zero accepted chapters. All tests below are requirements.

## 1. D23 disposition

**Accept the split.** I withdraw the blanket production Bytes rule for both direct paths, conditional on
per-route qualification and continuous custody. Until those conditions hold both paths stay closed.
A bare lease buys immutability. A checked terminal lease additionally proves association and actual argument
selection within a trusted boundary. A second observation buys byte comparison. Neither proves good maths.
A5-O1 and A5-O2 remain open. No credit transfers between consumers, layouts, fallback paths or machines.

Accept all three anchor corrections. EC 406 identifies timing, PC 1378 invokes an interrupt callback and
PC 286 tests emptiness. The replacements below cite the calls. Mirror the PC corrections in D04 §2 as well.
Accept the omitted routes and the retry qualification. A normal joined retry writes the index again and a
new encoder starts empty. D21 identifies an underchecked selection, with no evidence of a bad production file.

| D23 challenge | Disposition and discriminating failure |
|---|---|
| 1 Recycled slot | Agree. A held reader prevents recycling. Reject a released reference after a new write even at the same address. |
| 2 Abandoned batch | Agree. Correct immutable k plus pending sibling gives no committed batch. Reject every speculative child. |
| 3 Retry | Agree under injection. A stale child can survive an omitted write or a late substitution. Distinguish batch retry from a new stream attempt. |
| 4 Pass | Agree. Equal bytes across passes still fail encoder, pass and statistics binding. Separate jobs also have separate maps. |
| 5 Lost device | Agree. Reject a late old-epoch map even with identical handle and fence numbers. Replan fallback separately. |
| 6 Cancel/restart | Agree. Close the old publication immediately. A late callback settles only its own resources, never the new k=0. |
| 7 Snapshots | Agree. Demand belongs to the queued snapshot and occurrence. A valid X at Y's index fails even if both happen to look alike. |
| 8 Attachment | Agree. Verify the baked member against the live attachment target again. Reopen and dynamic delivery have separate D20 checks. |
| Hidden substitution | Agree with a limit. Different backing fails actual identity checks. A hidden same-allocation write defeats identity alone. Compare all active rows or withhold byte credit. |
| Platform | Agree. At most prove the submitted surface and its observable contents. Neither a forced keyframe nor successful decode reveals private conversion planes or actual internal reads. |
| Cost and replay | Accept arithmetic as sensitivity only. D20's three editor fixtures all remain blocked, including their positive arms. |

## 2. D21 r2 amendment sheet

Line numbers are inclusive in D21 at 931edee. Apply against that original simultaneously. Keep all unlisted
lines, including §2 steps 1, 5 and 6 and the separate qualification checker. Text below each edit heading
is literal through the next heading or end of §2. Omit separators and outer example fences around
single-line or predicate replacements. Keep lines 3–10 as historical attribution.

### Opening · replace 12–18

**Draft A5 r2 · 15 December 2026.** A7 response to D23 at home 931edee. EC 212e73e0a0af,
FC 9a5b06ca4b9f, PC f488dbacd4bb. No installed route qualified. Independent review of r2 still owed.

Add host-only `OutputReceiptV2` to `Plane<M>` and `Guarded`. Distinguish checked provenance, exact terminal
bytes, platform submission and publication. Record each at its real boundary. A successful render implies none.

### §1 · replace 35–36, then 58, then 77–80 respectively

  background and makes limited-range BT.709 8-bit 4:2:0. Fallback converts on the host. Both meet at
  plugins-effectcraft/crates/export/src/encode.rs:170. The slices enter the codec at
  plugins-effectcraft/crates/export/src/encode.rs:174. First-batch timing is at
  plugins-effectcraft/crates/export/src/encode.rs:406. Codec flush, mux finish and file finish follow.

---

  can flush and restart at the same index with a new encoder. Collection joins before retry and ordinary
  preparation overwrites k. Each encoder starts with an empty map at
  plugins-filmcraft/crates/export/src/encoders.rs:555. A stale hit here is a fault to inject.
  There is no observed misencode. Audio can return pending at plugins-filmcraft/crates/export/src/job.rs:773.

---

  plugins-photocraft/crates/io/src/lib.rs:1437 and plugins-photocraft/crates/io/src/lib.rs:1447.
  Full-size rendering calls the compositor at plugins-photocraft/crates/io/src/lib.rs:1575.
  See plugins-photocraft/crates/format/src/store.rs:96 and plugins-photocraft/crates/format/src/store.rs:115.
  Composition reads the materialised surface at plugins-photocraft/crates/compose/src/content.rs:82 via
  plugins-photocraft/crates/doc/src/lib.rs:877 and plugins-photocraft/crates/doc/src/lib.rs:882.

### §2 Data · replace 137 only, then insert after 142 including the type block

```text
OutputReceiptV2 { magic: u32, major: u16, kind: u8, flags: u8,
```

---

Keep every field in Seal, Ticket, Read, SampleId, Target, Signal, LayoutRow, Route, View, Node, Observed,
Scope, the fixed row, Drain, Member and SetRecord. Keep Intent, Alpha and the three kind codes. Add these
fields at the ends of the named referents, in order. No portable pointer or guest-provided assertion.

```text
Node       += { custody: Ref<Custody> }
Observed   += { call: Ref<Call> }
Scope      += { policy: Ref<EvidencePolicy> }
Custody     = { poolEpoch: H, deviceEpoch: H?, write: ID, submit: ID?, ready: ID?, copyMap: H?,
                resources: H, lifetime: H }
Binding     = { scope: Ref<Scope>, seal: Ref<Seal>, target: Ref<Target>, part: ID, batch: ID,
                encoderNonce: H, instance: ID, pass: ID, stats: H?, index: u64, route: Ref<Route>,
                parents: H, recipe: H, reuseProof: H? }
Call        = { expected: Ref<Binding>, selected: Ref<Node>, submit: ID, retire: ID,
                boundary: Boundary, actualLayout: H, actualTime: ExactTime, surface: H? }
Boundary    = HostReader | PlatformSubmit | Serializer
EvidencePolicy = { profile: H, qualification: H?, requirements: H }
```

`write` identifies a sealed write operation. Each View.generation increases per allocation write in the
pool epoch. `resources` binds actual resource IDs, generations and views, including device source and staging.
`lifetime` names the host ownership record checked through retirement. GPU readiness binds the exact submit,
fence, copy and map results where applicable. CPU-only device fields are absent. Retain compact events through
checking, then fold their ordered root into the drain's receipts commitment. Charge and bound every table.

`requirements` seals the allowed boundary, minimum kind, comparison points and retirement rule per route,
target and part before use. `qualification` names the tested build, device class, driver, adapter, codec,
layout, conversion and settings envelope. An uncovered change resets qualification. Tests can use an explicit
qualification profile with no prior certificate. No production promotion by self-declaration.

The scheduler issues Binding independently of the candidate, before preparation, from the seal, selected
route, committed inputs and consumer schedule. Bind their ordered node identities and exact operation,
parameter bits and region mapping. For non-encoders use the actual consumer nonce, instance and ordinal.
For two-pass final frames require the analysis drain and stats digest for that demand. `reuseProof` is
mandatory on verified reuse. Bind the child to the scheduler-issued write capability in a single-assignment
slot during production. Freeze it at child seal before selection. Never derive expected identity from a ready hit.
The dispatcher keeps this binding outside guest and cache control. One immutable node can serve several
independently validated bindings. `Call` names actual observations joined against that independent slot.

### §2 Produce, check and reconcile · replace 193–199 inside the code block

```text
receipt.scope == currentScope && receipt.seal == ticket.seal
&& receipt.actualReads == seal.expectedReads && observed.target == target && target in seal.targets
&& exactRowAndPart(receipt, currentBinding) && observed.call.expected == currentBinding
&& committedAndOpen(currentBinding) && currentBinding.scope == currentScope
&& currentBinding.seal == ticket.seal && currentBinding.target == target
&& observed.call.selected == produced == sealedChild(currentBinding)
&& actualOrderedAncestry(produced, observed.partRegion) == requiredMapping(target, observed.partRegion)
&& actualParentsRecipeAndProofMatch(produced, currentBinding)
&& produced.views == observed.views && produced.signal == observed.signal == target.signal
&& validActualLayoutAndCustody(produced, observed.call) && observed.route == currentBinding.route
&& approved(observed.route, target, seal) && matchesAttemptInstancePassTimeAndPart(receipt, observed, target)
&& guardedSubmissionAndMatchedRetirement(observed, currentBinding)
&& permitted(scope.policy, observed.call.boundary, kind, target, observed.route)
&& ((kind == Lease && acceptedBytes == None)
    || (kind in {Bytes, Structure} && acceptedBytes != None && produced.producerBytes == acceptedBytes))
```

### §2 · replace steps 2–4 at 211–230

2. **Produce.** Check actual ordered parent borrows at each transform, including fused stages, limiter,
   matte, packing, conversion and fallback. Mint a distinct sealed child generation at each materialisation.
   In-place writes require exclusive ownership after prior reads retire. Carry child and binding together
   in a move-only batch frame. Commit the batch only when all dependencies are ready. Cancel the whole
   speculative generation on pending, error or abandonment. Retry with a fresh batch. Check cache hits and
   insertions against the new ticket, closure and live authority. A shared immutable parent may outlive
   one consumer. Release each parent after its last read or fence, retaining identity for the child.
3. **Select and submit.** At the last selector reserve the exact unconsumed part. Compare scope, nonce,
   destination generation, ticket, snapshot, occurrence, stage, batch, encoder, instance, pass, stats,
   time, index, proof and recipe to independent host state. Verify checked arithmetic for each actual
   plane span, pitch, direction, order, offset, stride, active lengths, alignment, signal and region.
   Construct arguments solely from that verified borrow. Check device epoch and completion of the right
   producer job. Compare required bytes here. Under the submission guard recheck binding, grant, pin,
   cancel, review, eligibility and consumer. Order acceptance against revocation. Never hold a UI lock
   waiting for completion. No replacement between check and call. A mismatch aborts that attempt.
4. **Settle.** A consumer records its actual arguments, acceptance and completion. Consume the reservation
   once. Enqueue alone is provisional. For synchronous readers retire on successful last borrow. For
   asynchronous readers keep ownership through matched completion or proven framework retention through
   last use. Prohibit conflicting writes and slot recycle until then. Recheck live state on completion.
   Close publication immediately on cancel, retire outstanding work independently and discard private
   output. Preserve history of prior success without counting it toward another attempt. Late or
   duplicate callbacks cannot complete another slot. A failed or uncertain stream needs a fresh scope,
   stage and attempt. A device loss invalidates unfinished work in its epoch. Re-admit any fallback.
   The predicate refers to the state at each guard, never a retrospective lookup in a reused slot.

### §2 · insert after 259

**Evidence policy.** Use the strongest requirement on the path. All grades require checked association.
On first qualification and requalification of each visible writer input, compare two exact observations
over the active terminal rows as framed above. Commit the expected digest independently at final production
before any mutable crossing. The registered reader computes the second on the actual arguments immediately
before consumption. Never take both from the ready entry. Keep both at every production crossing where
writable, aliased, substituted, external or untrusted storage can intervene. Re-establish exclusive custody
or take a protected copy before comparing, and call from that same backing. If it may change again, refuse.
Sparse sampling cannot replace equality. On structures compare the complete canonical serializer
input twice and independently reopen the final projection. Keep file hashes and drains for every grade.

After independent qualification a fully controlled immutable chain may use Lease in production only for
the exact tested boundary. Require exclusive writes, sealed views, an audited last reader and release rule,
proved ordering through completion and no untracked writable alias. A reusable buffer qualifies only over
a separately protected write generation. A route that needs byte evidence cannot downgrade when overloaded.
A resident-only or inaccessible handoff without a paired observation cannot earn that writer qualification.
Do not add a download to normal resident preview. Label an observed display lease as such.

| Terminal route | Required checks in addition to the common guard |
|---|---|
| EC ordinary or direct H.264 | Check planar or packed slices at the call. For direct, bind texture, dispatch, staging copy, map and Y/U/V offsets. Qualify ordinary and direct separately. |
| EC ProRes, HEVC, AV1, raw, WebM, GIF | Check u16 depth and reused planes per write, packet row order for raw, colour and alpha tracks separately for VP9, AV1 blocks, palette, indices and rounded delays for GIF. Verify backpatches. |
| FC software movie | Check limited RGBA8 or finished float and alpha parents. Use actual prepared or synchronous 8-bit, High 10 u16, MJPEG RGB, ProRes, DNx or APV input, excluding unused scratch. Bind pass and stats. |
| FC platform movie | Use PlatformSubmit below. Qualify every platform, format, signal and fallback separately. |
| EC immediate and queued stills, FC Source and Program, both sequences, FC GIF | Check actual converted rows, alpha, palette policy, ordinal, delays and names. Refuse pending before any still or GIF write. Check every sequence member, including reused files. |
| PC flat and streamed | Bind materialised stage and actual mode, profile, palette, matte, precision, row range and renderer. Discard RGB coverage on RGBA retry. Qualify early branches, scratch failure and CPU restart separately. |
| PC web optimiser, slices, share, assets, artboards, layer, batch, raw and video | Recheck isolated inputs, resize, profile, page or slice, output roles and final retry. For video bind timeline frame and output ordinal, GIF palette and delay. Source contents are source scope. Check LUT lattice order separately. |
| EC PSD/EXR and PC layered, print, native | Check channels, mask, layer order, page, plate, ZIP entries, previews and optional absences individually. Require Structure for the serialised model plus pixel evidence for each appearance claim. Recompose and test edits separately. |
| Audio, captions, interchange and file sets | Check sample span, channel clock, delay, cues and track projection. Reconcile packets, seeks, sidecars, all MXF files and per-track lists against the preflight set. A void callback gives no durable receipt. |
| Reuse, proxy, attach | No invented call. Bind old verified member and source to new ticket, validate proof and grants at use, and check live attachment separately after publication. |

### §3 FilmCraft · replace 295–298

Move prepared planes into the batch frame with their binding. The scheduler commits them together.
Retire speculation on video or audio pending, failed preparation, retry, pass change or encoder replacement.
A true miss can convert synchronously from the checked parent into a new child. An incompatible hit fails
closed. Bind analysis statistics to the exact analysis demand and completed drain. Only final drains deliver.

### §3 FilmCraft · insert after 308

**PlatformSubmit.** Pin the real surface, pitch, format, orientation, UV packing, depth shifts, timestamps,
session, epoch, slot and generation against the call. Bind the last locked fill to the handle submitted.
Compare paired bytes at the last readable boundary in qualification. A fill observation ends at unlock.
If no terminal read exists, withhold Bytes there. Keep the last checked boundary explicit in Route.
No stronger claim than submission on the far side, including NV12/P010. BGRA/ABGR says nothing about
internal YUV. Require independent signal, decoded quality, timing, packet and publication tests. If the
required submitted identity, ownership or completion cannot be joined, withhold the route.

- VideoToolbox retains the buffer. Bind its actual call and completion to the same session and picture.
  Supply a checked correlation mechanism. The current call passes a null frame context at
  plugins-filmcraft/crates/platform/src/videotoolbox_encode.rs:771. RGB refusal followed by NV12 starts anew.
- NVENC must link locked fill through unlock to the exact input/output pair at
  plugins-filmcraft/crates/platform/src/nvenc/session.rs:608 and
  plugins-filmcraft/crates/platform/src/nvenc/session.rs:633. Pending output keeps the slot occupied.
- AMF pressure retry must preserve the same surface and produce only one acceptance at
  plugins-filmcraft/crates/platform/src/amf/session.rs:400 or
  plugins-filmcraft/crates/platform/src/amf/session.rs:408. Track retained ownership through completion.

### §3 A4-O2 and loss · replace 344–346

Keep D20 dynamic delivery blocked in EC, FC and PC on all arms until independently qualified. Check the
asset, chain, ordered selectors, negative reads and observations in the frozen snapshot. Join the proof
to the child at plugins-effectcraft/crates/export/src/encode.rs:170,
plugins-filmcraft/crates/export/src/encoders.rs:438 and plugins-photocraft/crates/io/src/flat.rs:2388
respectively, then recheck before handoff. Other routes need their own joins. No per-row probe replay
when a verified proof already binds that row. Test unchanged and unused-key edits for acceptance after
qualification. For output 900 change probe 910 alone to select B902 over A898 and require refusal despite
unchanged A. Repeat after reopen against an exact restored guest with reuse disabled. PC uses a qualified
off-ROI spatial probe and unused edit only. Compare old asset substitution and changed threshold separately.
Revalidate live proxy attachment independently even if the frozen export remains valid.

For lossy codecs require route-specific input evidence, configuration, timeline, drain and exact published
file identity. Judge decoded quality separately. Equal lossy pixels can conceal different inputs. For
lossless claims compare the decoded layout, tags, alpha semantics and samples too.

### §4 · replace 365, then 378–380

A checked lease adds no obligatory pixel traversal. Budget up to N×B held active bytes plus pitch and
allocator overhead for N delayed slots, or a charged protected copy where legal. Measure actual fence
waits and backpressure. Refuse unaffordable custody. Count all new referents outside the fixed 256 B row.

---

60 fps frame before rendering. Retain both pairs in qualification and any independently required pairs in
production under §2. Fuse a producer hash into its write when possible and count the hash work. A promoted
lease removes only the comparison traversals. Charge original transfers separately, including

### §5 · replace 409–412

- **FilmCraft H.264 fault fixture.** Use the installed 8-bit software route, direct GPU RGBA8, 3840×2160,
  fixed SDR settings, 30 fps, k=0 and a sibling k=1 in the first batch. Bind a caption sidecar. Enable
  a 0–80 percent limiter. Include a common bright patch that changes under it. Verify limited bytes at
  plugins-filmcraft/crates/export/src/pipeline.rs:314 and at conversion. Choose two opaque pictures A and B
  with one even-aligned 2×2 patch at (118,74) outside the bright region. Select colours by an independent
  conversion oracle. Require equal quantised Y and differing chroma only in that cell, else reject fixture.
  Both YUV triplets must have lengths 8,294,400 / 2,073,600 / 2,073,600 and strides 3840 / 1920 / 1920.
  1. Run B clean, then prepare A while a sibling marks pending. Join the batch, retry correctly with B.
     Repeat with audio pending before video at an interleave boundary. Check every sample as well as frame
     coverage. A deterministic retry of the same sealed demand must also pass with identical picture bytes.
     Use A as injected speculative data only, never change the expected B in a frozen export.
  2. After B's write replace its ready entry by old A before removal, then separately suppress B's write
     leaving A. At the pin inject between plugins-filmcraft/crates/export/src/encoders.rs:485 and
     plugins-filmcraft/crates/export/src/encoders.rs:445. In r2 substitute at the equivalent batch move.
     Control with the unguarded length selector in isolation. It should choose A. Real guarded runs reject
     before plugins-filmcraft/crates/export/src/encoders.rs:462, without a receipt or escaped file.
  3. Keep B's key and record, replace backing. Reject on actual views. Separately alter only the one cell
     after seal inside a test double with unchanged identity. The independent second digest must fail.
     Compare guarded Lease and Bytes on both faults. If a legal production mutation reaches the borrow
     under Lease, deny promotion and keep both observations until the opening is removed and retested.
  4. Repeat with identical bytes and wrong batch, first-pass instance, analysis stats, other snapshot, lost
     device and cancelled session individually. Identity checks must reject each fault even when hashes
     agree. Recreate pass two via plugins-filmcraft/crates/export/src/job.rs:613. Confirm fresh encoder and
     no analysis delivery. High 10 must bypass preparation and use its own test at
     plugins-filmcraft/crates/export/src/encoders.rs:415.
  5. Independently witness the actual call arguments and PTS, return, delayed drain, demux, decoded oracle
     and destinations on positive controls. On refusal observe zero bad calls and no published member.
     Exercise each fault with automatic recovery disabled, then allow a clean, separately evidenced retry.

### §5 · replace 418–419 and insert after 433 respectively

**Version proposal.** V2 is private kit evidence, independent of API 4, placement payload and native
carrier versions. Encode the fixed row in field order, little endian, magic ASCII `COUT`, major 2, kinds

---

**A5-O1 · L-001 stays open.** Withdraw for the paired direct proof only after independent installed EC
packed YUV and FC limited RGBA8 → software H.264 controls reject wrong actual backing at the last selector,
including pending, retry and pass variants where applicable. Require both digest observations at every
qualification checkpoint, swapped chroma, wrong stride, identical-byte wrong association, stale completion,
valid controls and drain. Repeat under the proposed production policy. Promote Lease per proven route only.
An opaque submission cannot close this proof. Keep other writers and skip-existing under L-001 individually.

**A5-O2 · L-035 stays open.** For each publication backend and input grade, inject drain, close, seek,
sidecar, durability and destination failures. Interrupt before and after journal persistence, every backup,
member move, sync, confirmation and attachment. Race revoke and cancel on both sides. Recover twice by
original publication ID. Verify exact objects, lengths, bytes and roles against independent reads. Confirm
the full set once, restore attributable old objects, or leave uncertainty blocked with recovery material.
Preserve unrelated replacements. No false success, orphan success claim, double attachment, blind retry
or rerender. A pre-handoff revoke must win. A later one cannot reverse a completed publication.
Withdraw only on independent installed evidence including multi-file and delayed-output controls.

## 3. Long tail to routes

P01–23 follow the Premiere notes in order, excluding the counterexamples. S01–11 follow the A7 Photoshop
brief in order. Numbers in parentheses expand to T-PR- or T-PS- respectively unless explicitly prefixed.
The two ranked lists have 100 distinct IDs each. Their tails have 68 and 64 entries. Products, evidence
tiers and requirements are different units. One requirement gets one primary disposition even with several
blockers. No change to the 300 cases. Integrate these as LT-PR input and proposed LIMITS deltas.

**R** means a named paper route for the stated workflow, subject to adapter work, bounded admission,
independent installed tests and D04 r2. **G** names the first gap in the proposed contract. S = SDK operation,
H = host change, P = policy, D = hardware, L = licensing, E = external dependency, I = missing information.
For G rows the artist still loses the named outcome even if a narrower operation works. The test is the
condition for future credit. While blocked, require explicit refusal with zero outside effects or partial edits.
D11 owns phase scheduling. The unparenthesised C-numbers extend D25 §4. Parentheses with `base Cxx`
identify D16 families outside that set. Adjacent D25 rows do not absorb a new family by implication.

**Outside** codes apply to original workflows, including their external endpoints. N network or service,
X another process or OS integration, V physical device, F an outside producer or consumer separated by
files. A question mark denotes a variant only. A dash needs none beyond ordinary editor I/O and kit runtime.
Y tasks are specified in §5. Other owners are queue task or chapter IDs at the pin.

### Time, source identity and sound

| ID · D25 family | Route or gap · first operation and artist impact | Outside | Owner | Deciding test |
|---|---|---|---|---|
| P01 (101) C13/C19 (base C22) | G-S. Job sample windows and clip.synchronize stop at signed whole samples. No fractional delay and phase write across linked takes. Mics still comb after a ripple. | — | Y3 | Offset four 48 kHz impulses by 0, +¼, −½, +1¾ samples. Recover phase on two tones, preserve reference and residual after ripple, undo once. |
| P04 (104) C25/C33 (base C22) | G-H. FileRef rejects changed size. No stable growing prefix or atomic extension of angles and logged multicam switches. Editing must wait for close. | XF, V? | Y2 | Append two angles at different rates. Commit switches only through their common complete prefix. Truncate one, invalidate later edits, never move the prior queued picture. |
| P05 (105/116/117) C10/C33 | R-import. Read a picked log with FileRef, reconcile source IDs and two clock anchors, deduplicate ranges, review typed markers.add and timeline.insert for string-outs. No live push or implicit path relink. | XF, X live | Y2 | Add +2 s and 100 ppm over 1,000 s. Recover +2.1 s at end, flag frame rounding, reject ambiguous relink or conflicting duplicate, undo once. |
| P07 (107) C10/C17/C33 | R-export. Select admitted timed words in a panel, map occurrences with timeline.map, bind cue revision and order. io.exporter writes staged EDL and SRT from the document projection. No transcription claim. | N? | B6 | Repeat a quote across a 29.97 drop-frame minute, reconcile reel, source and record in/out plus SRT milliseconds. Reimport to check order. Fail on ambiguous occurrence or stale cue. |
| P10 (110) C13/C02 (base C18) | G-H. Local DSP could print a fixed soundtrack. FC lacks an adopted generated score bound to duration and an intensity lane with replace and invalidate. Ending misses recut. | — | Y8 | Shorten 60 s to 53 s at 48 kHz. Require 2,544,000 samples, fixed beat peak, fresh ending, no second clip. |
| P11 (111) C01/C33 (base C24) | R-library. asset.source search/fetch over granted FolderRef pages, import typed audio drop, audition PreviewSource::Item, select range and timeline.insert on captured track and playhead. | N? | D07 | Find last of 100,000 items by tag. Spot only samples [24000,48000), check metadata, refuse changed file or moved target. Offline volume gives unavailable. |
| P20 (123) C20 | G-S. No final mix analysis and correction linked to the actual delivery. A preview or clip meter can pass while the broadcast master fails. | — | B4 | One artist action. Compare independent decoded measurement within 0.1 LU, challenge short-term limit and true peak, cancel before publication. Log passes and distinguish any internal second pass. |
| P21 (PR018) C13/C10 (base C22) | G-H. No qualified linked audio retime from the measured drift map. Constant sync slips later. | — | Y3 | +100 ppm for 1 h at 48 kHz gives 17,280 samples. Correct head, midpoint and tail to one sample, then vary slope halfway to defeat constant speed. |

The FC operations are design offers in apps/filmcraft §§ on family edits and synchronization,
document-api §7.2 and kinds 1014–1087. Pin checks include plugins-filmcraft/crates/engine/src/commands.rs:3268
and plugins-filmcraft/crates/engine/src/commands.rs:3284. Duration is in whole frames there. P05 requires
a reviewed snap or refusal on unrepresentable durations. P05's Kyno push remains G-P under D18 G4-f.
P07 selects already timed local text. A cloud transcript handoff is separately blocked as P06.
P11 permits a local library only. P20 follows D16 B4. Check true single-pass feasibility separately with
two mixes sharing a prefix and differing only at the end. No irreversible early corrected output.

### File formats, images and controls

| ID · D25 family | Route or gap · first operation and artist impact | Outside | Owner | Deciding test |
|---|---|---|---|---|
| P02 (102) C33/C17 (base C03) | G-H. An importer can read approved members and report streams. No durable composition owner binds the chosen CPL and supplemental tracks as one editable item across reopen. Wrong version or offline audio. | — | Y2 | Choose one of two CPLs sharing picture. Relink original folder, verify exact audio, timed text and edit rates. Reject swapped same-name track by identity. |
| P03 (103) C33/C25 | G-P. Staged replacement never grants in-place mutation of an existing master. No safe partial update across GOP and selected channel boundaries. Artist needs another master. | — | Y1 | Patch through a GOP on channels 1 and 3. Compare neighbours, untouched tracks, timecode and file identity. Crash at each mutation. A replacement passes only a separate copy claim. |
| P13 (113) C31/C07 | G-S. Missing spatial wrap, projection, per-eye topology and displaced geometry support. Flat tiles show a seam or leak the other eye. | — | Y5 | Move a pole and seam impulse through a stereo displaced wipe, compare tiled and full sphere, poison opposite eye, require occlusion. |
| P18 (121) C15/C33 (base C03) | R-export. FC P8 io.exporter consumes alpha-preserving Frames, encodes texture blocks in Wasm and writes the complete container with Output::Bytes. No dependency on a native mux accepting a new sample type. | V? | D07 | Independent reader checks HAP Alpha blocks, timing, colour, zero and partial alpha. Test odd dimensions with declared padding and visible crop or explicit refusal. |
| P19 (122) C01/C13 | G-S. General interact@1 exists but the transition list omits it. No binding of custom Program handles to this cut. Artist falls back to numeric controls. | — | Y6 | Drag a wipe in letterboxed Program at reverse progress. Reorder cut mid-drag to cancel. Stable cut produces one undo and matching export. |
| S07 (036/PC077) C15/C11 | R-import. Decode EXR bytes and manifest inside io.importer, compare ID bit patterns before any numeric conversion, sum ranked coverage, raster_writer → image.init, new_layer and write_mask. Save layered masks. | — | B5 | Hundreds of IDs, adjacent bit patterns, repeated ranks and partial edges. Independently reopen PSD masks. Require full count and coverage, fail entire import on overflow. |
| S08 (037) C15/C05 | R-export. io.exporter reads chosen groups with cx.pixels at one grid and explicit isolation. Resample by declared rule, pack scalar data as RGBA in guest bytes, stage and publish. | — | B5 | Mix 8/16-bit sizes, AO, roughness, metal and alpha sentinels. Decode raw channels including nonzero RGB at alpha zero. Refuse an unresolved clipping base. |
| S09 (038) C04/C34 | G-I. Missing declared relation of stored codes to significant bits, calibration, units and uncertainty. Statistics and CSV alone can give plausible wrong measurements. | V? | D30 | Compare the same 12-bit ramp right and left justified in 16 bits. Recover identical particle area at two pixel pitches with known physical area. Refuse missing calibration. |

Use sdk 2082–2089 and 2386–2427, document-api §§7.3 and evaluated pixels, D18 G2 and D07 P8.
PC format registration remains PC-G6. S07 spends the bits inside the decoder. Preserving editable unsigned
ID planes on round trip remains open under apps/photocraft 651. S08 cannot silently colour-convert data.
D13a's temporal edge has no authority over spherical space. See kinds 442–460 versus 1747 for P19.
A CPU block encoder needs no device access. P18 still needs an alpha offer, bounded implementation,
format review and interoperability proof. Playback on a media server is a separate device test.

### External production, identity and services

| ID · D25 family | Route or gap · first operation and artist impact | Outside | Owner | Deciding test |
|---|---|---|---|---|
| P06 (106) C10/C17 (base C23) | G-P. No network reconciliation of logging and subtitle state. Artist manually imports stale cues. | N | Y7 | Return subtitles after a recut. Require version conflict and no blind write. |
| P08 (108) C17/C13 (base C32) | G-P. Hosted dubbing cannot receive dialogue. Local generation also lacks qualified language models and versioned clip adoption. No synced alternate. | N | Y7 | Swap two languages, overrun one line by 12 frames. Preserve original timing or require reviewed retime. |
| P09 (109) C17/C28 (base C32) | G-P. No script-to-service call or linked return. A rewritten line cannot replace its prior take in place. | N | Y7 | Regenerate a longer middle line twice. Preserve other cues, reject obsolete reply, one adoption. |
| P12 (112) C13/C33 | G-P. No peer transport or live timeline channel. External score and cut diverge. | X | Y7 | Seek backward and edit while peer renders. Reject prior epoch audio, verify returned sample zero. |
| P14 (114/120) C06/C25 (base C26) | G-P. Device binding refused before hardware qualification. No Program feed, deck capture or print to tape. | XV | Y7 | Mismatch output rate, then break timecode. Verify signal, mark discontinuity, stop capture without false continuity. |
| P15 (115) C01 (base C26) | G-P. Device enumeration and remapping refused. A moved dial cannot follow its parameter. | V, X? | Y7 | Swap modules during a gesture. Ignore old events, bind new layout only after review, verify feedback. |
| P16 (118) C06/C30 | G-P. No external programme tap. A scope cannot identify which HDR frame failed. | X | Y7 | Lag by three frames. Require exact offending PTS, gamut, MaxCLL and MaxFALL against independent decode. |
| P17 (119) C17/C25 (base C23) | G-P. No human service submission or durable remote status. Local Job progress cannot recover a later translation or description. | N | Y7 | Reopen after 12 hours, change cut, cancel and duplicate reply. Reconcile status once, adopt nothing stale. |
| P22 (025) C25/C34 (base C26) | G-P. Local pin and offline entitlement can survive store closure. The installed console still cannot bind its device. Continued operation unproved. | V, X? | Y7 | Remove catalogue, cold reopen offline. Distinguish retained grant, expired entitlement and lost package. Require console feedback for the original claim. |
| P23 (045/016) C33/C25 (base C23) | G-P. No shared lock authority or version service. Editors risk overwriting each other's project. | N, X? | Y7 | Partition two editors, expire one lock, revert a version, reconnect. Reject stale writer and preserve both edits. |
| S01 (027–029) C33/C34 (base C24) | G-P. No remote role check or two-way DAM sync. Local edits conflict with a new asset version. PC also lacks asset.source. | N | Y7 | Change remote while offline, revoke role, clear cache. Preserve unsynced edits, flag broken links, no upload or silent overwrite. |
| S02 (030) C25/C28 | G-P. A panel cannot drive a pipeline process or tracking account. No coordinated PSD, PNG and JPEG version publish. | XN | Y7 | Restart bridge after file two. No mixed version, duplicate publish or document loss. |
| S03 (031/PC068) C12 (base C26) | G-P. Host pointer samples arrive after OS processing. No pre-host stabiliser. Ruler alone misses stroke tail. | XV | Y7 | Rotate and zoom, hold pen 300 ms and release. Compare incoming samples and tail against reference, including pressure. |
| S04 (033) C01/C28 | G-S. No versioned dependency and callable loader in a separately installed package. Preset cannot run. nest@1 is narrower. | — | D13b | Missing, incompatible, revoked and compatible loader. No silent substitute or inherited grant. Require one approved edit in the compatible case. |
| S05 (034/006) C28/C34 (base C32) | G-P. User account does not grant network or billing. No paid variants returned to layers. | N | Y7 | Run out of credit after two choices, retry once. Require reconciled charges and one reviewed adoption only. |
| S06 (035/PC097) C01/C34 (base C32) | G-P. Local service and socket unavailable. Cannot follow a running local inference graph. | XN | Y7 | Restart server with same endpoint and changed graph. Reject previous reply and require explicit fresh review. |
| S10 (039) C28/C34 | G-P. Foreign binaries and predecessor loaders are excluded. Old filter cannot keep running. Preserving an unavailable record is a separate duty. | X? | PH1 | Reopen mixed versions after retirement. Preserve unsupported content, refuse affected output. Require isolated crash and continued execution to claim original compatibility. |
| S11 (044–050) C33/C05 | G-H. Host Edit in covers one rendered copy. Missing set of layers, geometry transform and verified larger return for stack or panorama. No aligned round trip. | XF, N? | Y1 | Send three layers, return twice the width with changed origin. Verify profile, transform, source versions, one adoption and rejection of second return. |

P08 and P09 grade the hosted scout workflows. Local-only equivalents remain open on model supply (D29)
and generated media custody (L-019). P22 grades the console, with no remote reinstallation assumption.
S04 requires a second package, with no assumed external process. S10 requires an excluded binary runtime,
not necessarily another process. S11 respects sdk 2185 and permissions “Edit in”. The user picks the
editor, the host watches one file and verifies a confirmed return. D18 G4-H manual exchange cannot extend
that to a live bridge. D13b §4.2, sdk 4742–4751 and RULES 1 and 16 apply throughout.

### Reconciliation and policy boundary

| Corpus | R-import | R-export | R-library | G-P | G-S | G-H | G-I | G-D | G-L | G-E | Total |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Premiere | 1 | 2 | 1 | 11 | 4 | 4 | 0 | 0 | 0 | 0 | 23 |
| Photoshop | 1 | 1 | 0 | 6 | 1 | 1 | 1 | 0 | 0 | 0 | 11 |
| Both | 2 | 3 | 1 | 17 | 5 | 5 | 1 | 0 | 0 | 0 | 34 |

Six paper routes, 28 gaps. Zero primary hardware, licensing or dependency rows result from testing
permission before equipment or service supply. Keep those secondary blockers. The outside flags cover 18
original workflows, two with file-separated producers. Five more have conditional variants only.
No exception proposed. Keep D67/D69 refusal even on optional declarations. Any ruling must address these issues.

- N · named recipient, accounts and roles, consent per data class, speech and likeness rights, egress sizes,
  credentials held outside guests, price limits, retries and duplicate charges, retention, deletion,
  audit, offline conflicts, revocation after send, accepted output provenance, shared projects and web.
- X · which host action, peer identity and version, purpose, document scope, direction, rate, transport
  clock, isolation, cancellation, peer crash, reconnection and rejection of late or ambiguous returns.
  Loopback still crosses this boundary. No automatic launch or general IPC follows from an export.
- V · device class, direction and exclusivity, driver and firmware support, signal and latency limits,
  clock discontinuities, capture visibility, loss of focus, hot swap, teardown and operator stop.
- F · picks, exact read/write sets, duration, changed generations, explicit external disclosure and
  return review. A live growing file needs prefix identity. A file picker never authorizes its producer.
  S10 would separately require a change to the clean replacement rule and a binary support decision.

Beyond the eleven, keep the Photoshop notes' role/cache case under S01. Carry asset installation (032),
float preservation (042), normal maps (043), layered EXR (PC078), animated WebP (PC080), cloud compression
(PC082, N), SVG (PC112) and 3D placement (PC105) into X5. These have no implied credit in the 34.

## 4. Five votes

**V1 · D26.** Recommend (a) for import-free Processor planning and filter kernels in a supervised Worker.
A pure compute phase may use it. Keep Job orchestration, adoption and D04 rechecks host-owned.
Use (d) for unsupported live content only where a saved result exists. Show marked history or explicit
unavailability. Preserve opaque records. No synthetic pass-through, silent repin, automatic bake or final
reuse by cache equality. A panel or command may have no saved result. Cancellation severs eligibility
before termination. Bound aggregate memory and isolate independent tickets on worker loss.

The current loader rejects imports at plugins-photocraft/crates/plugins/src/runtime.rs:208.
A call-free computation fits the proposed bridge. A synchronous host-calling session does not.
Accept “absent” for general plugin panels and commands under this offer only. It says nothing about native
commands or inherent browser limits. Reverse that part on an authorized, bounded session round trip in
a supported embed with no UI wait, stale edit, duplicate commit or lost cancellation. Test a predeclared
read set and one returned proposal separately from arbitrary synchronous queries.

D26's public facts remain excerpt-only. Change runtime preference if §6.3's 4K controls miss exact pixels,
50 ms page frame, 100 ms cancel-to-frame or 500 ms respawn, or fail memory recovery, grant or reload tests.
Require the same correctness and responsiveness from interpreter-in-Worker before applying its 2× speed
screen. Otherwise retain a marked read-only fallback and the replacement gap. Owner decision 7 stays open.

**V2 · R06.** Accept all seven as missing routes or cache boundaries. Reject cutover as written.
A registry miss disappears at plugins-effectcraft/crates/render/src/pipeline.rs:914 while old layers and
frames can remain eligible under plugins-effectcraft/crates/render/src/disk_cache.rs:2075 and
plugins-effectcraft/crates/render/src/disk_cache.rs:2091. Require disjoint placement identity from P2,
no legacy double dispatch and a fresh renderer namespace at P8. Require these seven independent controls.

| R06 §3.8 | Required result |
|---|---|
| Idle persistence | Revoke after render, before plugins-effectcraft/crates/ui-egui/src/frames.rs:1388. No insert. |
| Disk carry | Change pin outside dirty span. No re-key at plugins-effectcraft/crates/ui-egui/src/frames.rs:1480. |
| Proxy reads | Substitute draft inside nested expression. Refuse final use at plugins-effectcraft/crates/render/src/pipeline.rs:1012. |
| Control writers | Guard inline and file render at plugins-effectcraft/crates/ui-egui/src/control.rs:855. Screenshot at plugins-effectcraft/crates/ui-egui/src/control.rs:341 can show only visibly marked history where allowed. |
| Offload | Refuse unqualified queue and worker jobs at plugins-effectcraft/crates/engine/src/render_queue.rs:751 and plugins-effectcraft/crates/engine/src/background/offload.rs:66. |
| One-shot cache | Warm stale layer through plugins-effectcraft/crates/engine/src/session/render.rs:15. No current still, copied frame or derived sample. |
| Module cache | Change intent between two modules sharing plugins-effectcraft/crates/engine/src/render_queue.rs:435. Require fresh entitlement and ancestry per consumer. |

Reverse on a complete census and installed cold, warm and rollback runs with colliding IDs. Save must
preserve the unresolved group. Export, Save Frame and post-effect sampling must fail by name on it.

**V3 · D05a.** Sustain for its audited subset only. AE013/014/015, PC002/015/059, PR077 and partly PC010
have no named qualified graph. An operator mismatch can prevent admission and bilinear passes PC002's weak
test. A model name alone changes nothing. Reverse per row on exact graph and weight digests, applicable
rights, operator, shape and precision trace, admitted peak, consent, cancellation, installed result and
quality oracle defeating a named cheap substitute. Keep R05a's 21 PC source checks separate.

**V4 · R13c.** Adopt §§6–8 as corrections to evidence status. Withhold distribution decisions.
A code licence and a mirror tag cannot establish terms for the weights. SD 1.5 card tension means unclear,
SD 2 unknown, SDXL fp16 UNet 5.14 GB exceeds one 4 GiB pack, FLUX output and produced-data clauses need
joint review. Record SAM component scope, MatAnyone's restriction and unresolved LaMa and Real-ESRGAN
weight terms. Drop the unsupported 18 s comparison. Carry read-depth upgrades and size gaps individually.
D18 must correct AVC group scope, Daniel2 licensing versus hardware and unresolved BRAW redistribution.
Change each only on version-matched publisher terms covering the actual files, verified pack bytes or a
matched measurement as appropriate. These are dispositions of the supplied audit, no independent legal finding.

**V5 · scout rules.** Yes to one vendor-only reserve bucket per list capped at 40, always T4, zero
adoption credit. No fresh allowance per publisher or mirror. PR reports 37, PS 39 in that bucket.
Preserve the real source for every overflow row. PR's 15 directory overflow rows cannot keep preferential
placement from the capped directory. Require another independent basis or rank by the ordinary reserve rule.
The 15 PR flags occupy ranks 64–77 and 89 (PR065), contrary to the contiguous block implied in the notes.
PS has 48 T4 in total. Attribute unreadable and affiliate rows. Collapse vendor copies. Revisit aggregation on
independent comparable use figures showing systematic displacement of better supported rows.

Yes to separate community threads for T2 only with distinct independent firsthand accounts, suitable dates
and a verified active product page for the edition. Different URLs alone fail. Collapse reposts, shared
campaigns, quoted authors and affiliates. Count the forum once for the 40-slot concentration cap. Reverse
a pair on common origin or failed host check. Revisit the forum bucket only with independently sampled
populations. Hold PR041 below T2 on present evidence. Both lists remain shortlists.

## 5. Next portfolio

New design questions against 931edee and the pins above. Use the two pass-two snapshots named here,
including the delivered PS draft. Each task owns one report. No implementation or dispatch implied.
O = Opus 5.5 High, F = Fable 5.2 High, S = Sol 6.2 High. Reviewers are fresh and independent.

| Task · machine/model | Question → artifact | Exact additional inputs | Acceptance test for design | Reviewer |
|---|---|---|---|---|
| Y1 Mac F | Can an existing master or returned layer set retain object identity? → Y1-object-return.md | P03/S11, D21 §2, sdk 2185, permissions Edit in and Output, D18 G4-H | Trace same-object versus staged replacement and changed-origin return. Account for every restart and third version without granting mutation. | S storage |
| Y2 Archbox S | How can immutable revisions represent growing or supplemental sources? → Y2-source-sets.md | P02/04/05, D13a §Edges, D07 §§4–5, kinds 1062–1087, L-013 | Compute member, prefix and clock tables through append, truncation, conflicting logs, offline original and reopen. Preserve queued demand. | O ingest |
| Y3 Archbox O | How does a fractional phase solve survive a ripple? → Y3-mics.md | P01/21, PR018, apps/filmcraft 295–304, D07 §6, document-api §7.2 | Give signed offsets, phase response, endpoint residuals and affected links for both fixtures. Reject a trim that loses guard samples. | S DSP |
| Y4 Mac F | Which sessions need a synchronous return? → Y4-web-turns.md | D26 §§3–6, D15 §§2–3, sdk 2076–2104, D04 §1 | Trace a projection-only panel, command and adaptive read through request and reply without isolation. Kill between replies, check independent waiter, report exact unsupported calls. | O web |
| Y5 Archbox S | Can spatial regions express a stereo sphere without a new temporal edge? → Y5-sphere.md | P13, PR045, D13a 31–39, D14 C, D16 C31 | Enumerate seam and pole footprints, eye transforms, occlusion and charged texels. Compare full-frame oracle on paper and identify first missing field. | F rendering |
| Y6 Mac O | Can a cut own custom handles? → Y6-cut-controls.md | P19, kinds 442–460 and 1747, D15 §2.3, D07 §3, plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:320 | Supply one explicit slot amendment or prove current offer. Walk reverse, proxy, keyboard, cut replacement, cancel and one undo. | S UI |
| Y7 Archbox F | Where does authority first leave each original workflow? → Y7-boundaries.md | §3 outside flags, D13b §4.2, D18 G4, sdk 4742–4751, RULES 1/16 | Enumerate required and optional crossings, denied outcomes, surviving local claims and owner questions. No authority inferred from a returned file. | O policy |
| Y8 Mac S | What follows an edit-length change in generated sound? → Y8-score.md | P08–10, D13c §5, L-019, D07 §6, D22 KeyClock | Map samples and generation ownership through two recuts and reopen. Detect stale endpoint, keep rejected takes out of history and distinguish local rendering from service access. | F audio |

**Before 09:00 UTC** prioritize R23 against §2's independent expected slot and mutation controls, PS2 on
prior-reader deletion before any recoverable write, and RD20 on missed observations before enabling reuse.
These are existing review seats. The first four new dispatches are Y1 through Y4 in that order.
