# D43 r2 · Generated media, delta on revision 1

> **Integrator note (Fable, 15 December 2026).** Task D43 r2 (Sol Medium), file written 08:42 UTC. Revision 2, a delta
> on [D43](D43-generated-media.md) after [R43](R43-generated-media-review.md): one checked adoption point, atomic
> adopt and cancel, references that survive undo, proposed storage caps. By its own count no crosswalk row is fully
> routed; five case ids gain a partial offline hand-off. Not reviewed yet. **Delivered, not accepted.** Findings are
> tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D43r2 · plugins-effectcraft `212e73e0a0af`, plugins-filmcraft `9a5b06ca4b9f`,
plugins-photocraft `f488dbacd4bb`, plugins-craft-libs `51a9d4eea55d` · case table at commit `1ee6f19`.
Sol Medium design draft; source reading and arithmetic only; unreviewed.

## Adoption boundary

Direct Keep, sealed Keep and native Rasterize use the same private D47 adopt operation, consuming a fresh,
target-bound `Checked<'use, T>` over immutable backing at the native commit. The kit checks the exact package and
entry pin, live authority generation and granted source/edit/destination scopes, document incarnation, target
witnesses, D40's rebuilt dependency and coverage proof, successful complete backing, quotas and cancellation.
A choice seal selects a candidate once and still needs that check, as do cache hits, recomputes and conversions.
At the durable native edit commit, authored playback, save and export become independent of the plugin because the
editor now owns the accepted artifact as ordinary media or pixels. This transfer cannot be reached through raw cache
access or unchecked conversion, and any subsequent regeneration needs fresh authorization for its requested exact pin.
A source-bound asset retains its input roots, sample/time map and coverage, artifact root and producer provenance;
a consumer requesting a current matte or depth plane also needs a durable Result record and fresh D40 validation,
including closed ancestry and authorized producer and reader, with any producer-free policy deferred at launch.

## Transaction and custody

The launch path requires EC and FC to save first or choose an approved durable root before writable staging.
PC stages privately on its recovery volume, including for untitled work. Issue a durable receipt and acquire
its exclusive lock before creating writable payloads. Put EC/FC scratch beside the final asset directory on
the destination volume. Create scratch and restricted receipts with owner-only permissions or ACLs, using
exclusive handle-relative operations. Refuse substitutions, links, existing targets and destinations lacking
qualified privacy, atomic no-replacement rename or durability. Guests get labels and opaque handles.
Receipts use root capabilities, owned member IDs and accounting, with no secret data or source paths in offers,
collectable origin or general diagnostics. A shared or synced destination is an explicit delivery choice.

- **Prepare.** Validate stream shape, color, alpha, timing, counts and bounds before accepting data. Finalize,
  flush and verify the encoder and root the exact backing the native reader will consume. On EC/FC, rename
  the entire private asset directory without replacement and sync the parent. The rename remains in pending
  custody, with no media-pool entry, public success or editable reference. PC prepares embedded tiles directly.
- **Commit.** Prepare a shadow native edit including placement, selection, pool changes and its undo record.
  Resolve ordered operations against the evolving shadow with external anchors checked against their base
  witnesses. Follow R44's scope check: require unchanged monotonic generations and projected values for affected
  anchors, plus incarnation and authority. A whole-document revision is a fast path. Unrelated edits may land
  while a Job runs. Reprepare against the latest compatible native base or return Conflict; never remap
  a specific target or rerun a guest implicitly. Intent to add a bin item or layer can be independent of
  selection. A targeted replacement needs its explicit anchor and exact interval or layer witness.
- **Durable decision.** Persist and sync the recovery base and prepared change, or a native checkpoint with
  equivalent pre/post and history state, plus provisional leases. Under one cross-process commit/cancel fence
  and the fresh D47 guard, commit a pre-reserved atomic recovery-journal transaction keyed by transaction ID.
  This is the commit point. It durably binds the accepted edit and leases before a preallocated, infallible
  native state swap and buffered notifications. No await under the guard. Serialize against revoke, competing
  edits, save and recovery; emit success only after the swap. A placement or allocation failure during
  preparation leaves selection, pool, revision and history intact. FC grouping and EC batch rollback
  alone cannot provide this. PC's new-layer profile changes no old-layer visibility. The worker's
  `JobCtx::commit` is not an adoption grant. plugins-photocraft/crates/engine-core/src/jobs.rs:260
