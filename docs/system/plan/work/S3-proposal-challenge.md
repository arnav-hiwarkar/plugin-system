# S3 · First-kit proposal review

| Proposal | Verdict | What the lead should carry forward |
|---|---|---|
| X46 · Install off and require consent | **Overstated** | Fresh installs are already required to land off. Add an early Kit check of the inactive install and activation boundary. Exercise real approval at Trust and E2. Keep synthetic decisions inside isolated host fixtures. `permissions.md:14–35,1241–1246`, `roadmap.md:68–74`, `tooling.md:1290–1296`. |
| X47 · Durable macro and expression references | **Redundant** | The chapters already require durable links, lane retirement and checked remapping. Make those acceptance tests for each feature that writes such links. Specify standalone recording only when that format is offered. `document-api.md:81–106,1122–1134,2373–2379`, `persistence.md:546–565,570–589`, `permissions.md:747–755`. |
| X48 · Shared native shot fragment in the first kit | **Overstated** | Reject the first-kit craft-libs addition on this evidence. The FilmCraft adapter can reconstruct both clocks from native fields. Qualify an editable return separately using the existing native fragment contract. `document-api.md:725–736,1353–1358`, `persistence.md:1265–1289`, `plan/work/CP3-shared-features.md:37–48`. |
| X49 · Typed bounded reply between plugins | **Redundant** | The gate already requires a typed output schema, validated values and cumulative limits. The SDK still needs an author-facing binding when this route is offered. Treat it as completion of the existing contract. `permissions.md:1493–1518`, `adapter.md:428–438`, `sdk.md:2090–2108`. |
| Rule K · Three host text routes and a new Finder | **Overstated** | Decide the first-view input policy and the host-filter Finder. Bound rows and one-shot text questions already exist on paper. Limit the rule to direct UI input and account for every affected control, including collection rename and token search. `ui.md:517–540,555–558,1961–1976`, `sdk.md:2112–2129`, `plan/work/CP1-ui-features.md:9–28`. |

**Source snapshot.** All paths starting at `docs/system/` use plugins-home commit
`92621e3951a70d96ce8fdd6ea3928034989b42fc`. Paths below are relative to `docs/system/`
unless an app or kit pin is named. Read the line references with
`git --no-lazy-fetch show 92621e3951a70d96ce8fdd6ea3928034989b42fc:docs/system/<file> | nl -ba`.
This snapshot includes AM2. For Q16 use the decided plan and Q1A directly because the chapter
amendments were held for RV1. `plan/work/AM2-applied.md:3–23`, `plan/LEDGER.md:200–209`.

## X46 · Move the earliest proof of install-off forward

**Source.** The clean kit `7c9c70be34e1`, `crates/ext-store/src/store.rs:154–175,197–202`, writes the
legacy **package ID** into the enabled set of every compatible app. Its PhotoCraft test asserts that
flag at `crates/ext-store/src/store/tests.rs:112–118`. The baseline contains two crates and rejects
nonempty permissions at `crates/ext-core/src/manifest.rs:174–176`. The dev
loader and test harness that use manifest permissions are at archive `68bd8c3e27f5`,
`crates/plugin-host/src/lifecycle.rs:376–394` and `crates/plugin-host/src/testing.rs:765–773`.
The archive CLI programs approval at `crates/cli/src/store.rs:108–120`. These are store and
archived loader observations. `plan/work/G3-author-loop.md:14–44`.

**Paper.** A fresh production file install has no entry decision. A user can Enable a grant-free
entry after a disclosure. App and profile decisions are independent. Updates have their own
continuity checks. The developer link and watcher can stage bytes. The ordinary CLI and headless mode
use the live coordinator. X33 applies to every real approval surface. The existing negative
matrix already tests stale decisions, other app and profile grants, dev reload and headless.
The gap is when the Kit gate must show those properties. Require the Kit fixture to demonstrate
staging and admission preconditions. E2 already requires the first real install-off and Enable
check with Trust. `ui.md:1423–1432,1593–1614`, `permissions.md:1693–1699`,
`tooling.md:974–978,1020–1033`, `roadmap.md:68–74,79–80`, `plan/README.md:33`.

