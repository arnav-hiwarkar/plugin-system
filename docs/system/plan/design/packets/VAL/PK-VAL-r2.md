# PK-VAL-r2 · Validity and output routes, closing set

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-VAL-r2, file written 09:01 UTC, sha256 of the
> original `9fe69cf1ac9b7bad…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 08:58 RV-PK-VAL · w5/RV-PK-VAL/RV-PK-VAL-final.md · d7d5c32fb58c1427 · Revise; 7 of 10 vote
> lines votable now (timed media, history, models, adoption, reuse, recovery, rollout). B2: FC web OPFS export passes
> guard at fs.rs:365 then writes unchecked at opfs.rs:98; B1 reserved handle truncated in place (output.rs:95–105). 3
> over-refusals have smaller fixes. Leads: refuse affected work on reserved handles and OPFS; smaller rules; witness
> signature, verified-content handle cache, encoding tag table. PK-VAL-r2 queued for next seat. **Delivered, not
> accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

2026-12-15 · PK-VAL-r2 · gpt-6.3-astra Medium · Archbox · design · plugins-home 1ac31f9
EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f · PhotoCraft f488dbacd4bb
source reading and arithmetic only; nothing built or run
Verified SHA-256 inputs follow. Case IDs loaded as a set (count 300).
0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445  PACKETS.md
0bcc05c1246992d562ab90c28a67f74367199dfe6857f0e54013f26c20fcee54  D40-validity-rule-r2.md
a597d5d082a778992228acc46ad7a7dbbe66cf4a533a61d4656829305a41a080  D47-output-routes.md
3472462fbe0f328d7a4f5e5d7359be52e6fbbed5766754ca4e5d129da2c14cd8  D48-model-custody.md
480df39ce970bfd70101b2c707fc1ce499805f35125b38ddf8c175ff941a106f  R38-simple-base-review.md
661a577f6b03e7d268ae2ee3026f31126aec0296a4e1b3d80542d207ef7c44e6  R40-validity-review.md
5c431df34803226f80ad99e8efdc0e566cf4fd0a477805a6645e4489a66cee16  R40b-validity-r2-replay.md
e81522afdacbc813544f869a81f9b048ae5b78bbc3a1e873ca0256b5d1aa6b59  R43-generated-media-review.md
d620a85654610ed55db652fe91963fda2052d5b5e863aedc9a628d0a64712ce8  R47-output-routes-review.md
f7262343d78596029155bfdbc422c9dc88089f1059a61daec2417e410781be10  R48-model-custody-review.md
8bac66d584568315d25e6e06caf292c11d4d7cd779098e55908214deb4d0a21a  SINK1.md
0beb0cc3c2e1fa00bdd3597d6c6e073e3394f276780e0f30027e08a8a2bbce23  SINK1.tsv
2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23  cases.tsv
1e734bea7c1c0a83dfea1bc8d5860e986f88d5ebabf0ae74a109a6dec3172c90  PK-VAL-final.md
d7d5c32fb58c142765e0876aa1e259ec02d97119b7b3a8ef56f274a6020ef7e3  RV-PK-VAL-final.md

**Vote on revised scope. Block release credit.** A correct digest cannot authorize an irreversible write.
Require independent completion evidence and a fresh serialized commit at each use. Keep unproved paths closed.
D04 revision 2 remains the baseline. These are proposals for the leads, with no new plugin permissions.
For D20 and D22 persist editable records, exact pins and authored data. Derived bytes alone have no authority.
Persist durable owner namespace and high-water with references. Advance evaluation revision on edit and undo.
Check record head and recursive inputs before checkpoint. Never attach to a reused number on recovery.

SINK1.tsv counts by editor give 96 + 74 + 102 = 272 rows (arithmetic). Failure categories give
68 earlier + 49 unfiltered + 2 empty = 119 suspect routes, plus 151 unknown and 2 errors (arithmetic).
These are route counts, not reproduced failures. D47 codes R refuse, V view, K cache, S save, M live audio
and O explicit bypass govern affected work only. Unresolved required plugin dependence refuses current use.

## Which results qualify

Proposed for first release, 2026-12-15. D40 r2 controls identity. D47 adds mandatory checks at use.
R40b:189–217 and R48:149–170 require these replacements in D40, D47 and D48 together.

| Conflict | Binding decision | Deciding fixture |
|---|---|---|
| Missing time | For timed EC and FC, require observed PTS and unique indexed occurrence. Refuse missing, ambiguous or neighbouring rows even with matching pixels. Explicit still domains need no synthetic time. | Duplicate PTS, delay the second callback and return the first. No current frame or cache entry. |
| History | V alone may hold an independently verified prior screen image of this placement in this open document with its real time and persistent stale badge. Recheck original pin, rights, model and backing on each presentation. Clear on loss, replacement or revocation. No persisted preview as authority. | Scrub while late, then revoke. Hold then clear. Sampling, capture and delivery never read the hold. |
| Missing model | Clear affected viewer, name missing dependency. Remove EC automatic input display and PC model-missing hold. Offer explicit undoable bypass as a new recipe. | Restore weights alone with package absent. Still unavailable. |
| Model change | Declared name and whole-pack SHA-256 inside package root. Actual resource encodes model tag, length and that raw digest from immutable leased bytes. Require both plus entry grant and qualified backend. | Install B beside A. A stays selected. Repin explicitly to B, then forbid A hits. |
| Adoption | Direct Keep, variation Keep, Rasterize and retained filters require the same atomic authorized native swap. Only detached authored values survive producer loss. | Revoke between file completion and swap. No edit, even on retry. After swap preserve authored bytes, without promising identical exports. |
| Live paths | Default to named immutable snapshot. Decline promises of latest-at-commit unless mutation is excluded through commit. | Swap source after staging. Only a snapshot-labelled job may finish. |

Observed fallback at plugins-effectcraft/crates/media/src/craft_source.rs:2059–2060 and
plugins-filmcraft/crates/codecs/src/gop.rs:1099. Neither nearest result proves requested identity.
At plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:216 and :284 a warm surface avoids
refresh and None can unpack children. Abort before fallback for required filters, including multi-layer children.
Preserve live pins on editable copies. R43:244–270 separates origin from active result authority.
Kit and editor owners must change together. No guest receipts, network permission or implicit rebind.

## Enforce at the exit

Proposed replacement for D47:25–57. Kit owns comparison. Each editor has one safe output crate owning
payloads and concrete destinations. Only that crate depends on the kit internal issuance interface.
Check resolved dependency edges including feature unification, reexports and all target variants in CI.
Forbid unsafe code in crates naming Checked or sinks. Separate audited platform bridges never receive Checked.
Raw OS calls remain trusted. No safety claim against dishonest native code.

Private with_checked takes an opaque candidate ID and a host-issued single-use ticket. Look up both internally.
Bind backing generation, ordered proof, document incarnation, snapshot, revisions, reader, target identity,
operation, coverage, cancellation, authority and qualification epochs. Resolve expensive evidence off-lock
on frozen inputs. Serialize the final comparison and irreversible operation with all invalidating changes.
Consume the ticket once. Revoke first means no commit. Commit first means no recall. Never wrap generations.
Cross-process rights need the same serialized owner or disable that route. Live audio has the exception below.

Internal signature uses impl for<'g> FnOnce(Checked<'g,T>) -> Status with a fixed owned status enum.
Construct inside a fresh invariant scope with PhantomData<fn(&'g ()) -> &'g ()> and PhantomData<*const ()>.
Guard stays private. No public closure, future, clone, serialization, deref, view, slice, path or raw handle.
Only fixed synchronous P publish, K cache and A adopt consume by value. K returns Status::Cached(WorkId).
Compile-fail return, static store, nested brand swap, scoped thread, shared reference, async return,
construction, raw copy and arbitrary writer. A synchronous body can still block or run an executor internally.
Audit the fixed bodies for reentry and blocking. Lifetime syntax alone cannot exclude these.

Queue only opaque work tied to a leased backing. Reissue locally on dequeue and every later use.
GPU submit under guard, retain through fence, map privately, verify every band before a new checked use.

WorkId is opaque and confers no authority. CI confines affected texture copy, mapping and readback APIs
to the output crate, including wrappers and feature variants. Reject a UI copy via the egui render state.
Permit GPU display. V holds can only be presented. Deny even an internal request to sample a hold.
Other native editor readback outside these audited routes is outside the guarantee.

For M queue only completed, verified blocks tagged with the stream epoch. Publish a new atomic epoch on
every relevant invalidation, including cancellation, seek and revocation, before acknowledging the change.
The single fill callback per stream compares the block epoch with an acquire load at final fill.
On mismatch or underrun fill silence and report a gap without waiting. Never lock or allocate there.
One in-flight callback buffer per stream (count) can escape if revocation follows that load.
Already submitted device audio cannot be recalled. Offline delivery refuses gaps and uses ordinary P.

Async work writes private staging only. Sync the staged file before entering the guard.
Serialize only final comparison and atomic rename for file publication. Sync the directory afterwards.
Report post-rename sync failure as published with uncertain durability. Never retry as an unpublished job.
After each await require fresh validation before handoff. Disable routes lacking a synchronous commit.
No raw worker reply before checked send. Recheck on local receipt. External send is irreversible.
Reject destination changes. Multi-file publication needs one atomic container or directory switch, else refuse.

Observed FilmCraft branches bypass path replacement. A cloned handle at
plugins-filmcraft/crates/export/src/output.rs:28–31 can also be truncated in place at :95–105.
Reject affected output_file at planning before caller reservation or frame zero and again at entry.
Never reopen by path. At plugins-filmcraft/apps/filmcraft-web/src/fs.rs:366–379 the write queues,
updates memory and returns success before plugins-filmcraft/apps/filmcraft-web/src/opfs.rs:98.
Reject affected OPFS destinations before queue, memory insertion or hook. Keep editable-only recovery
separate from affected output. Never credit a coalesced write as success for a superseded recovery job.

R47:17–95 reports 14 sites (review count) without a unique enumeration. Its table also marks intermediates.
The following supersets those corrections. IDs are review ordinals. Arrows identify required gates,
including proposed replacements where the actual platform commit remains unproved.

| Row | Replace or extend to |
|---|---|
| EC1 | plugins-effectcraft/crates/ui-egui/src/frames.rs:2187 → separate K disk :2195 and P viewer submit |
| EC9, EC13, EC53 | sample, roto and pcraft decode → failed evidence or K, then recheck downstream P/A. Never bless zero or None |
| EC21 | plugins-effectcraft/crates/engine/src/home/templates.rs:909 write_user → staged poster commit |
| EC29 | plugins-effectcraft/crates/engine/src/render_queue.rs:751 → worker postMessage, receiver and download dispatch separately |
| EC41 | plugins-effectcraft/crates/ui-egui/src/app/playback.rs:82 → device fill handoff including scrub |
| FC1 | plugins-filmcraft/crates/ui-egui/src/frames.rs:1525 → worker send, K receive and monitor submit |
| FC9 | plugins-filmcraft/apps/filmcraft-cli/src/main.rs:611 → move :613 offline check before write, revoke during private .await staging, expect no rename or success |
| FC21 | plugins-filmcraft/crates/export/src/pipeline.rs:319 → checked encoder input and FC25 including GPU finish |
| FC25 | plugins-filmcraft/crates/export/src/output.rs:46 → refuse affected output_file before frame zero. Path only, private stage and guarded rename. :67 memory dispatch only |
| FC29 | plugins-filmcraft/crates/ui-egui/src/source_playback.rs:274 → actual device fill including scrub |
| FC45 | plugins-filmcraft/apps/filmcraft-web/src/opfs.rs:98 → editable-only recovery write, separate guarded restore |
| PC1, PC5, PC9 | propagate transparent fallback, conversion or omission as failure for required work through S5 |
| PC17 | clipboard plan → internal swap and plugins-photocraft/crates/ui-egui/src/app/clipboard.rs:171 OS submit |
| PC25, PC49 | menu builder → actual merge swap. Dialog preview → V presentation |
| PC45 | plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:1567 → remove raw callback, gate atomic writer |
| S1 | plugins-filmcraft/crates/engine/src/lib.rs:299 → desktop rename. plugins-filmcraft/apps/filmcraft-web/src/fs.rs:365 → refuse affected /opfs/ paths. Guard memory insert :371 and hook :377 separately |
| S3, S4 | plugins-effectcraft/crates/engine/src/render_queue.rs:497 → plugins-effectcraft/crates/export/src/out.rs:26, :58 private create/write then rename. :48 memory only |
| S5 | plugins-photocraft/crates/io/src/lib.rs:1439 → native bundle commit or encoded export rename, separately |
| PC shared | plugins-photocraft/crates/automation/src/files.rs:241 → routes 248, 249, 261 check reply or file individually |

Add R47:133–158 sites (count 5). Preserve SINK1 route IDs. No claim of complete coverage.

| Site | Gate |
|---|---|
| plugins-photocraft/crates/ui-egui/src/home_recent_ui.rs:256 | V open-document Home submit |
| plugins-photocraft/crates/ui-egui/src/canvas/navigator.rs:75 | K at :125 and V CPU or GPU submit |
| plugins-photocraft/crates/ui-egui/src/panels/channels_panel.rs:234 | V channel submit |
| plugins-photocraft/crates/automation/src/files.rs:65 | S at bundle commit including :84 and optional full composite |
| plugins-filmcraft/crates/engine/src/lib.rs:303 | P no-clobber commit for write_file_new including processed WAV. Audit all callers before enabling |

Keep SINK1.md:106–114 unresolved device, drag and LUT cases closed for affected work.
Check stale badges on route 102. Disable capture of held frames. No new guest API or permissions.

Correction to R47's caller count. A textual match can be a test or definition. Trace real branches instead.
plugins-filmcraft/crates/engine/src/interchange.rs:46 and
plugins-filmcraft/crates/engine/src/transcript_export/mod.rs:163 require P for affected WAV and transcript.
plugins-filmcraft/crates/engine/src/commands.rs:5892 uses the in-folder variant for project data under S.
Both desktop variants reach plugins-filmcraft/crates/engine/src/lib.rs:366. Guard atomic_write_new's
exclusive publication. On web guard memory insertion and hook dispatch separately at
plugins-filmcraft/apps/filmcraft-web/src/fs.rs:371, :377, :391 and :395. Exclusive OPFS already refuses.
If both operations must succeed together and cannot, decline the affected route before either.

## Issue evidence only on completion

Proposal for D40 r2:15–159,217–235 and R40b:61–188. Count 7 guest fields in order are domain, producer,
implementation, messages, sources, resources and parents. Keep D40's 16 native fields (count) in table order.
Use SHA-256 over versioned domains. Proposed v1 uses little-endian u32 tags and u64 byte lengths per field,
u64 element counts, exact schema-width scalar bits, UTF-8 byte strings, unique maps sorted by encoded key,
reduced i64/u64 rationals with positive denominator and typed references by table tag and u64 ordinal.
Frame arrays in order including repeats. Distinguish absent, successful value and typed error code.
Reject unknown, duplicate, noncanonical, excessive, trailing or cyclic input before admission.
First release contract freeze belongs to the kit qualification owner. Require the v1 numeric tag table,
bounds and independent golden byte and SHA-256 vectors for guest and native nodes before freeze.
Include absent versus zero, typed failure, repeated operands, sorted keys and rejected duplicate keys.
Missing vectors or a divergent encoder block reuse credit.

Kit frames only declared offer, demand, signal, clock, controls, state and read answers in actual call order.
Native owners bind hidden dispatch, sampling, transforms, composition and host-only interpretation in native
nodes. Hold guest packet constant and flip alpha handling or opacity. Guest may hit, final composite must miss.
Require fresh isolated Wasmtime instances, fixed order, deterministic growth success up to reserved maximum,
failure above it, canonical arithmetic NaNs and no ambient reads. Reservation failure aborts before invocation.
Jobs with session reads stay live-only. No guest-supplied evidence. Missing record means missing.

Adapter independently plans every required occurrence and ordered operand from the target snapshot.
Private producer consumes a unique live submission token plus its own successful completion object.
Private producer signature
`fn complete<T>(token: Submission<T>, done: CopiedAndCorrelated<T>) -> Result<Witness<T>, Failure>`.
Only the completion path constructs done after successful copy and correlation. Verify matching submission,
generation and backing before minting. No public constructors, Clone, Copy or deserialization for these types.
Consume the witness by value once into immutable evidence. Forward that evidence on subsequent checked hits.
Reject mixed submissions and failed copies. Compile-fail witness reuse and adapter construction.
No API taking a requested identity and arbitrary pixels. Token indexes actual rooted read, stream, indexed
access unit, session and decode generation. Resolve reordered output by proven decoder correlation plus
returned timing and interval. Reject duplicate consumption, ambiguous equal times, wrong duration, retired
sessions and incomplete coverage. Check every bracket operand and weight. Bind actual quality, layout,
signal, output extent, executor, ordered selected parents and immutable backing identity at completion.
For stored bytes verify length and content root before use. For resident work require a sealed allocation
generation and completed fence. No mutable aliases. Compare expected against observed before K and at use.
New conversion, crop, rotation, readback or retry needs a new child proof or independently planned branch.

Observed at plugins-filmcraft/crates/platform/src/videotoolbox.rs:127–148 the callback ignores returned timing
and uses submission refcon. Mint only after successful copy and correlation. Carry the witness through
plugins-filmcraft/crates/codecs/src/gop.rs:992 instead of reconstructing want_pts. Key by occurrence too.
At plugins-effectcraft/crates/media/src/craft_source.rs:2512–2521 preserve absence before conversion.
At plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:255 and :644 separate native unknown
from required failure before insertion. Rebuild nested children even before a decoded-composite hit.

Package verifier binds actual immutable module, assets and entry to the instantiated executable handle.
Key executable handles by verified package root, module digest, entry and exact engine profile.
Verify the handle's immutable binding against the plan before invocation. Evict on mismatch.
Record that handle's identity on successful invocation. Inject a stale B handle for A with equal output.
Reject even when output hashes agree. Model owner stages under size and memory limits, verifies format, graph,
exact weight grant and versioned consent, then atomically installs verified backing and metadata.
Lease the same bytes across inference and commit or verify a fresh immutable acquisition in each process.
Removing eligibility advances authority even with a lease. Reject replacement between hash and use.
No trust in read-only mode, path or first-load hash alone. Qualification cannot prove a dishonest issuer.

Source owners in D40:117–135 resolve original, proxy, LUT, face chain and recursive linked sources.
Unresolved → acquiring → rooted immutable snapshot or failed. Invalidation advances generation, discards late
completions and returns live bindings to unresolved. Acquire on first bind, changed hint, watcher signal,
refresh, reopen, relink, return to live and each new export. Independently schedule recurring background
full revalidation for active live bindings even with equal hints. Coalesce for the same binding generation.
Edits alone reuse the named frozen snapshot. No per-edit or per-frame hash. Between validations promise
only that snapshot. Unverified live display is provisional under V, never authority for current delivery.
A missed signal can leave provisional pixels indefinitely if validation stalls. On completion compare roots,
invalidate changed descendants and rebind only against the current generation. Require coordinated exclusion or
immutable filesystem snapshot for stable capture. Never infer stability from a copy or descriptors alone.
Hash full bytes on acquisition. Arithmetic at estimated 1 GB/s decimal, 40 GB ÷ 1 GB/s = 40 s per traversal.
A separate serial copy at that rate makes 80 s. Avoid per-frame acquisition by naming the frozen snapshot.

First release allows only process-local trusted proofs. Disk bytes need a retained in-process proof and
matching hash. Restart, foreign seals and changed builds recompute. Authored values remain portable.
No cross-build or portable equivalence service. This deliberately loses R40b's conditional upgrade hits.
Use exact engine, native operation build, numeric mode and device/driver identity. Unknown GPU identity
means no reuse. Keep actual CPU recovery separate. Exact pin and authority still required for fresh work.

Portable and upgrade reuse disabled pending separate review. No compatibility declarations to issue or withdraw.

## Native behavior before rollout

D47:337–358 and R47:186–205. Count 9 H bundles. R47 lists 8 visible and 1 partly visible (counts).
Treat all as potentially visible. Count 0 whole bundles safe as behavior-neutral changes.
Before plugin work land only characterization tests, preserving actual timing alongside existing values,
distinguishing native-unknown from required failure internally, and unused staging primitives with failure tests.
Keep existing formats and outcomes in that preparatory step. Each editor owns its rows and release notes.
Run every pair without plugins first. Require baseline success parity including decoded values and history.
Proposed behavior changes below need separate approval and rollback by disabling affected routes.

| Patch and evidence | No-plugin fixture and decision |
|---|---|
| EC a plugins-effectcraft/crates/media/src/craft_source.rs:2512 | Real zero versus absent PTS and nearest earlier. Preserve native preview availability, never label stand-in exact. Strict delivery change needs review. |
| EC b plugins-effectcraft/crates/effects/src/plugin.rs:707 | Native analysis success versus injected failure. Preserve normal output. Surface failure separately from missing-slot change. No previous buffer may become proven. |
| EC c plugins-effectcraft/crates/export/src/out.rs:26 | Preexisting target, success replaces once. Disk full mid-write leaves original and no success. Approve extra disk use and changed failure behavior. |
| FC a plugins-filmcraft/crates/platform/src/videotoolbox.rs:127 | Reordered distinct callbacks versus duplicate times. Compare CPU references on Mac. Preserve native playback, measure misses before switching. |
| FC b plugins-filmcraft/crates/gpu/src/lib.rs:674 | NV12 CPU recovery succeeds versus download failure. Require actual CPU provenance or visible failure. Check native mix with unavailable insert separately. |
| FC c plugins-filmcraft/crates/export/src/output.rs:46 | Complete MXF set versus final sidecar failure. No partial visible set or early truncation. Reject unsupported group destinations before work. |
| PC a plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:255 | Unknown imported PSD filter preserves input and existing diagnostic behavior. Native known failure stays distinct. Never infer native unknown from missing plugin ID. |
| PC b plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1081 | Empty native cache, valid refresh versus failed refresh. Approve abort with unchanged layers and undo stack where content_pixels previously ran. |
| PC c plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:1417 | Existing name collision still stops before writing. Fail later scale or precompose after clean preflight. Require no partial set. Existing folder semantics may preclude atomicity. |

For affected exports preflight pins, grants, resources, capacity and destination before frame zero.
On interruption identify failed frame. Offer same-session resume only from private complete checkpoints after
fresh authorization, unchanged closure and independent verification. Drop unverified chunks and restart codecs
without a valid resume boundary. Purge on required deletion, cancellation or session close. Never expose staging.
For client monitors and full screen always show an unavailable slate on failure. Interactive V only elsewhere.
Always attempt native autosave of editable data, authored values and exact pins, independent of render failure.
Strip affected derived previews and caches. Require incompatible readers to reject unsupported live records.
Fail activation if recovery cannot preserve edits. Report storage errors and retain last good recovery.
Never export marked playback gaps. Explicit delivery failure preserves target. Historical bytes already released
to third parties remain outside editor control. Recheck affected routes after native changes before activation.

## Paper replay

R38:69–103, R40:57–117, R47:159–173 and R40b:120–163. Arithmetic 15 + 10 + 10 + 6 + 2 = 43 rows.
Assume honest complete native plans, retained same-process evidence, current rights unless changed,
and stable snapshots where stated. Accept means eligible for fresh binding. F means reject the attempted use.
Disabled routes earn no implementation credit. IDs below are local to the named reviews.

| Case | Input and expected result under the proposal |
|---|---|
| R38 S1 | Same ID, different package or old ticket after reinstall → F actual pin or epoch |
| S2 | Equal-stamp LUT overwrite → provisional V until revalidation, F after changed root |
| S3 | Font substituted → F resolved face chain |
| S4 | Same descriptor, new media → F after independent root, provisional V meanwhile |
| S5 | Pooled memory carries state → F profile |
| S6 | Change order or growth, vary NaNs, interrupt → F unqualified execution or cancellation. Canonical arithmetic NaNs only |
| S7 | Job reads session state → F reuse even with recorded answers |
| S8 | Equal digest, different unauthorized entry → F reader binding |
| R38 R1 | Change unread tap within declared window → F valid miss by design |
| R2 | Trim undeclared span → accept unchanged packet |
| R3 | Trim same source support → accept chunk after reader projects cut |
| R4 | Localize message → accept same typed code |
| R5 | Grant unrelated command → accept unaffected entry |
| R6 | Write receipt outside PC params → accept unchanged authored projection |
| R7 | Duplicate placement → accept equal recipe with fresh owner and rights |
| R40 1 | Change linked grandchild behind identical embedded bytes → F before decoded child hit |
| 2 | Swap EC proxy in place → F full root even with identical metadata |
| 3 | FC relink matching ends, different middle → F full reader root |
| 4 | Update OS face → F newly resolved face. Old immutable session remains valid for itself |
| 5 | Change driver or device → F GPU closure, no automatic CPU substitution |
| 6 | Promote preview → F grid, quality or coverage |
| 7 | Revoke A, install B, Rasterize or retain then ORA → F warm and purged. No child fallback, swap or export |
| 8 | Undo and reuse number → F stale owner. Allocate namespace high-water outside history, remap edges on uncertain recovery |
| 9 | Replace upstream record → F ordered parent identity or rights |
| 10 | Ambient clock or locale → F reusable profile |
| R47 1 | Map displayed GPU hold → F output readback, CI rejects UI copy. Other native readback outside guarantee |
| 2 | Generate Navigator, Channels or Home thumbnail after loss → F K/V, clear |
| 3 | Revoke before clipboard submit → F. After submit OS copy outside guarantee |
| 4 | Copy revoked proxy or preview → F K and P even on file copy |
| 5 | Feed preview ticket to writer → F target, operation and independent export check |
| 6 | Native fallback returns input → F missing required completion. Lying producer still outside proof |
| 7 | Seed PSD from restored rendition → F untrusted serialized evidence |
| 8 | External reader opens previously authorized sidecar → outside guarantee. No new unauthorized publication |
| 9 | Older reader ignores stale mark → omit affected renditions and require rejection of unsupported records or disable save-dependent feature |
| 10 | Revoke during async stage → F after CLI .await before rename, no success. Disable unguardable download and OPFS output |
| R40b 1 | In-place A to B equal stamps → live A provisional at most, F current and export after rooting B |
| 2 | Rename B over A → reopen, F A for new live and export. Prior frozen A job may finish |
| 3 | Coarse network time, missed watcher → provisional V until background full pass, F A for live and export. No stable view means refuse |
| 4 | Growing file beyond captured end → V prior extent only, F latest live and export until stable complete capture |
| 5 | Relink identical copy → pending F, then accept live and export after full root, interpretation and rights |
| 6 | Restore identical A over B → pending F, then accept retained A for live and export, F B |
| RV B1 | Affected proxy with reserved handle → F before reservation or frame zero. Inject already open sentinel file at entry → F without truncate, write or path retry |
| RV B2 | Affected /opfs/x, revoke after generic S1 check, drain queue → F even without revoke. Error, no queue entry, memory change, hook or OPFS bytes |

Observed B1 chain at plugins-filmcraft/crates/engine/src/proxies.rs:761, :301, :506, :149 and :242.
Refuse before reserve_unique_path. A check only at encoder creation leaves a visible reservation.
B2 rejects a guard at fs.rs:365 alone. Run an allowed memory-only control and an ordinary desktop path
control. Expect exactly one authorized publication each (count). Revoke during CLI staging at
plugins-filmcraft/apps/filmcraft-cli/src/main.rs:611 and preserve the old target after resumption.

Arithmetic 8 + 10 = 18 stale eligibility refusals. Of 7 R38 valid cases (count), 6 accept and 1 misses.
R40b's additional valid controls change under this narrower policy. Moving a folder with equal roots,
unrelated edits and returning to full can hit within process. Machine moves and editor upgrades recompute.
These predictions do not count independent exploits, installed behavior or cache-hit rates.

## RV-PK-VAL disposition

Closed in design text only. Count 3 required changes closed, 0 refused. First release awaits independent
review and installed checks. No additional author code or permissions (count 0).

| Request | New rule and owner |
|---|---|
| 1 closed | FilmCraft refuses affected reserved handles before reservation and affected OPFS before dispatch. Guard remaining memory and hook separately. File guard covers comparison and rename only. K returns Status::Cached(WorkId). See FC25, S1 and B1–B2. |
| 2 closed | Source owners reacquire on signals and background passes with provisional live display. Audio owners compare epochs at fill with one in-flight buffer excluded. Output owners confine presentation readback by CI while keeping display. |
| 3 closed | Private producer consumes a correlated copy and submission once in complete. Kit keys executable handles by verified root and execution identity. Kit qualification owner supplies v1 tags, bounds and golden vectors at first release contract freeze. |

The leads can vote on the design. No claim of complete route coverage, measured cost or device behavior.
Editor owners must verify the actual callback concurrency, buffer size, queue effects and publication ordering.

## Vote sheet

| Decision | Proposed | Alternative | Installed editor check owed |
|---|---|---|---|
| Timed media | Require observed PTS and row | Permit independent untimed witness | Reorder duplicates and remove callback time |
| History | Authorized in-session V only | Missing-build historical viewer | Revoke during scrub and capture |
| Models | Exact package and immutable model lease | First-load path verification | Swap same-name pack during inference |
| Adoption | Atomic checked native swap | Detach at file creation | Revoke before direct Keep and warm or cold Rasterize |
| Output | Private branded use plus guarded commit | Borrow at enqueue | Revoke during CLI .await before rename and before worker reply |
| Reserved handles and OPFS | Refuse affected work before reservation or dispatch | Stage then copy | Proxy sentinel and revoke on /opfs/x |
| GPU and audio | CI confines readback to output crate. Atomic epoch at fill, one buffer excluded | Disable display and mute affected audio | Revoke during fill, check next buffer and capture during hold |
| Reuse | Process-local exact execution | Portable and upgrade equivalence | Compare restart cost and inject mislabeled executable |
| Source | Signal-driven acquisition and background full checks, provisional live view | Rehash on every edit | Equal-stamp rewrite and growing-file export |
| Recovery | Save editable data without affected previews | Persist quarantined renditions | Crash restore and older reader behavior |
| Rollout | Split all H bundles | Land together as hardening | Run each no-plugin pair and check target, history and display |