- **Recover.** Replay a durable commit exactly once against its recorded base, using stable native IDs,
  before offering normal editing. Use the prepared recovery state if manual save lagged. Keep the receipt
  until the native checkpoint and lease data survive independently. A definite uncommitted decision lets
  the receipt owner reclaim private backing after locking. An unreadable or ambiguous journal is quarantined,
  stays charged and requires recovery inspection; no auto-adoption, deletion or guessed outcome.
  If the commit won, cancellation reports completion and Undo is available. If Cancel won after rename,
  the receipt owner removes that exact still-pending directory. A failed unlink stays charged and is retried.
  A recovered pending file never supplies a plugin Keep without a fresh check. Explicit ordinary import would
  require its own user selection and receives no verified generated origin.

Each row names the sole custodian for that asset instance. Documents, recovery and history hold leases,
including when several documents lease the same external instance. A copied instance has its own custodian.

| State | Location | Sole custodian | Cleanup rule | Cancel / crash / disk full |
|---|---|---|---|---|
| Staged | Private partial on approved EC/FC volume or PC recovery volume | Pending Job receipt | Delete only receipt-owned partials once closed and fenced | Cancel stops stream; restart locks and abandons uncommitted stage; write failure uses same discard. |
| Encoded | Complete sealed scratch or PC prepared tile backing | Pending Job receipt | Reap intact uncommitted backing on refusal, expiry or loss of choice | Cancel discards; restart discards without durable commit; finalize or validation failure refuses. |
| Renamed | Final EC/FC path hidden from editor publication; PC skips this state | Pending Job receipt | Reap exact renamed directory if commit is absent and decision is known | Cancel can win here; crash reads journal; ENOSPC before commit aborts. Unknown durability quarantines. |
| Adopted | EC/FC durable directory, or PC embedded native pixels plus recovery snapshot | Native asset store for the adopted instance | Retain until lease release and retirement eligibility; PC releases staging after independent durable custody | Keep won; restart restores one edit; later save failure preserves committed recovery and bytes. |
| Undone | Same external bytes or PC history tiles | Same native asset store | Retain while redo, saved copy or another lease exists | Old Job cancellation has no effect; restore last durable history/checkpoint; failed history persistence preserves its prior durable state. |
| Redone | Same external identity or restored native tiles | Same native asset store | Retain as for adopted | Old Job cancellation has no effect; recover durable references; restart never calls the guest. An unavailable file gives offline/unverified redo. |
| Regenerated | Fresh ID and independent backing for B; A stays at its location | Native asset store for B after B commits, with A separately owned | Retain B by its leases; A enters retirement only if references permit | A survives every cancelled, crashed-before-commit or full-disk attempt for B; a committed B recovers once. |
| Retired | Retained external directory or unreachable native tile set | Native asset store | Native custodian reclaims under the retirement rule below | Cancel of old Job has no effect; recover deferred leases and delete intents; failed removal stays charged. |
| Collected | Independent verified media tree or PC native bundle | Destination package after durable publish | Destination custodian applies its own retention, with pre-publish partials handled by the transfer receipt | Before publish cancel/crash/full disk discard private package; after publish keep the complete copy. Restart checks receipt, package identity and durable publication. |

Regenerate defaults to a new bin item or new raster layer. A user can explicitly choose which placements or
layer to swap in the same nonmerging edit. Preserve all other uses and keep A available to history at its
old ID. Source edits can mark origin stale or unknown while ordinary playback continues. Record the
operation/schema, exact package and actual local model digest, bounded replay controls and seed, execution
profile, decoded coverage and artifact root. D48's model custody stays host-owned; a recipe cannot install,
locate or substitute a model. An equal digest verifies bytes; it does not promise deterministic regeneration.

## Undo, sharing and retirement