**Counterexample and falsifier · hypothesis.** An isolated headless app test provisions an explicit
synthetic decision for a host-supplied fixture. It must be able to run a changed-output golden without
the production decision surface. Use the same fixture digest in two app offers. Install it from a
file in a fresh store, reopen, and observe verified installation with both entries off. Without an
eligible decision, the ordinary CLI, headless runner, dev watcher and fixture request aimed at the
ordinary profile must yield zero initializations and zero production decisions. Give the isolated
test host its own explicit decision and require its output marker. At E2 Enable only in the approved
app and profile using X33's protected surface and check that the other app and profile stay off.
A missing verified installed record fails a do-nothing store. An unchanged sample fails a
do-nothing guest. A decision or initialization on an unapproved production path falsifies the gate.
Permission family **none** for the grant-free fixture. Enable is still a host decision.
`permissions.md:29–44,1241–1246`, `tooling.md:1290–1303`, `plan/work/P1-authority.md:120–140,209–218`,
`plan/work/K1-permissions.md:124–129`.

## X47 · Use the identity rules already in the chapters

**Source and paper.** G1's extracted resolver changed a name target after rename and name reuse,
and changed a numeric target to an ordinal after deletion. Its exact ID control held on rename and
failed on deletion. Those are lookup tests, with no live reuse finding. The app seam is `resolve_layer`
in EffectCraft `c365cc90aa69`, `crates/engine/src/cmd/params.rs:108–146`. The replacement path is
`doc.save_link` and `doc.resolve_link` with a lineage, kind and generation. A host lacking durable
identity withholds fixed links. Expression plans already keep unresolved links, use a typed authored
field and remap copied hops. The param ledger forbids semantic ID reuse and requires a typed mapping
or repair before an upgrade can strand an active link. A label rename must therefore keep resolving.
`plan/work/G1-authoring-ways.md:51–67`, `document-api.md:81–106,1117–1148`,
`persistence.md:546–565,570–589`.

The remaining standalone format question is how to record **fixed target** versus **current
selection**, and how to bind the exact plugin implementation or review a replacement. Existing
macro rules already require inert arguments, exact command identity and live authorization.
Q16's four-field frame carries the placement through native storage. Fixed references to native
objects and lane semantics belong to their typed records. X9 keeps the per-request compute
`Plan` out of author storage. `permissions.md:747–755`, `document-api.md:2373–2389`,
`plan/work/G1-authoring-ways.md:63–67,102–105`, `plan/work/Q1A-preservation.md:5–9,138–158`,
`plan/README.md:29,43`.

**Counterexample and falsifier · hypothesis.** Record a fixed macro targeting a layer with no
placement and a contextual macro using the current selection. Rename the fixed layer and give its
old name to a selected twin. Save and reopen. The two replays must edit their respective intended
layers. Delete the fixed layer, use its old numeric value as a viable ordinal, then replay against
a branched history and a second lineage. Require zero edits and zero history on each stale fixed
step. Also upgrade a linked placement to a new digest that removes its lane and adds a same-label
decoy. Refuse the upgrade until explicit repair or detach. On acceptance retain the retired curve
and verify undo restores the original link and keys. A fallback to the twin or decoy falsifies
coverage. A no-op leaves both layers unchanged and fails the positive replays. Use authorized
`document.read` and `document.edit`. A saved link confers neither.
`document-api.md:99–106,1127–1134`, `persistence.md:579–589`, `permissions.md:747–755`.

## X48 · The clock evidence fits in the FilmCraft adapter

**Source.** FilmCraft `05825bc05f5a` already serializes `start`, `duration`, `source_in`, speed,
reverse, `frame_hold` and `hold_filters` on `TrackItem`
(`crates/project/src/track.rs:63–95,112–115`). `source_time_at` and `effect_time_at` read those
fields (`:194–218`). `move_items` changes start and `move_edge` adjusts source In on a reverse
out-trim (`crates/edit/src/lib.rs:586–605,732–734,794–813`). FilmCraft supplies `effect_time_at`
to its renderer (`crates/render/src/lib.rs:580–595`). The planned adapter already gives the
clip's key lanes that clock. The generic native fragment already carries native projections,
owner closure, placement order, time and units. Its readers must validate clocks and use a
checked remap or preserve the nested identity space. `apps/filmcraft.md:378–399`,
`document-api.md:725–736`, `persistence.md:1265–1289`, `plan/work/Q1A-preservation.md:138–154,170–174`.

