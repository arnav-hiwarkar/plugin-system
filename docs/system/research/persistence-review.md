# Saved documents across readers and failures

Pass 17 reviewed the design at `98ecc37` through D167. [D168–172](../decisions.md)
amend [persistence](../persistence.md). A user should be able to edit a title in a
project with a missing effect, save, and recover the exact effect later. An older editor
must be unable to destroy it by opening the file, restoring a branch or pruning backups.
The tests below separate what existing libraries did from what future hosts must prove.

## Reader examples

Rechecked local lockfiles and immutable source objects against the [baselines](../../redesign/BASELINES.md)
and [format trace](../../redesign/pair/formats.md). All paths below start at the named repository.
The proposed version numbers still need reservation at the consuming pins.

| Reader | App revision → craft-libs revision | Isolated result on Linux |
|---|---|---|
| Archived EffectCraft | `fd39adc29334` → `8fa4db64a9bb` | `ecproj-format` accepts schema 2, rejects 3 and duplicate schema |
| Current EffectCraft | `c365cc90aa69` → `842aedc3b7fd` | Same three results |
| Archived FilmCraft | `d409bd8a87f7` → `33fb95c71896` | `fcproj-format` accepts 19, rejects 22 and 23 as too new, rejects duplicate schema |
| Current FilmCraft | `05825bc05f5a` → `51ae85bca957` | Accepts 19 and 22, rejects 23 and duplicate schema. Record splitting also rejects 23 |

Compiled the four original format library sources in temporary offline crates. For EC
call `Head::read` on `{"schema":2,"craft_plugin":"sentinel"}`, repeat at 3 and with
two `schema` fields (2 then 3). For FC call `decode::<Value>` on
`{"format":"filmcraft.project","schema_version":19,"project":{"craft_plugin":"sentinel"}}`,
repeat at 22 and 23, call `detect_bytes` with 22 and 23 together, and at the current pin
call `ProjectRecords::split` at 23. The current FC generic reader kept the marker at
19 and 22. These are small envelope probes. The marker is deliberately outside the
old grammar. Header acceptance or a generic JSON round trip says nothing about the
app's typed save. The [earlier probes](../../redesign/pair/experiments.md) found field loss.

**New reader, old file.** The two EC lines share a schema. At `fd39adc29334`,
`crates/project/src/{lib.rs,layer.rs,plugin_data.rs}` also save project and layer maps of
plugin ID to key to encoded bytes. Give the project and a layer the same key with different
bytes and no live effects. A schema-only dispatch into the clean project type can discard
both. Capture before repair and keep both owners. Compare `session/edit.rs::edit_inner`
and `item.rs::same_content` at the current pin. Ignoring a private byte there can turn
a real edit into a no-op before the writer ever sees it.