| Editor | Native owner at the pin | Delta |
|---|---|---|
| EC | `Arc<Project>` snapshots and retained branches, with `ItemKind::Footage` holding file and sequence data. plugins-effectcraft/crates/engine/src/history.rs:27, plugins-effectcraft/crates/engine/src/session/edit.rs:164, plugins-effectcraft/crates/project/src/item.rs:48, plugins-effectcraft/crates/project/src/footage.rs:201 | Model registration and placement on Fill/post-render. Add a private prepare/swap path, including history and recovery leases. plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:647, plugins-effectcraft/crates/engine/src/render_queue.rs:961, plugins-effectcraft/crates/engine/src/session/edit.rs:52 |
| FC | `HistoryStep` holds `Arc<Project>`, and `MediaClip` holds `MediaRef::File`; pool removal evicts in-memory sources and proxies. plugins-filmcraft/crates/engine/src/lib.rs:386, plugins-filmcraft/crates/project/src/item.rs:65, plugins-filmcraft/crates/engine/src/commands.rs:1148, plugins-filmcraft/crates/engine/src/media_pool.rs:593 | Prepare import probe and placement together, buffer events and publish a single undo step. `one_undo_step` can retain partial edits. Restore same item ID and refresh relink/pool state. plugins-filmcraft/crates/engine/src/lib.rs:1409, plugins-filmcraft/crates/engine/src/lib.rs:1559, plugins-filmcraft/crates/engine/src/lib.rs:1590 |
| PC | Native history holds `Arc<Document>` with raster surfaces and layer targets. plugins-photocraft/crates/ops/src/lib.rs:32, plugins-photocraft/crates/engine-core/src/session/history.rs:22, plugins-photocraft/crates/engine-core/src/session/history.rs:90 | Prepare a new raster layer using the paste/fill path. Embedded tiles and the native snapshot carry redo. A future change touching old visibility needs explicit step visibility support. plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:726, plugins-photocraft/crates/engine-core/src/session/history.rs:185 |

Undo and redo move the native state, keeping the exact bytes while any active, undo/redo, branch, manual-save,
recovery, Save As, sharing or in-flight copy lease exists. Keep stable resolved paths or immutable anchors in
history. Closing an editor cannot release the last saved lease. If a file is deleted out of band or replaced,
redo restores the same authored item and placement as offline or identity-unverified, with ordinary Relink.
Exact verified bytes restore the original status. An explicitly accepted different file invalidates origin
verification and any dependent current-result proof. PC needs no external file to redo an embedded raster.

Use a root-local custody journal and shared lock for managed references. Register durable leases before a save
or share becomes visible; release only after durable removal or checked history/recovery pruning. Charge a
retired asset until actual unlink. The custodian can reap a PC tile after the last native owner releases it.
For external media, **Remove Unused Generated Media** can unlink only after the last lease and only if the
storage domain proves all references are tracked and the member still matches its receipt. Offer an independent
Collect for transfer, or track same-root sharing. Portable exposed files can be referenced by old hosts,
copied documents or closed projects outside this journal. Treat those instances as user-retained and surface
them in storage management; an empty local ledger cannot prove deletion safe. There is no safe automatic
expiry for an externally exposed copy. A separate OS deletion may offline every document referring to it;
the managed deletion command refuses while sharing is unresolved. Cache purge and uninstall leave native assets.

## Portable references