**Measured · adapter-only counterexample.** Four scratch Rust 1.99.1 tests passed. They used
the pinned FilmCraft clock bodies, `src_of` and `move_edge` with stand-in types. Across the six
CP3 pairs at eight ticks per pair, displayed media agreed at **48 of 48 ticks** and effect time
differed at **42 of 48 ticks**. In the adapter model, two constant or signed unit-slope maps came
from the existing native fields. Move the start by **12 ticks** and trim the out point by **1 tick**.
Across 16 forward and reverse cases with and without holds, the model and native functions matched
both original clocks at **112 of 112 retained ticks**, and the model excluded the cut tick.
The fixture distinguishes a media-only map and a reverse trim that changes duration alone.
It checks one held in-trim and refuses a non-unit rate. This is a timing calculation with no
shared fragment codec, editor, saved-file reload, keyframe renderer or plug-in instance.
Prior probe and source scope in `plan/work/CP3-shared-features.md:37–48`.

EffectCraft `c365cc90aa69` currently uses `Layer::layer_time` for the effect stack and its import
path imports selected intrinsic effects only (`crates/project/src/layer.rs:703–719`,
`crates/render/src/pipeline.rs:820–842`, `crates/interchange/src/import.rs:556–576`).
A FilmCraft hold with a frozen effect clock still needs a destination representation that offers
the same result. A new shared codec by itself supplies no such representation. Qualify supported
mappings per direction. Refuse or offer explicit flattening for a mapping that the receiving host
cannot reconstruct. Keep the first writer proof on the X5 equivalent-input path. Use Q16 for
native retention and the existing versioned native fragment for exchange. A guest
`transfer.offer` carries an approved projection only. Permission family **none** for the native
copy, with both hosts enforcing document policy. `persistence.md:1265–1300`,
`plan/README.md:28,41,43,57–63`.

**Counterexample and falsifier · hypothesis.** Run the existing native fragment through
EffectCraft → FilmCraft → EffectCraft. Use the FilmCraft adapter as the sole interpreter of FilmCraft
retime fields. In FilmCraft without the package, move the shot, trim one frame from its out point,
then save and recover it.
On return require the edited span, correct ordered owners, both distinct opaque records and asset
digests, fresh outer IDs and the two independently expected keyed samples once the original pin is
enabled. An archive that simply returns the original leaves the old span and fails. A display-only
map gives the wrong keyed sample. Refuse an unknown reference that crosses the retained closure.
The shared-contract claim would merit reconsideration if this route loses a named datum both readers
can represent and the existing fragment cannot carry it without a new shared invariant. Failure due
to an unsupported EffectCraft clock is a destination limitation. Full bilateral qualification is open.
`plan/work/CP3-shared-features.md:41–48`, `persistence.md:1271–1295`.

## X49 · Complete the SDK binding for the reply already specified

**Paper.** D152 and the gate already require exact exposed version, input and output schemas,
the caller's declaration and ceiling, every intermediate generation, and validated typed values
under one cumulative budget. The host adapter already routes the reply back to the original waiting
operation. `Dispatch::execute` returns `Result<O::Outcome>` in the cited lines. That generic
host outcome supplies no author-facing provider reply. The shown `Command::run` returns
`Result<()>`, and `CommandCx` lists no public nested call. Complete that binding when offered.
Generate the caller and provider shapes with their effect resolver. Leave ordinary commands with
unit results. The X42 single-registry proposal is open. Runtime wire validation remains necessary.
Use the host mailbox rule and existing call limits. `decisions.md:171`,
`permissions.md:1493–1518`, `adapter.md:428–438`, `document-api.md:2336–2352`,
`sdk.md:2090–2108`, `engine.md:1543–1550`, `limits.md:66–73`,
`plan/work/K1-permissions.md:9–17`, `plan/LEDGER.md:255–257`.