At kit `68bd8c3e27f5`, `crates/plugin-adapter/src/saved.rs` compares digests only when
both exist and `SavedRefs::record` can substitute installed metadata. Two instances
with different pins need two records. In `crates/plugin-host/src/plugin.rs:894,1124`
the old migration uses the interactive budget and main instance. That would let session
history affect a conversion. Neither that call nor `lifecycle/migrate.rs` (store import)
can recover missing identity. Use [inert legacy capture](../persistence.md#15-old-documents).

**New reader, later payload.** Put a known placement 41 beside placement 42 with
record version 2 and payload `AP8=` (bytes 00 ff) in a supported native envelope.
The version-1 kit cannot parse 42. Preserve its header, payload, owner and all possible
dependencies when editing 41. A required output through 42 blocks. A copy needing to
remap unknown references fails unless an intact nested identity space can travel.
The same payload marked version 1 is malformed. Refuse editable input. A higher
*native* version instead takes the native newer-file route before either projection.

### Other ways an older build can lose data

| Pinned source | Counterexample and required boundary |
|---|---|
| [FilmCraft](../apps/filmcraft.md) `crates/format/src/project_folder/{recovery,checkpoint}.rs` | Restore a newer historical item into a clean live cut. Check both headers before extraction. `load_checkpoint` reads an index separately, then inserts item pairs into a map. Reject duplicate keys there before insertion. Folder layout 3 alone cannot protect a detached checkpoint. |
| FilmCraft `crates/engine/src/autosave.rs:702–730,1162–1186,1225–1249` | A crash between replacing `snapshot.fcproj` and `session.json` can pair different revisions. A stale session lacking that snapshot can be removed recursively. Separate the new recovery root. `AutoSaved` precedes optional primary write. Never treat the first receipt as the second. |
| [FigCraft](../apps/figcraft.md) `3edf3755897f` → `6086036ba1ad`, `crates/format/src/{compact/decode.rs,lib.rs,version_store.rs}` | The v1 reader checks a version, but failed branch decodes can be skipped. A v1 root and a sole v2 placement in a branch can leave an editable partial archive. Require a v2 root as well as versioned branch members. Test eager and deferred images. |
| [WordCraft](../apps/wordcraft.md) `286aa1442625` → `823197fcff9e`, engine `io.rs::open_by_content`, shared `crates/docx/src/read.rs:166–173` | Unknown ZIP goes to the Word package reader. Without an office document relationship it seeks `word/document.xml`. Exclude both in the new native ZIP. The separate desktop recovery scanner in `recovery/desktop.rs` reads numbered JSON snapshots, can fall back to an earlier one and prunes on subsequent writes. Give the new format an independent root. |
| [MaterialCraft](../apps/materialcraft.md) `66008fcf601f`, `crates/formats/src/project.rs:113–116` and `crates/ui-egui/src/autosave_versions.rs:26–41,58–159` | The old editor requires exactly one root SBS member. Layout 2 has none. Yet the cleanup code counts numbered archives by ZIP footer and directory signature. It can prune a layout it cannot open. Isolate the new history even for the same saved path. |

For the last case compiled the original `copies`, `has_recovery_footer`,
`directory_matches` and `prune` functions in isolation with the pinned maximum of 50.
Used two small uncommented ZIPs, `1.mcraft` containing only `package.craft.xml` and
`2.mcraft` only `package.sbs`, plus `3.mcraft` truncated to two bytes. Both complete
ZIPs counted. The callback recorded candidate paths without deleting anything. At keep
one it selected the first file. At keep two through fifty it selected none. This checks
cleanup on container shapes only. Neither sample is a qualified project.

### A preset in the second host

Install the same glow in EC and FC. Leave FC off at first. Save a portable preset in EC
with animated radius at relative frames 0 and 12 in a 24 fps clock. Import the inert asset
in FC. No enablement, instance or edit follows. On an authorized Apply to the same pin at
frame 100 in a 30 fps slot, with both slots using elapsed seconds, expect new destination
keys at 100 and 115. Keep the speeds in pixels per second. Reopening FC needs no EC file.
Undo FC without changing EC. Repeat with a key one source frame from zero. The exact target
position is 101¼. A whole-frame-only target must offer an explicit conversion or refuse.
If rounding merges distinct keys, refuse the collision. With only a different build in FC,
require a [separate conversion](../persistence.md#one-upgrade-plan). This exercises
preset exchange. It supplies neither a live composition link nor project interchange.

## After the file changes

The same fault needs different handling at the two `craft-atomic` pins. Compiled the
original Linux library sources offline with their tests in temporary crates. Start with
an existing file. Introduce `PermissionDenied` only in the test filesystem's directory
flush after a real rename. Reread the destination independently.

| Pin and test | Returned | On disk immediately after the call |
|---|---|---|
| EC `842aedc3b7fd`, injected in the temporary `Faulty::sync_dir`, `atomic_write_custom` with no retry | Success. The implementation ignores this result at `crates/atomic/src/lib.rs:362` | New bytes and no stage |
| FC `51ae85bca957`, original `a_failed_folder_flush_after_a_replacement_is_reported` | Error with `written_but_not_flushed` | New bytes and no stage |

All five FC tests selected by `folder_flush` passed, including create, unsupported flush,
anchored write and recovery-copy cases. Neither a generic success nor an error proves
the old file survived. Do not enable the optional non-atomic copy fallback for a guarded
save. The [save protocol](../persistence.md#save-outcomes) requires backend evidence for
the claimed durability. The probes establish no power-loss guarantee and do not show
that every app route uses these functions.

## Acceptance matrix

These are required tests. Use the actual public commands and an independent reader.
Capture the exact app, format, kit and package revisions, carrier and route, source and
destination heads, asset set and hashes, owner and lane diff, dirty revision, undo and
redo groups, grant generation, guest entry counts, operation ID and result at each cut.
Compare original payload bytes separately from decoded equality. Verify after restart.
Keep private evidence in the test host. Never write approvals into a portable fixture.

Run R01–R06 on **every applicable route** in [the carrier inventory](../persistence.md#14-per-app-format-work),
including Save As, autosave, recovery, history, templates, collection and independent
worker reads. For a route lacking representation require refusal before write. Record
a missing route with evidence. No positive credit for an unexecuted route. Zero guest
calls, migrations, grant changes and plugin-directed I/O during every open or restore.
Use a title-only edit as the unrelated change. A refused edit adds zero undo groups.

| ID | Input and action | Required observation |
|---|---|---|
| R01 | Same-schema sentinel through legacy typed rewrite, then repeat with protected version | First expose the known loss on the affected EC and FC controls. Old reader must refuse the protected edit or expose read-only rendition only. Source hash unchanged. |
| R02 | New reader opens ordinary legacy and archived EC with duplicate owner-local key | Native built-ins survive. Recover two distinct inert values. No inferred digest, path lookup or automatic conversion. First incompatible save retains the verified original. |
| R03 | Supported native carrier, version-1 placement. Repeat with absent, Off, revoked, different digest at same version, newer only, exact approved | Six distinct availability diagnoses. Same authored bytes after title edit. Only exact approved can run on later admitted demand. No implicit update. |
| R04 | Supported native carrier, future frame beside a known lane. Edit known lane then try remapping copy | Preserve the complete unknown closure. Refuse an unsafe remap. No successful final output dependent on unknown semantics. |
| R05 | Independently inject duplicate native header, duplicate item or placement ID, malformed known payload, frame over limit, live tag under old schema | Each refuses before repair or map insertion can erase evidence. No replacement, head advance or pruning. |
| R06 | Valid frame but required page missing, then corrupted, then restored by exact digest | Keep reference and missing status, no invented bytes. Block dependent final without qualified rendition. No complete archive receipt until closure verifies. |
| R07 | FC old live cut plus newer historical item, detached checkpoint or mismatched snapshot metadata | No unchecked extraction, mixed restore or stale path adoption. Old cleanup cannot remove new generations. |
| R08 | FG branch-only placement, WC ZIP and desktop recovery, MC layout 2 and retention one | Old build cannot rewrite the artifact or prune its new recovery root. New build recovers all owners and history-only assets. |
| U01 | Change only one private byte, repeat, undo, redo, save and reopen | Exactly one initial edit. Repeat adds none. Restore each exact image, invalidate dependent outputs, retain leased assets. |
| U02 | Convert the [animated diameter](../persistence.md#one-upgrade-plan) plus a muted key with indexed colour | One approved group. Half values and speeds, same time, influence, mute, palette ID and key IDs. Undo without old install and redo without converter restore exact records. |
| U03 | Same version on an unlisted build, unverified predecessor, ambiguous row, incompatible link, wrong channel or absent required Wasm member | Each blocks the proposed conversion. No speculative guest call or silent default. A well-formed direct host-only rule needs no guest. |
| U04 | First candidate ready. Second traps, exceeds fuel, times out, fails a span or quota, loses approval or is cancelled | Discard the whole batch. Original pins, page leases, revision and undo unchanged. No newly reachable asset. |
| U05 | Merge preset omitting size, Replace with one selected channel, Job from A completes after A → B → undo to A | Omitted lane untouched. Only selected channel replaced. Late write refused despite unchanged source and restored digest. No old cursor revival. |
| C01 | Peers move distinct keys to separate free ticks, then to one tick. Deliver in both orders | First union survives if otherwise valid. Second conflicts as a group. No duplicate tick or silent overwrite. |
| C02 | Offline inverse after peer changes x → y → x. Peer touches only one member of a batch | Both inverses refused intact. A disjoint peer change survives valid undo and redo. Reconnect without write IDs cannot authorize either. |
| C03 | Upgrade versus old-state edit, replay on a peer without plugin, merge two widget choices at capacity and one over | Retain conflicting candidates. Replay accepted groups once with no code. Recompute public tally or show stale. Reject oversized union intact. |
| T01 | Paste the same native fragment twice into a nonempty project, then edit only the second copy | Two fresh remaps and independent edits. Shared immutable pages survive removal of the source. No inherited approval. Widget copy obeys D134. |
| T02 | Send identical paths twice with separate reviews. Replay first ID, then reuse it with altered payload | Two distinct offers permit at most two releases. Replay returns status only. Mismatched reuse refused. No source deletion. |
| T03 | Cancel before release, crash after consume before exposure, reject destination before adoption, lose reply after commit | Respectively zero releases, spent without delivery, spent without edit, one recoverable edit. No automatic retry. Undo and redo cannot unspend. |
| T04 | [EC preset in FC](#a-preset-in-the-second-host), exact, fractional, colliding and unavailable build | Exact times 100 and 115 with new destination IDs. No silent rounding, collapsed keys, upgrade, cross-document undo or inherited activation. |
| F01 | Fail encode, backup, independent reread or base comparison before switch | Previous head and recovery pointer unchanged. Unsaved edit survives. Competing write gives conflict and preserves both candidates. |
| F02 | Lose switch reply, inject post-rename flush failure, advance editor revision before save returns | Unknown until reconciled, visible with durability warning, or earlier saved revision with newer edit dirty respectively. No blind retry or cleanup. |
| F03 | Recovery copy succeeds, primary fails. Separately commit edit then fail file two in an existing-folder set | Keep recovery and dirty edit. For all-or-none restore only attributed changes under guard. For per-item keep completed items. Unknown ownership blocks compensation. Document undo leaves files alone. |
| F04 | Interrupt after each immutable member, journal write, switch, acknowledgement and before pruning. Repeat after web eviction | Restore one verified revision or explicitly offer an older copy. Never mix generations. Eviction without a surviving copy leaves no recovery claim. |

## Bounded checks

These calculations exercise the proposed rules independently of host code. Boolean grids
include inactive inputs, so counts describe assignments and have no frequency meaning.

| Check | Reproduction and result |
|---|---|
| U02 | Cubic controls `a,a+u,b+v,b` with endpoints independently in {32,48,96,128}, offsets in {−8,0,8}, parameter 0 through 1 in sixteenths. Halving values and offsets gave exact half output in all 2,448 samples. Keeping offsets failed 1,888. At fixed duration and influence, offsets scale with speed. |
| U05 | Vary matching package ID, installation, digest, target, input stamp, approval, scope and live generation independently. Of 256 assignments, dropping digest and generation admits three extra writes including one with the right digest after undo. |
| C01 | Two occupied ticks in increasing order among five. Move each independently to a previously vacant tick in both delivery orders. Of 180 orders, 60 collide. |
| C02 | Three possible scalar values, initial plus three successive changes, first local then two peer writes. Equality alone admits 12 stale inverses in 24 histories. Accepted write identity admits none. |
| T03 | Vary review, live authority, consume acknowledgement, exposure, destination validity, commit, adoption acknowledgement, undo and retry. Consumption wins on review plus live authority. Exposure also needs consume acknowledgement. Of 512 assignments, 120 spend without adoption and eight adopt. Two lose the adoption reply and retry. Resending would risk a duplicate. |
| T04 | For source and destination frame rates independently in {24,25,30,48,50,60}, test source offsets zero through one second inclusive. Compare the reduced rational position to the whole-frame representability test before applying the anchor. Of 1,458 positions, 575 are exact frames and 883 fractional. Rounding to nearest with ties up collapses 273 adjacent pairs. |
| F02 | Vary approval, base, backup, encoding, closure, switch, acknowledgement, flush, current revision and primary destination. First six required for visibility. Of 1,024 assignments eight lose the switch reply after replacement, four acknowledge without flush and only one permits clearing dirty state. |

Keep [EC026](../needs/checks/effectcraft-workflows.md) on checked corner tracks and stamped
analysis, [FC022](../needs/checks/filmcraft-workflows.md) on complete archive dependencies,
[FG092](../needs/checks/figcraft-workflows.md) on conditional poll undo and
[WC008](../needs/checks/wordcraft-workflows.md) on citation identity through restore.
[MC081](../needs/checks/material-workflows.md) needs a supported archive and parameter
round trip. A static path receipt cannot supply the surface preview in
[VC093](../needs/checks/vector-workflows.md). These checks change no product grade.
All host-level rows remain open, including power-loss, real collaborating clients and
cross-process handoff. The library probes and arithmetic cannot qualify an adapter.