| Editor | What is stored and Save As | Move and second machine | Collect |
|---|---|---|---|
| EC | Stable item/asset IDs, signal, timebase and digest. Default project-adjacent `<stem> Media/Generated/<asset-id>/` ref serialized relative to saved document in normal and recovery paths, including compact JSON and XML; a chosen external root can use a rebase or explicit absolute locator. Save As shares via a new lease and preserves backing; history anchors keep the old meaning. plugins-effectcraft/crates/engine/src/cmd/file.rs:104, plugins-effectcraft/crates/engine/src/footage/doc_path.rs:146 | Move project with its media tree or Collect first. On a qualified reader playback/export requires the media and ordinary file rights; without the file use Relink. A deferred sequence shape stores ordered identities, names, count, rational rate and range; verify every member on transfer/relink. plugins-effectcraft/crates/engine/src/cmd/relink_moved.rs:200 | Stream and verify all members of managed assets. Existing Collect reads each listed file before writing, omits proxies and can serialize destination strings despite errors. plugins-effectcraft/crates/engine/src/cmd/file_more.rs:429, plugins-effectcraft/crates/engine/src/cmd/file_more.rs:499 |
| FC | Stable `MediaClip` and asset IDs, native relative file ref, full digest, signal and timebase plus optional fallback for shared/override locations. Save As rebases without altering backing or history. Support file and folder save/recovery only after both round-trip. plugins-filmcraft/crates/engine/src/doc_path.rs:132, plugins-filmcraft/crates/engine/src/doc_path.rs:204, plugins-filmcraft/crates/engine/src/folder_edit.rs:75 | Prefer the digest-verified relative member. A fallback is a locator, verified against the same root; show when used. For collected managed media, omit fallback entirely. Move the project and media tree together, then ordinary playback or exact Relink. plugins-filmcraft/crates/engine/src/relink.rs:541 | Project Manager needs verified atomic transfer of a single file per generated clip in the launch scope. Existing Collect only copies the named media file, so sequences wait. Consolidate creates a different rendition with a new identity. plugins-filmcraft/crates/engine/src/project_manager.rs:183, plugins-filmcraft/crates/engine/src/project_manager.rs:363, plugins-filmcraft/crates/engine/src/project_manager.rs:389 |
| PC | Stable raster layer ID, native surface/layout and content-addressed tiles, optional provenance. Save As writes embedded tiles in native zip/directory storage. plugins-photocraft/crates/format/src/convert.rs:126, plugins-photocraft/crates/format/src/store.rs:1168, plugins-photocraft/crates/format/src/store.rs:1252 | Move/open the whole bundle; no generated path to resolve. Linked smart objects are separate. plugins-photocraft/crates/format/src/lib.rs:245, plugins-photocraft/crates/engine-core/src/doc_path.rs:43 | The native package contains the pixels. Other linked assets need Package, with the same all-or-fail contract if a verified complete copy is requested. plugins-photocraft/crates/engine-core/src/cmd/print_cmds.rs:1737 |

Collect stages the entire new package under a private sibling receipt before any writable member, reserves it,
streams and verifies the copy and native document, syncs, and publishes by exclusive atomic directory rename.
Only the new document gets the relative refs and its own leases. Cancel before publication removes only
its private tree; after publication the complete independent package wins. On restart an installed, complete
package matching the receipt is owned by the destination; partials stay charged until reaped. No merge into an
existing destination. A second machine with the qualified native reader can open kept media without plugin,
weights or source inputs. Other live effects still have their own proof and missing-dependency behavior.

## Hard limits and arithmetic

Proposed release limits. GiB and MiB use powers of 1,024 (arithmetic). Use the lower applicable D13b r3 time,
memory, reply and staging limits; raise neither the media writer caps nor the floor through approval.

| Bound | Arithmetic and charge | User sees |
|---|---|---|
| Job | 4 GiB = 4,294,967,296 B total incremental backing (arithmetic), including simultaneous disk/host/device buffers, candidates, extra copies, sidecars and prepared recovery. One asset by default and up to four candidates in the later choice profile (counts), two queued units per output (count). Video up to 3840 × 2160 × 60 s at 30 frames/s = 1,800 frames (count); still up to 10,000 × 10,000 = 100,000,000 pixels (count), with tiled production. | Offer shows reserved and charged bytes; if it overflows, stop with no edit and offer fewer candidates, a smaller clip or still, or a smaller compatible profile. |
| Document | 12 GiB = 3 × 4 GiB = 12,884,901,888 B (arithmetic) of generated ownership and pending charges, including retained history/recovery, retired data pending removal and distinct copies. Count physical backing once in the pool; charge each sharing document its referenced extent and keep the origin owner's retired bytes charged until deletion or explicit custody transfer. | Storage list gives held versions and which saved/history references hold them. Reserve capacity before a new Job, release unused charge at commit. |
| Staging | 16 GiB = 4 × 4 GiB = 17,179,869,184 B (arithmetic) across active/abandoned staging in the host pool and also per volume. Collect may reserve up to the same cap, including document and optional dependencies. This leaves 4 GiB beyond a full document's generated quota for package overhead (arithmetic). | Busy reservations can queue within the admitted deadline; full cap reports reserved bytes and pending cleanup. An oversized Collect is refused before destination publication. |
| Volume floor | Reserve against available-to-user blocks after other outstanding reservations and the new request. Floor is max(8 GiB, ceil(5% × volume capacity)) = at least 8,589,934,592 B; base is twice the Job ceiling (arithmetic). Apply on every affected volume, including recovery. | Show volume, floor, bytes needed and bytes available. Refuse before starting or stop before further growth with no edit if another writer removes headroom. |