**Counterexample and falsifier · hypothesis.** In the EffectCraft L2 command adapter, B calls A
and uses a typed reply of 7 px to move its authorized target. Repeat with A retired after a valid
reply and before B commits, then reinstall identical bytes. Require the previous draft to be
discarded. Exercise an invalid schema, an over-limit result and a result carrying a foreign handle.
Each invalid result must fail before exposure and leave the layer and history intact. Also require
a denial at bind for missing caller declaration. Fresh approved calls returning 7 px and 11 px
must each move the exact layer by the returned amount in one undo group. A unit reply or do-nothing
provider leaves it unmoved and fails the positive. The SDK route is `missing:bound-command-call`
and `missing:typed-provider-reply` at this snapshot. The app seam is EffectCraft `c365cc90aa69`,
`crates/engine/src/session/dispatch.rs:54–60` (`execute_checked`) with the root's declared
`document.read` and `document.edit` as applicable.
`plan/work/CP3-shared-features.md:13–23`, `document-api.md:2336–2345,2381–2389`,
`permissions.md:1493–1518`.

## Rule K · Make the Finder's query host-owned

**Paper and source.** `ui.bound` already commits through the host and sends no widget event.
`AskText::new` already returns a committed `Answer<String>` through `CommandCx::ask`.
A new host filter would keep its query in the host. Only the command question of these three
routes delivers a string directly to the guest. A later authorized read may still read a committed
document value. The existing Finder uses `ui.search` and builds `.name_contains(&self.query)`
in guest state despite its host-backed list. Its replacement is genuine new work. The reported
150 ms debounce is the chapter's behavior for search changes. It establishes neither preedit
delivery nor a measured turn count. C3's WordCraft and DesignCraft source traces expose stale
preedit surviving undo or text bound directly to guest state. `ui.md:521–531,555–558,1961–1976`,
`sdk.md:2112–2129`, `plan/work/C3-ui-seams.md:102–117,120–146`.

**Narrower policy · hypothesis.** In first-kit direct view input, keep the draft, focus and
composition host-owned. Withhold guest-facing free-text widget events and chord claims until the
per-host stale-preedit test passes. Include `ui.tokens` queries and text-bearing rename and
cell edits in that audit. Make Finder's `missing:ui.filter` a host-owned predicate on
`ListSource::doc` under the existing `common::Names` / `document.read` offer. Retire action routes
when filter, scope, membership or revision changes. The final selected-row action requires its
own `document.edit`. This changes chapter routes for canvas `Key` and `Text` and `Tool::key` if it
also applies to tools. The owner should set that scope explicitly. A host-owned filter cannot
cover arbitrary guest-computed rows or custom search behavior from the evidence in CP1. X40
requires the `missing:` prefix until the operation is specified. X33 separately protects consent.
`ui.md:517–540,834–848,922–926,1915–1921,1987–1994`, `sdk.md:3619–3627`,
`plan/work/CP1-ui-features.md:169–193,215–234,381–386`, `plan/README.md:33–35,81–83`.

**Counterexample and falsifier · hypothesis.** In WordCraft `286aa1442625` with its pinned
craft-libs `823197fcff9e` text resync (`crates/ui-contract/src/contract/text.rs:1077–1082`),
start a new composition after a prior field commit.
Invoke a host undo that changes its bound value, then deliver the delayed IME commit. The
composition must retire even if the next edit action could carry a fresh revision. Run the same
trace in DesignCraft `3352c3c78dcb` with `crates/ui-egui/src/menus/keys.rs:37–46,91–97`.
On the Finder exercise a real
Japanese query and verify the correct names appear with zero guest filter turns. Recycle the old
selected screen row and release a queued Hide action. It must leave both rows visible.
A fresh selection and Hide must change exactly the intended row with one undo. A no-op filter
leaves the full list, and a no-op edit leaves the intended row visible. Guest query or preedit
delivery, a stale commit or a wrong-row edit falsifies the proposed boundary.
`plan/work/C3-ui-seams.md:20–28,102–146`, `ui.md:1987–1994`.

## Decision check

No proposal requires reopening X3, X4, X5, X9, X10, X12, X23, X33, X40 or Q16 in the scope above.
In particular the clocks remain work inputs under X3, and unchanged entry bytes under X5 establish
equivalent offered behavior without implying document interchange. Macro records leave the
X9 author representation decision with Q17. Narrowed activation and text routes retain the
X33 host review protocol. The pending Finder filter and guest command call remain marked
missing under X40. X48's added native codec would expand Q16's scope and needs independent
evidence. `plan/README.md:24–43`, `plan/LEDGER.md:204–210`.

Five verdicts, including two existing contracts and three overstated proposals. Four isolated
clock checks passed. API 4 host execution, the native saved round trip and IME behavior in a
running editor remain unverified.