Serialize reservations across host processes with volume identity and a durable ledger. Book allocated and
outstanding bytes separately so allocated blocks are never subtracted twice from available space.
Reserve metadata, recovery and commit writes through qualified physical allocation or filesystem quotas.
Recheck the floor before every growth and at Keep. Stop growth at the floor and release reservations only on
confirmed removal or committed ownership transfer.
A host can fence its own consumption, while unrelated writers can reduce free space at any time. Where the
platform cannot reserve physical backing or enforce the admitted increment, withhold the writer. ENOSPC still
aborts uncommitted work, including failures reported by flush/sync. Count pending deletion and late worker/device
buffers until witnessed exit, last reader/fence and actual storage release.

Arithmetic inputs: 3840 × 2160 pixels; packed RGBA f16 with 4 channels × 2 B; 30 frames/s; 10 s and 60 s;
500,000,000 B/s sustained sink; H.264 at assumed achieved 50,000,000 bit/s and 15 encoded frames/s;
8 bit/B (counts/rates used in arithmetic). No audio, mux, filesystem or inference overhead in the comparison.
ProRes LT uses EC's estimate of 102,000,000 bit/s at 1920 × 1080 and 29.97 frames/s, scaled by pixel count
and frame rate. Actual writer bytes are capped. See
plugins-effectcraft/crates/engine/src/render_queue.rs:360

| Arithmetic | 10 s | 60 s |
|---|---:|---:|
| Frame count and raw packed bytes (66,355,200 B/frame) | 300; 19,906,560,000 B / 18.54 GiB | 1,800; 119,439,360,000 B / 111.24 GiB |
| Raw write seconds; four candidate payloads (count 4) | 39.81 s; 79.63 GB | 238.88 s; 477.76 GB |
| Raw one f16 plane, quarter at equal sample width | 4,976,640,000 B | 29,859,840,000 B |
| H.264 bytes / MiB; sink / encode seconds | 62,500,000 B / 59.60 MiB; 0.125 / 20 s | 375,000,000 B / 357.63 MiB; 0.75 / 120 s |
| ProRes LT payload estimate at ~408.41 Mbit/s | ~510,510,511 B / 486.86 MiB | ~3,063,063,063 B / 2,921.16 MiB |

Raw streaming needs 1,990,656,000 B/s at that input rate (arithmetic). Two frames occupy 132,710,400 B,
and eight across four candidates occupy 530,841,600 B before other backing (arithmetic). A full raw
clip or uncompressed f16 plane already exceeds the cap in the shorter example. At the longer ProRes estimate,
the job leaves about 1.09 GB after two raw queue units and an illustrative 8 MiB mux allowance (arithmetic).
Actual additional backing must fit; that allowance is a planning input and no codec guarantee.

Still arithmetic inputs: 10,000 × 10,000 pixels, 4 channels, 8/16/32 bits per channel, same sink, and
one illustrative encoded reservation of raw × 1.01 + 1 MiB (counts and arithmetic). Compression depends on
the image. This estimate is an admission envelope enforced on actual container/tile bytes, with a separate
charge for decoded data and native recovery copies. For native tiles the encoder may need a larger admitted
reservation within the job cap because of padding, layout or auxiliary members.

| Bits/channel (count) | Raw bytes / MiB | Raw write time / four raw candidates (arithmetic) | Encoded planning budget (arithmetic) |
|---:|---:|---:|---:|
| 8 | 400,000,000 / 381.47 | 0.8 s / 1,600,000,000 B | 405,048,576 B |
| 16 | 800,000,000 / 762.94 | 1.6 s / 3,200,000,000 B | 809,048,576 B |
| 32 | 1,600,000,000 / 1,525.88 | 3.2 s / 6,400,000,000 B | 1,617,048,576 B |

Two full float copies alone are 3.2 GB (arithmetic); use tiles and charge decoded backing with actual native
sample width. The larger still estimates set pressure cases and do not admit those bit depths at launch.

## Release profiles and native evidence

| Editor | Small launch set, subject to platform qualification |
|---|---|
| EC | Quiet opaque SDR progressive ProRes 422 LT MOV for clips; separate mono PCM WAV for sound-only Jobs. MOV encoder/mux and reader: plugins-effectcraft/crates/export/src/encode.rs:223, plugins-effectcraft/crates/export/src/encode.rs:384, plugins-effectcraft/crates/media/src/craft_source.rs:1047. WAV writer and reader fixture source: plugins-effectcraft/crates/export/src/webm.rs:394, plugins-effectcraft/crates/media/src/craft_source.rs:4749. Existing Fill PNG sequence is a precedent; defer generated sequence portability. |
| FC | Same video profile and mono PCM WAV. Encoder/mux, reader and decoder registration: plugins-filmcraft/crates/export/src/encoders.rs:187, plugins-filmcraft/crates/export/src/job.rs:341, plugins-filmcraft/crates/codecs/src/mp4.rs:361, plugins-filmcraft/crates/codecs/src/lib.rs:100. WAV writer and reader: plugins-filmcraft/crates/engine/src/voiceover.rs:253, plugins-filmcraft/crates/media/src/wav.rs:40. |
| PC | One lossless native embedded integer raster profile, RGBA with 8-bit channels (count), oriented SDR still with an explicit alpha interpretation and profile. Editor paste, tile write, read: plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:676, plugins-photocraft/crates/format/src/convert.rs:126, plugins-photocraft/crates/format/src/store.rs:1168, plugins-photocraft/crates/format/src/lib.rs:245. No external still is needed for Keep. |

Use mono IEEE float PCM at 48,000 samples/s and 32 bits/sample (counts) if both signed readers qualify.
Limit a WAV Job to 60 s (count), with 60 × 48,000 × 4 = 11,520,000 payload bytes (arithmetic).
Hold alpha/HDR movies, audio muxed into generated movies, image sequences, float/depth/matte precision
profiles, masks as active Result sources, linked PC stills and PC clips. H.264 is a delivery comparison;
no implicit conversion to delivery H.264, SDR, opaque or smaller geometry. Clip admission requires proven
native PTS/rate, orientation, channel and SDR color round-trip on each shipping target, including software
availability. Refuse a profile on targets where those guarantees or writer custody lack evidence.

## Author call

Proposed SDK sketch using the existing Job context concept, with a new media outcome helper. SDK names here
are design names. `solid_frames` is the author's generator; the host pulls bounded units and validates them.

```rust
fn run(job: &mut JobCtx) -> JobResult {
    job.return_media(Clip::sdr_opaque(Size::HD, Clock::seconds(10)), solid_frames)
}
```

Three lines, one SDK call, five concepts (counts): Job outcome, clip signal/shape, clock/range, bounded frame
producer and typed refusal/cancellation. Finish and offer are part of the call. Backpressure comes from pulling;
no author-managed queue, writer, destination, digest, selection or edit. An aligned Job supplies an explicit
source map in its clock description. Optional candidate choice adds one concept (count), a bounded choice payload
over the same call, with host seals and loser cleanup. The shorter example uses 10 s as an input count.

## Crosswalk credit

Join by committed case ID, count physical rows separately. The committed table has 300 unique case IDs
(count). XAE, XPR and XPS each have 200 physical data rows (counts). Screen for a requested generated asset
or source-bound result, and require the published crosswalk check before awarding full credit.

| Credit / status | Case IDs and scope |
|---|---|
| Full routed, count 0 ID / 0 rows | None for EC, FC or PC from this delta. |
| Full routed with named native change, count 0 ID / 0 rows | No native adoption change alone satisfies a complete generated-media crosswalk check. |
| Partial offline hand-off with named native change, count 5 IDs / 9 rows, included in the gaps below | PR098, PR099, PR100 (5 FC rows, count): atomic `MediaClip` import/placement supplies the independent clip hand-off. PC097, PC098 (4 PC rows, count): native raster Keep supports an offline inpaint stand-in; canvas-expanding outpaint waits for a separate structured edit. Original workflows still demand remote or loopback services. |
| Still gaps, EC, count 3 IDs / 3 rows | AE013 and AE015 need local model/temporal proof and qualified source-bound matte/depth; AE045 needs the qualified upscaler and fixture. EC `Footage` adoption is only an optional later hand-off for those results. |
| Still gaps, FC, count 3 IDs / 5 rows | PR098, PR099, PR100. No network service or credit for the original cloud request. |
| Still gaps, PC, count 5 IDs / 10 rows | PC002, PC007, PC097, PC098, PC109. Model-backed upscale/print and independent relight layers need their own native edits and producer evidence; PC109 also needs float reconstruction. Service workflows retain the refusal above. |

Total still gaps in the direct/derived screen are 11 IDs across 18 physical rows (counts).
Optional bakes receive zero credit (count): AE004, AE005, AE023, AE038, AE042, AE051, PR033, PR044–PR046,
PR050 and PR059. Offline WAV is no substitute for the live insert/stem cases PR077–PR081. AE079 is snapshot
delivery, PR007 is checked clipboard, PR074 starts with media, PR082 is consolidation, PR083 is a proxy,
and PC101 is layered batch export. None earns D43 coverage. PC097/PC098 are candidate-choice motivators
with no choice requirement in their checks.

## R43 disposition

| R43 finding | Delta |
|---|---|
| Native behavior · Revise | EC default name guards protect queued/protected names and may leave existing unrelated targets. Fill cleanup is best-effort until writer Keep. Disk frame key belongs at plugins-effectcraft/crates/ui-egui/src/frames.rs:2155. Clipboard sends a bitmap, with no checked bitmap-to-media engine paste found. Native solids and titles are separate constructors, and Freeze Frame retains source. plugins-effectcraft/crates/engine/src/render_queue.rs:598, plugins-effectcraft/crates/engine/src/output_guard.rs:1060, plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:341, plugins-effectcraft/crates/engine/src/cmd/edit.rs:597, plugins-effectcraft/crates/engine/src/cmd/layer/create.rs:115, plugins-effectcraft/crates/engine/src/cmd/layer/create.rs:200, plugins-effectcraft/crates/engine/src/cmd/layer_time.rs:185 |
| Native behavior continued | FC untitled Export Frame uses an empty parent rather than movie export fallback. For narration edit the old approved parent precedes the shared default. Proxy copy verifies identity where recorded; preview copy walks the folder and skips links. Saved-to-saved preview cache can change directory without moving files. PC OS bitmap anchors are plugins-photocraft/crates/ui-egui/src/app/clipboard.rs:190 and plugins-photocraft/crates/ui-egui/src/app/clipboard.rs:249. Native Content-Aware Fill offers edit/new/duplicate and reuses computation for preview. Bundle preview PNGs are distinct from tiles. plugins-filmcraft/crates/engine/src/keyboard.rs:650, plugins-filmcraft/crates/engine/src/export_tools.rs:433, plugins-filmcraft/crates/engine/src/narration.rs:165, plugins-filmcraft/crates/engine/src/project_manager.rs:425, plugins-filmcraft/crates/engine/src/project_manager.rs:478, plugins-filmcraft/crates/engine/src/previews.rs:94, plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds/content_aware.rs:86, plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds/content_aware.rs:590, plugins-photocraft/crates/format/src/store.rs:97 |
| Cases · Revise | Distinguish complete crosswalk checks, offline substitutions, optional bakes and existing delivery routes. |
| Job rule · Block | Common checked borrow under live exact-pin commit fence; source-bound current use needs its own checked Result. |
| Adapters and undo · Revise | Private atomic preparation, stable native history anchors, durable leases, exact relink roots and both FC save modes gated. |
| Failure/recovery · Block | Receipt before writes, defined renamed cancellation, exact replay after commit, atomic Collect, charged cleanup and offline redo. Explicit retirement handles orphan versions. |
| Arithmetic · Accept | Preserves baseline comparison, extends durations and still sizes. Quarter-channel claim requires equal width. |
| Fixtures and author surface · Revise | Race, storage and placement cases below. One call with five direct or six choice concepts (counts). |
| Choices/release · Block | Select profile candidates, fixed caps and floor, private custody, target-by-target qualification and an explicit release hold pending evidence. |

Eight review section dispositions are addressed in design (counts: 4 revisions, 3 blocks, 1 acceptance);
the split native behavior row adds detail. Design closure does not grant release credit for L-019.

## Falsifiers and owner decisions

| Fixture (12 total, count) | Failure that falsifies the design |
|---|---|
| A · Direct, sealed and Rasterize | Revoke or swap package after warm lookup, and separately force a miss. Any authored, cache-delivered or native-converted pixels from the invalid pin fail. Include stale/expired choice and one successful fresh consume. |
| B · Cancel after rename | Fence Cancel and commit in both orders. Cancel winner leaves zero items and no installed payload after recovery; commit winner leaves exactly one item and one Undo step (counts). |
| C · Crash matrix | Crash before receipt, mid-write, after sync/rename, during uncertain commit, post-commit before swap, and before manual save. Restart twice (count); missing committed payload, leaked definite orphan or duplicated placement fails. |
| D · Placement and target scope | Force a placement failure after probe, stale anchored placement after edit/undo, and unrelated content edits. Failure leaves no pool/history/revision side effects; unrelated work can coexist. |
| E · Undo, share and retirement | Share via Save As, undo, prune unrelated history, run cleanup and reopen sibling. Then remove all tracked leases in a closed-custody fixture and retire; any premature deletion or stranded eligible bytes fail. |
| F · Offline redo | Delete the only external file out of band, then redo. Same item and placement must be offline; exact Relink restores them. Altered same-name data must fail verified relink. |
| G · Portability | Save As, move adjacent tree, Collect into a fresh destination, hide originals, then open without the plugin or models. Cover EC portable refs, FC file/folder recovery and fallback, and PC bundle. |
| H · Collect failure | Inject copy/verify/sync failure or cancel after half the transfer; keep the original playable, preserve pre-existing user bytes, and reap partial package with the receipt. |
| I · Storage and privacy | Near-floor concurrent reservations across processes; force ENOSPC and failed removal. Try symlink swap and a second OS account; verify no unexpected reads, overwrite or premature charge release. |
| J · Regenerate and current Result | Edit source and try A as ordinary media versus current matte. Keep B as new and then by explicit swap; undo restores A. Substitute a frame or test a shifted range; current read must refuse. |
| K · Profile round-trip | Check native PTS, color/alpha, WAV impulse/channel mapping and PC tile samples, including a qualified renderer and reopen. Refuse alpha/HDR/data in opaque MOV without widening the profile. |
| L · PC embedded undo | Force failure before native swap, then Keep a new layer, remove scratch, undo/redo with visibility preference off. Original visibility and restored exact pixels must match history. |

| Owner question (3 total, count) | Recommendation |
|---|---|
| Which profiles to qualify first? | ProRes LT MOV in EC/FC, mono float PCM WAV where both readers qualify, and embedded integer raster in PC. |
| Which destination policy? | Project-adjacent external media by default, explicit durable override, private PC staging, and independent Collect for transfer. |
| Which limits and retirement policy? | Adopt the fixed cap/floor trial and allow managed deletion only with provably closed custody. Display held portable files and treat them as user-retained. |

Unverified: implementation of private D47 sinks and durable native journal/leases, filesystem durability,
physical reservation and ACL behavior, memory and codec costs, color and time round-trips, FC folder recovery,
portable proof issuance, model/operator/license coverage and every fault fixture. Source anchors are evidence
of existing reader, writer and native edit entry points. No app, build, encoder, guest or fixture ran.
