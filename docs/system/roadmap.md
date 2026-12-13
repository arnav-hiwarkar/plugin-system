# Delivering API 4 across the Craft suite

**No implementation gate has passed.** Establish [Base](#first-dependency-graph) with a
fresh native control. Make a wrong EffectCraft frame fail the test.
Then prove one installed effect in EffectCraft and FilmCraft, followed by one offline checker
in WordCraft and DesignCraft. Expand to the other 18 hosts by shared behavior. The
[migration ledger](migration.md#10-ordered-migration-steps) gives file owners and tests.
Its numbers identify work, while the dependencies here set the order. The
[completed review programme](work-plan.md#record-of-completed-work) records design evidence separately.

## Who owns each change

| Repository | Responsibility | Independent review |
|---|---|---|
| K · `plugins-craft-extensions` | Wire, SDK, engines, gate, kind drivers, compute, shared plugin UI and local store. Own the author CLI, conformance subjects, shared package sources and synthetic fixtures. | A second implementer compiles a consumer and a rejected example. A boundary reviewer tests denial below the SDK. Check that the dependency closure excludes distribution. |
| L · shared craft-libs changes | Generic carriers, format gates, origin tracking, gestures, accessible UI and ownership primitives in [adapter §9](adapter.md#9-shared-changes-made-once-in-craft-libs). No kit dependency. | A format reviewer runs old and new readers. A UI reviewer uses each consuming frontend. Verify the actual resolved sources. |
| Each app | Its adapter, native model and edits, undo, presentation, clocks, writers, startup, headless driver and target offers. EC owns the [17 new ports](migration.md#6-port-the-17-reference-packages). | A domain reviewer supplies independent expectations. An operator checks the installed file in the packaged app, including a deliberate fault. |
| `plugins-home` | Decisions, workflow IDs, proof requirements, status and links to exact evidence | An independent reviewer compares the claims with the recorded candidates, including refusals and exclusions. |

The eleven app mirrors use `plugins-<app>` in [BASELINES](../redesign/BASELINES.md).
For L, identify the authorized library worktree and destination before editing. The local
`plugins-craft-libs` snapshot is evidence, not a dependency override. A shared change must
land before consuming apps move their tracked library pins. Use only registered writable
project branches. WordCraft and the ten [study hosts](apps/provenance.md#revision-ledger)
need separately authorized writable targets. A missing target blocks that app and any
pair claim needing it. Continue independent preparation. The launcher and catalogue own
no core work.

### Work allocation

One writer carries a kit change through EffectCraft at the exact kit revision, with an
independent reviewer and a proof operator. Keep the two changes in one unit under
[Rules 23–24](../../RULES.md#agents-and-process). Repeat the affected EC proof when
another app needs a kit change. Keep app-specific behavior in that app. If EC cannot
exercise a new kit feature, record its missing proof and leave the feature open.
During E0 the reader and FilmCraft reviews can proceed read-only. Give a second writer
a separate project and disjoint paths only when there is
review and machine capacity. Serialize shared registry, format, generated files and lock
changes. Keep one writer per candidate and at most three active writers including anyone
editing during integration. Reserve the interactive slot for one app at a time and run
benchmarks on a quiet machine. Follow [machine limits](../../RULES.md#checks-and-machines).
A blocked hardware case remains open.

For each unit record the workflow and disputed invariant, writable paths, candidate bases,
failing control, available reviewer and proof destination before starting. Require a second
independent specialty review for authority, unsafe boundaries, recovery or real-time changes.
Review the actual integration trees, including conflict resolutions. Do not queue more
changes behind a failed shared contract. Reproduce the failure in its first consumer.

## First dependency graph

The table names delivery gates. Codes E0–E8 and F0–F5 refer to the
[paired fixtures](../redesign/pair/queue.md). Use the current [contracts](README.md#find-the-right-contract)
and the order below where that study differs. In proof records qualify the test name,
for example delivery E1 for package inspection and [adapter E1](adapter.md#7-conformance)
for element fallback. Run host prerequisites separately. A reader
investigation can start before a format change exists. It cannot pass preservation on its own.
Bring the step 33 runner to each host before its first code proof, including E3 and F0.
Extending that runner to every output is a separate L1 requirement.

| Gate | Requires | Writer → independent check | Exit and failure control |
|---|---|---|---|
| Base | — | Integrator → build reviewer | Match [clean and archive refs](research/delivery-review.md#which-tree-is-being-tested). Record every workspace, actual lock, feature, loader, writer and sink. Save a native control and existing failures, including any GPU skip or EXR race. |
| E0 | Base | EC driver → app operator | In a private profile save, close and reopen a native project with a fresh result. Wrong pixels, reused output, absent control and unavailable claimed device must each fail. Test ordinary recovery outside control mode, including a missing effect. |
| D-read | Base | L and host format owner → recovery reviewer | Trace save, copy, repair, autosave, history, cleanup and prior readers. Reproduce same-schema field loss in EC and FC. Reserve versions only against the actual implementation pins. |
| R | Base | FC adapter → render reviewer | Identify every stack consumer including direct byte output, quick exports, frame writers and sidecars. Exercise a built-in on a clip and below an adjustment. Account for source-only paths. |
| A | E0, D-read, R | EC and FC render owners → imaging reviewer | Step 13. Before an app guest runs, drive one private Rust operation through an EC layer, FC clip and FC adjustment. Detect pass-through, skipped tile, stale result, misplaced mask and missing input over black and white. |
| Kit | Base | K with EC fixture → SDK and runtime reviewers | Steps 1–8 and the pin, build and inspection tools from 33. Generate bindings and inspector data from wire. Reject a wrong phase, invalid span or member. Stop initialization and execution, retain charges through unwind, recover capacity. Exercise authenticated immutable cache hits, changed bytes during load and no disk reuse. X46: in the new host store a file install is Off in every app it names; only an approval through the activation boundary, or synthetic decisions built by an isolated test host, makes an entry Active; production builds cannot construct those decisions. Check that the resolved graph and activation path have no catalogue or expiring trust dependency (X57). |
| Preserve | D-read | L and app → prior-reader operator | Step 15 per host. Pass C9 and applicable [R01–R08 and save cuts](research/persistence-review.md#acceptance-matrix) before L0. Keep unknown closure through unrelated edits. Refuse unsafe old writes and isolate new backups from old cleanup. |
| Trust | Base | L, K UI and app → accessibility reviewer | Resolve [pin conflicts](research/delivery-review.md#host-lock-inventory). B0 renderer and B1 verified input precede approval. Exercise D3 with assistive activation, injected events, layout reruns, stale sheets and attempted guest overlap in floats and deferred viewports. Prove exclusive input and unobscured host presentation. Restore a missing mount without reviving authority. |
| Draft | A, Preserve, Trust | K and each video app → history reviewer | D-write and B5-core before placement edits. Test typed writers and private generated controls. Cancel leaves history intact. Autosave, observers and export see the committed base. Exercise state-only undo and a delayed displayed action whose transaction base returns after undo, redo and cancel. Require zero edits from the retired action. Require U01–U05 before upgrades. |
| E1 | A, Kit | K and EC → package reviewer | Include a code-free preset, spatial plan, custom kernel and an understood history entry outside the first offer. Pack identical locked inputs twice. Compare the content index and archive. Inspect with zero execution. Refuse duplicate keys and changed bytes without disturbing the prior installation. |
| E2 | E1, Preserve, Trust | K and EC → authority reviewer | Steps 9–12 and local window actions from 23. Use [exclusive startup](research/delivery-review.md#which-old-behavior-needs-a-new-test). Install off. Enable only the preset at L0. Explain withheld code, cancel another activation, reopen offline and remove without restart. Advance UTC past every expiry and reopen offline: the approved preset still applies with the same decision, grant and slot bytes (X57). A build that disables the entry or drops its data fails. If the owner adopts O13, test named-feature expiry at E3 with an entitlement-reading guest: a named feature before the cutoff, `None` after, repeated at dependent handoff including warm results; a free run started a minute before the cutoff completes, a dependent run held past it retires. Catalogue expiry is tested at the catalogue gate, certificate expiry at native qualification. Reinstall off before E3. |
| E3 | E2 | K and EC → runtime reviewer | In a private candidate separately enable a pure entry. Prove guarded sample execution, denied siblings and independent mutable state across entries, documents, projections and grant generations (D117). Seed a private marker and verify it never appears under weaker authority. Revoke during a wait. Discard the result and retire the instance. |
| E4 | E3 | K compute and EC → imaging reviewer | Step 14 and the coverage part of 19. Compare separate graph and custom-kernel dispatches with the same reference and writer contract. Qualify fusion or a custom route against matched end-to-end work. Derive halos and reject an undersized-halo control before accepting the tiled result. |
| E5 | E3, Draft | EC adapter → project reviewer | Steps 15–16. Apply twice, duplicate, reorder, key, undo and redo. Save, reopen absent, resave and restore. Reject retargeting a neighboring placement. |
| E6 | E4, E5 | EC render owner → compositor reviewer | Exercise the stack. Change the second placement and source revision at equal size and time. Compare warm with cold output. At unchanged revision revoke before fill and separately after a warm hit before sink handoff. Require no stale insertion or delivery. |
| E7 | E6 | EC writers → output reviewer | Step 17. Extend the headless runner to every sink. Preflight nested inputs. Exercise viewer, CLI, still, queue, direct encode and forced decline. Detect skipped output. Revoke before broker handoff and require no new file, sidecar, success or import. Repeat after handoff under D192. |
| E8 | E7 | EC integrator → app operator | Close [EC packages 1–4](apps/effectcraft.md#9-first-work-packages), including stamps and blobs. Repeat from an empty profile through UI and headless paths. Verify decoded output, denial, missing digest and recovery. Freeze the handoff below. |
| F0 | E8, R, Preserve, Trust | FC adapter → authority reviewer | Step 24, FC part. Recheck native driver controls. Install the unchanged file off. Exercise the preset at L0 before separate FC code approval. Verify unsupported siblings remain inert and revocation in one app leaves the other unchanged. |
| F1 | F0, Draft | FC project owner → recovery reviewer | Prove independent placement identity and typed saves in flat and folder forms. Include historical items and detached checkpoints. Reject unsafe recovery and old writes. |
| F2 | F1 | FC clip owner → imaging reviewer | Test scale, reverse, speed, origin, two placements and Hold Filters. Refuse growth. Keep duration and audio unchanged. |
| F3 | F2 | FC compositor → timeline reviewer | Test the adjustment, mask and sentinel below. An external entry with no built-in definition must execute or visibly refuse. Compare cached and forced CPU paths. Run the [peer cases](plan/work/D18-layers-scope.md#f3-peer-cases) separately. Prove the picked clip and tick. Refuse a track position, a guest-chosen time, a swapped clip and a processed read needing an ungranted temporal predecessor. Fail on skipped effects, stage-blind cache reuse, substitute pixels or late delivery. |
| F4 | F3 | FC writers → output reviewer | Exercise the R inventory. Export full resolution with proxies enabled. Break one tile, revoke and fail a sidecar separately. Reconcile any interrupted switch. |
| F5 | F4 | Pair integrator → independent operator | Close [FC packages 1–4](apps/filmcraft.md#9-first-work-packages). Repeat E8 and F0–F4 on the same candidate kit and unchanged guest. Demand positive cold dispatch and decoded results in each host. |
| Text | F5 | K and both writing apps → text and history reviewers | Step 39. Run the [second comparison](#the-text-pair) with the host prerequisites below. A successful video pair cannot qualify a Provider. |
| Suite | Text | Each consuming app → [named specialist](#expand-by-reusable-behavior) | Step 40 and the PhotoCraft portion of 24. Admit one workflow at a time. Repeat local qualification and replacement tests for every target. |

**Kit compatibility controls.** Run these before accepting the generated bindings and
the inspection tools from step 33.

- X56. Accept a revision 1 fixture with two distinct 16-byte Wasm spans. On that reader
  refuse revision 2 before execution. Fail generation for a changed span stride or a
  defaulted append to a fixed compute request. Name the exercised open event payload in
  a `ViewTurn` fixture. Freeze every fixed layout and every published prefix of an open
  layout. Canonical output is unique for the selected schema minor. Test a missing true
  default, explicit false, explicit true, a following event, prior padding and partial
  suffixes. Repeat with a variable-length field. Reject nonzero old padding and a truncated
  suffix. Replay the unchanged fixed `raster.effect@1` run frame independently and refuse
  any added field under its existing major.
- Require the [Kit snapshot](tooling.md#13-continuous-integration-for-authors) comparisons
  and [A2 reader cases](adapter.md#7-conformance). Change a stable default and regenerate
  the lock in the same change. The archived result must catch it. Substitute today's
  inspector for a different archived one. Reject its digest. Replay unchanged fixtures
  successfully. Repeat the two-effect substitution at E8 and F5.
- For `check --previous` lose one web slot while desktop and another entry still bind.
  Require exit 1 naming the exact pair even though `--all-offers` alone passes. Move
  the loss from package to offer and verify attribution. A retirement for another target
  must fail. Remove one supported prior package from candidate inputs and require missing
  evidence. Restore the path and all inputs and require a clean pass.

**Decoder controls (X61).** At Kit match every reader to [engine §3.4](engine.md#34-verification-and-unpacking).
An adapter may offer a codec or package-font path only through the decoder registry. This
includes sniffing, lazy font lookup, another parse of the original bytes and every hardware
or native backend that receives them. A separate native route for ordinary app data gives
no qualification for plugin input. Remove a registration and prove zero calls into that
reader, including previews and lazy second parses after a qualified install. Require zero
calls to the unregistered implementation and its fallbacks. Fail a safe reader build if its
dependency closure reintroduces an unsafe byte cast. Fuzz the manifest, descriptor and
preset codecs with zero panics and distinct refusal codes for malformed input, exceeded
bounds and runtime stops. Require valid round trips. At E1 use separate code-free packages
with a faulting font, oversized image and malformed preset. Inject a stall and an invalid
decoder reply separately. Refuse each before activation with no external action or change
to the document revision or installation. A valid sibling still yields the known advance.
Keep fixture readers separate from the public offer.

**E2 local withdrawal (X60, X57).** Use the L0 preset in EC and a second test host,
each with two profiles sharing one OS user. First observe its distinct native marker.
Block the exact digest in one profile. Repeat with the block winning before bind,
before admission, before cache fill and after a warm hit before sink handoff. Require
Blocked in all four contexts, zero new instances, insertions or delivered markers,
and the intact receipt for a handoff that won first. Restart offline, remove and
reinstall the same file. Enable and Retry cannot restore it. An independently approved
sibling digest from the same key must still deliver its own marker. Repeat with real
guest output at E3 and both installed apps at F5.

Hold a peer notification and interrupt after durable closure in E2. After closure wins,
each peer must reread the shared durable block and policy generation before admission,
cache reads or fills, and final handoff; its cached local approval cannot authorize new
work or output while its fence is pending. Recover after durable closure and before the
peer fence, then require Blocked after restart and reinstall. Show Blocked on entry and
placement rows, and put Block this build in Versions on the trusted decision surface.

When a guest route is offered, exercise a warm licensed result and the free result across
expiry without changing its grant. With a saved Q16 slot, block while the licence is valid, then expire it and reopen.
Repeat in reverse order. After the block and after each subsequent step require the
blocked reason and no execution. At every step open, save and reopen with the same
placement ID, bypass, record version and payload bytes. In the expiry-only case above,
require the approved entry's free result. Expiry neither imposes nor lifts a block.

**Candidate versus usable feature.** Apply [adapter conformance](adapter.md#8-levels-l0-to-l3)
at every level. Generate candidate offers in isolated test builds. Never give an ordinary
installation access to unqualified rows. Run major-zero experiments only in development.
For [shared promotion](tooling.md#11-versioning-and-compatibility-for-authors) require equivalent
positive, denial and recovery cases in both hosts, subject to the recorded D100 exception.
Build the stable release candidate once. Repeat both hosts on that file after any identity change.
Require clean pins, the signed-off reviews below and the installed, non-development runs
before counting a usable feature. Neither a developer switch nor a test grant may enter that proof.
Keep earlier placements pinned.

### What the video comparison must show

Use the [paired queue](../redesign/pair/queue.md) for E0–E8 and F0–F5 fixtures. The API 4 contracts
govern execution. [Component tests](../redesign/pair/experiments.md) found two typed serializers
dropping unfamiliar fields and two placements dropping zero-alpha radiance. The test ZIP held an
**emission** kernel, with 105 checked dispatches per engine. Only scratch arithmetic exercised
**coverage** through those placements. Keep separate identities for that ZIP, the SDK example,
the [coverage fixture](../redesign/pair/README.md#coverage-fixture-v1) and the archival port.

Run the coverage graph first. Through E8 and F5 use the CPU graph and the separate
Wasm kernel. Exercise every existing display and writer path, including accelerated
conversion and direct output. Force the shortcut to decline if it would skip a required
stage. A missing mandatory route blocks the pair. Keep plugin GPU graph execution,
shaders and draws under [steps 18 and 25](#other-work-in-the-first-hosts). Repeat the
sink tests for each added backend before advertising it.

In [126 paired scalar trials](../redesign/pair/cost.md), median elapsed
ratios to direct native were 1.015 for a fixed host plan and 8.317 for guest pixels. Those trials kept
alpha unchanged, with fuel and no SIMD. Retest both paths with D115 guards. Require separate dispatch,
numerical and timing receipts. Neither those trials nor the [SIMD kernel](research/engine-perf.md)
qualify editor latency. See the [recount and source pins](needs/checks/video-contract.md).

Use the same `.craftplugin`, module and entry schemas in both apps. Keep an independent panel in a separate file.
For the separate designer trial after E8, pack the effect **and** its local editor page
together under a different digest. Test a fresh placement. Existing placements keep
their pins unless explicitly upgraded. Neither extra artifact changes the F5 input.
At L0 verify the preset in the native library. For a preset pinned to the disabled
effect, show the missing target and refuse application. At L1 enable the exact target
separately and prove [application and undo](persistence.md#9-presets) after Draft.

Freeze archive, content and module
digests, pins, settings, layouts, denials and reference planes after E8. For the first test fix radius
to a one-sample box at every delivered scale, zero outside, fixed output extent and a tagged linear
Rec.709 D65 working grid. Refuse emission at admission. Over opaque white the lit neighbor becomes
`(1,0.5,0.5,1)`. Place an unaffected sentinel above the FC adjustment and two moving sources below.
Compare effect planes directly and each decoded export to its own color and codec oracle. Reopen the
affected EC proof and repeat both consumers after a kit change. A host-specific rebuild fails F5.
At E7 and F4 dispatch both placements successfully, then feed the earlier plane to
the direct writer. Repeat with a duplicate tile, a stale attempt and draft output.
Require [coverage refusal](adapter.md#what-reached-the-writer) before publication,
including on a warm hit. Verify the correct decoded control on the same route.
Test [preset exchange](research/persistence-review.md#a-preset-in-the-second-host)
separately once both hosts offer animated presets. The paired glow alone proves no project interchange.

Match the delivered grid, premultiplied linear color, sample time, mask and edge condition.
Keep a distinct exercise for the app's ordinary color
and quantization rules. An incompatible delivery must produce the declared conversion or refusal.
At threshold 1, radius one delivered sample and strength 0.5, the central red impulse `(10,0,0,1)` in a
clear surround must give `(10.5,0,0,1)` at the center and `(0.5,0,0,0.5)` in the adjacent sample.
Add the [partial-coverage controls](needs/checks/video-contract.md#first-effect).
Associated red 2 at alpha 0.5 gives excess 1. A black neighbor at alpha 0.25 receiving
0.5 light ends at alpha 0.625. The opaque impulse alone misses wrong extraction and mixing.
Check these against an independent oracle. A matching file hash establishes identity only.

Run a distinct custom SIMD entry against the same oracle before measuring. Exercise EffectCraft preview, CLI, still, render
queue and direct encode. Exercise FilmCraft clips, adjustments, proxies, nested and multicam sources,
monitor and both off-screen export branches. A cache hit must name the exact dependencies and authority generation. Recheck that generation when filling and at the final sink handoff. Replace a
package on disk, change an upstream key, revoke between frames, fail one tile and remove a dependency of
only the second placement. Require an accurate diagnostic at the affected placement and no partial final
output. See the [path checks](../redesign/pair/checks.md) and [format study](../redesign/pair/formats.md).

Use the [comparison fixtures](research/performance-review.md#comparison-fixtures) at each
available sink. Keep a matched direct reference, a validated plan and a custom kernel separate.
Compare fresh authority, steady use and pressure. Require the [paired evidence](compute.md#comparison-protocol)
before reporting a regression. Kernel studies alone confer no host qualification.

### The text pair

After F5 use one [DoubledWords](sdk-examples.md#f-doubled-words-a-textchecker-with-a-fix)
build, selected text and `Propose<text::ReplaceRange>`. This is a narrow test of the
suggestion and review path behind WC001 and WC002. It cannot establish grammar quality.
Reapply Preserve, Trust and local installation in each host. Prove a private native draft
before any edit. Bind the runner at the first code level. The EC driver check cannot
replace either editor. Use the same author inputs and compare canonical findings and
[UTF-8 ranges](research/delivery-review.md#what-the-second-pair-should-report).
Do not compare process-local handles across hosts.

| Gate | Ownership and dependency | Independent observation |
|---|---|---|
| Common provider | K and EC alongside the writing apps after F5. Exercise the shared driver through the [EC text-layer slot](apps/effectcraft.md#2-kinds-hosted-and-slots) with its L2 prerequisites. Supply scoped paragraph projection, exact evidence anchors, proposal validation and the V1/V2 test subject. | SDK reviewer checks “the the”, “été été”, a tab, punctuation and a protected range. Authorize neither edit nor broad read. No delivery outside the selected scope. |
| [WordCraft](apps/wordcraft.md#9-first-work-packages-and-closing-proofs) | Writable fork, common provider and L0. Supply L2 with headless proof. Protect the native ZIP, retained parts and desktop recovery. Never use the transient paragraph cache counter as durable identity. | Review specialist selects “the the the”. Dismiss without mutation. Accept one tracked deletion, expire the other, undo once, redo and reopen. Compare styles, protected parts, history and final PDF. |
| [DesignCraft](apps/designcraft.md#9-first-five-proofs) | L0, v5/v6 retention and its own L1 object test with the frozen effect through screen, still and PDF. Then use the same checker across a threaded story in L2. | Layout reviewer compares composed lines, overset and tracked history. Inject an error after the first native change before reflow completes. No partial story, selection, redo loss, event or journal entry. Reopen with the provider absent. |
| Pair acceptance | Both host runs on the same checker and kit. Repeat through UI and the headless drivers with independent app grants. | Change only the first word, then try a disjoint edit, a new tab, a protected field, changed grant and a pending composition separately. Expire old acceptance. Reproject and review before applying once. Compare retained text and the exact deletion, including the space. |

In each editor select a whole paragraph containing “the the”, then the same bytes
clipped from “the theater”. Only the former qualifies with visible paragraph boundaries.
While a lazy fix is pending, switch selection away and back or revoke and restore
the read at the same revision. Expect no stale mark, fix or acceptance.

Use mixed styles, RTL, emoji and a moved cell where supported. Keep an explicit missing
case for unsupported projections. A second checker using `RewriteRange` must preserve
styled pieces. Qualify completion, decisions on existing tracked moves, catalogue
merge Jobs and local inference separately. Reverse the recipient list and compare each
[letter](apps/wordcraft.md#one-letter-per-record), including its header, with the frozen row.
None of those results follows from a deletion.

### How to decide whether the first design generalizes

If the guest branches on editor name, first compare the supplied grid, color and time
or the text projection and boundary rules. The host still chooses placement and review UI.
For an audience view, bind the same UI under public authority. Deny private input, reject
a pending response after rebinding and restore the native panel after a crash.

Before adding a kind try an existing operation, extension or slot. A
[capability request](sdk.md#requesting-a-capability) should show the missing behavior
with inputs, target, expected result, refusal and persistence across two hosts.
Record any single-host exception in the decision log.

### Other work in the first hosts

| Steps | Start when | Writer → reviewer and stopping case |
|---|---|---|
| 20–23 beyond install | E8. Independent of F0–F5. Motion remains the first full document family. | K and EC → edit reviewer. Read selected keys, create a rig and bind expressions. Fail the final edit with zero writes. UI reviewer cancels a bound page during autosave, revokes either principal and restores the built-in panel on failure. Qualify a tool and a panel with independent authorities. |
| 18, remainder of 19, 25–29 | E8 for the separate Lumen port and GPU work. Prove each advanced input and shader before its consumer. FC transitions follow F5 and the two-input driver. | EC author and K compute → graphics reviewer. Check Lumen's own pyramid and padding. Exercise fragment, compute and draw separately. Compare masked, stretched and checkpointed results on actual devices. Refuse unsupported dispatch. FC reviewer checks both cut endpoints and missing handles. |
| 30–32 | Qualified EC views, native transactions, source stamps and Job units as applicable | EC authors → history and media reviewers. Port one package at a time. Test a retargeted key, nested copy, changed media and interrupted analysis. Restore the correct prior state and refuse a stale resume. |
| 33 | Tools as needed from Kit onward. Close the author loop on installed candidates. | K → independent author. Rebuild from locked inputs. Compare descriptor, archive and installed dispatch. Check a failed import, overtaken reload, stale symbols, an unsupported migration source and a working undo after upgrade. Use the [author walkthrough](research/author-workflow.md). |
| 34–35 | Stable wire and applicable real host fixture | K and target app → platform and isolation reviewers. Run [worker loss and offline cases](research/platform-review.md). Qualify native exit, containment and disposal per OS. No evidence transfers from desktop to browser, replay to live execution or offline to live audio. |
| 36 | After local install. Independent of the two local pairs. | K and EC → installer reviewer. Only a host-directed download may reuse file verification. Cancel, replace bytes and compare decisions with file install. No guest network capability, automatic activation or pre-install execution. |
| 37–38, 40 | Per affected app after [replacement evidence](#retirement-and-deferrals) | App owner → independent regression operator. Exercise all old ingress points against the removal candidate, preserve explicit host automation and inert data, and demonstrate one live system. |

## Expand by reusable behavior

Use the [app index](apps/README.md#host-dependencies-and-proofs-still-owed) for revisions
and levels. Each row starts after Text for rollout. Earlier source checks, baseline tests
and format investigation can run independently. **Mirror** means the matching local
`plugins-<app>` repository. **Study** requires a writable project first. The app owns
the listed test. Apply Base, Preserve, Trust, installation and the relevant conformance
cases locally before credit. Cross-host dependencies below concern the named features
only. Reuse fixture bytes when the full typed contract matches. Never inherit a grant.

| App and repository | Dependency and first useful result | Independent reviewer, refusal and recovery |
|---|---|---|
| [AniCraft](apps/anicraft.md) · Mirror | Version 7 and sampled ease. Compare AC075 inbetweens after removal and restore. | Animation reviewer changes one exposure and checks the sibling clock. Reject stale player replies. Keep Test Movie retirement open. |
| [PhotoCraft](apps/photocraft.md) · Mirror | Manifest v2, invert control, then step 24 with the fixed E8 file on a masked smart filter. Test the Lumen port separately. | Imaging reviewer breaks a halo tile and checks missing-filter resave. Restore the right digest. Refuse unsupported ink layouts and silent flattening. |
| [LightCraft](apps/lightcraft.md) · Mirror | Unify four pins, gate format 18, journal and XMP, then exercise the scene-stage Lumen port and atomic catalogue edits. | RAW reviewer fails a middle edit and checks unchanged versions. Reconcile a delivered but unattached derivative once. |
| [VectorCraft](apps/vectorcraft.md) · Mirror | Protect v4, qualify the path bridge and painted Lumen at two resolutions, then a live offset. | Print reviewer verifies declared ink conversions or refusal. Reopen legacy data inert, restore the missing offset. |
| [FigCraft](apps/figcraft.md) · Mirror | Protect root and branches, then test the layer port and VectorCraft path bridge. Independently qualify browser delivery. | Collaboration reviewer merges offline votes in both orders, checks stale art on an inert peer and restores an accurate tally. No blind ballot. |
| [MaterialCraft](apps/materialcraft.md#11-first-work-packages) · Mirror | Layout 2, separate recovery and verified GPU dependencies. Cook one seeded node at two parent sizes. Run the Q17 Mosaic test. Save one code-free graph asset, close, reopen and rewire one compatible input; require the same node and port IDs and a changed output (X58). Retain the MaterialCraft worker across linked requests and bind TextureCraft fills by ID (X55). | Graph reviewer corrupts one branch. Require UI, CLI and export refusal there, then recover without losing a backup. |
| [TextureCraft](apps/texturecraft.md#11-first-work-packages) · Mirror | Gate v5. Replay stitches across unequal tiles. Reuse MaterialCraft's node after its proof. Require the same output identity across a linked fill (X55). | Paint reviewer revokes on release. Compare unchanged pixels and a clean retry across batch sizes. |
| [SoundCraft](apps/soundcraft.md) · Mirror | S15 before S2. Gate session and bundle readers. Align a keyed EQ on track, clip and master before adding instruments. | Audio reviewer detects a wrong sample, distinguishes valid late output from a stop and compares a fresh offline bounce including tails. |
| [LoopCraft](apps/loopcraft.md) · Study | Source unverified. Check the pin, A1 UI and A11 before L0 and A3. Repeat SoundCraft fixtures on rack, patterns and mixer. | Audio reviewer checks built-in fingerprints, held notes and revoked stream pages. Reopen foreign records inert. No live claim from offline results. |
| [GridCraft](apps/gridcraft.md) · Study | Preserve cached formulas. Exercise a vector statistic and blocked spill before [private native trials](document-api.md#private-formula-trials) in manual mode. | Calculation reviewer changes the source while pending. Reject the reply, rerun and adopt only approved variables. |
| [DeckCraft](apps/deckcraft.md) · Study | New container, old-reader refusal and distinct show visits. Compare editor, audience and export. Pair linked waterfall with GridCraft and public poll with FigCraft later. | Presentation reviewer blanks and revisits a slide. Reject prior-visit replies and verify restored audience output contains no private notes. |
| [PdfCraft](apps/pdfcraft.md) · Study | Bind signed input and sidecar. L2 bookmarks precede OCR and the DesignCraft booklet. | Document reviewer invalidates the last child, checks zero mutation, then reopens the valid result with signed bytes intact. |
| [MailCraft](apps/mailcraft.md) · Study | Qualify the UI bridge, both stores and the same text checker in local compose. | Privacy reviewer compares sync payloads, denies Send and hidden recipients, switches accounts and rejects old fixes. Undo locally. |
| [NoteCraft](apps/notecraft.md) · Study | Verify UI and coordinated body, ink and metadata writes. Reuse the checker on HTML and Markdown. | Sync reviewer inserts a third generation during recovery. Preserve it and reproject before review. |
| [Craft Anything](apps/craft-anything.md) · Study | Preserve project records and separate tool authority. Compare a README check through desktop, headless and rebuild. | Tools reviewer omits a required check, then supplies stale evidence. Neither passes. Restore a complete run and test file rollback separately. |
| [CADCraft](apps/cadcraft.md#11-first-adapter-work-packages) · Study | Gate drawing writers including DXF recovery. Remove a hatch pack and compare retained geometry in plot and preview. | Drafting reviewer changes a snap generation before replay. Reject and pick again. Keep solid features unavailable. |
| [SolidCraft](apps/solidcraft.md#11-first-adapter-work-packages) · Study | Verify vendored UI, new-file handling and exclusive activation. Rebuild an exact gear under D100. | Kernel reviewer invalidates a face. Block dependent regeneration and exact export, then reopen with the named topology restored. |
| [StencilCraft](apps/stencilcraft.md#11-first-adapter-work-packages) · Study | Resolve duplicate library sources and shared readers. Reuse VectorCraft offset and SolidCraft planar nesting where compatible. | Fabrication reviewer checks winding, units and marks through CLI and preview. Fail sheet delivery, confirm no device handoff and reopen the previous plan. |

Apply the [publishing checks](needs/checks/publishing-contract.md) to audience isolation,
matched sheet sides and verified scan output. Run the [audio tests](needs/audio-proof.md#5-the-proof-set)
for latency, overload and disk reporting, bounded arm, voice identity and offline parity.
Use the [300 audio cases](needs/checks/audio-workflows.md) to choose the test for each
specific task. A keyed insert cannot prove detector timing, multiple note destinations
or delivery of moving objects.
Keep the [geometry checks](needs/checks/geometry-contract.md) for exact bodies, painted
paths, nesting and brush batches. An available decoder or model needs its own evidence.

### Design host dependencies

Use the [pass 10 fixtures](needs/checks/design-contract.md) in this order. At L2 prove isolated
FigCraft drafts and player state, VectorCraft part selection and width preservation, and DesignCraft
story and row identities. Prove a failed last record leaves the previous edition intact. At L3
test public choice only after verified editor continuity, ordered recovery and stale fallback handling
work on a peer without the package. Keep private voting excluded. For static paths verify each
direction separately after both native readers preserve closure and both hosts can confirm one
release. File exchange, a working clipboard and a receiver screenshot cannot qualify that route.

### Photo host dependencies

Use the [pass 11 checks](needs/checks/photo-contract.md#bounded-checks) before offering each route.
At L1 compare a nonlinear masked stack against one cumulative mix in PhotoCraft. Compare cropped
and full sensor samples on each host and withhold a point that cannot expose its calibration or
balance state. Verify encoder and decoder drain independently. Qualify each model and device
separately from the codec. At L2 detach one shared source, change the other during review and
check that a rejected commit preserves both. In LightCraft interrupt delivery between verified
publication and stack adoption. Retry against a reordered version list and require one file and
one import. Keep an unattached file visible when the catalogue commit fails.

## Evidence required to advance

Keep one proof record per candidate, target, entry, slot, implementation, operation and
intent. Link the applicable sink cases. The operator records observations outside the
guest. The reviewer checks the exact trees and repeats a failing control. Store sanitized
evidence with its owning test and link it from [status](../../STATUS.md). A delivery
proof record is distinct from the broker's per-file `Receipt`.

| Required field group | What an independent reviewer must be able to recover |
|---|---|
| Claim and attempt | Gate, workflow ID and exact subset, predecessor record IDs, case, operator, reviewer, date, exclusions, disposition and first failed stage. A retry has its own ID. |
| Build | Base and candidate commit and tree per repository, dependency and lock digests per workspace, target features, toolchain, command, test output and packaged binary digest. Label local overrides. Record clean resolution separately. |
| Binding | Package, content and member digests, entry and schema versions, wire and registry, static offer hash, local qualification revision, selected slot and variant, OS and architecture or browser policy, runtime, device and destination mode. Record sanitized grant scope and lifecycle changes. |
| Observable result | Synthetic input and saved fixture identity, route and dispatch trace, independent oracle with tolerance set before running, actual decoded result, comparison and failing control. Capture both UI and headless outcomes where required. |
| Cost and recovery | Reservation, high water, crossings, deadlines, unwind and release, matched timing series where claimed. Save, publication and adoption outcomes separately, including no-file failures. Include restart state, retained edits, undo and restored availability. |

Record **planned**, **source checked**, **component exercised**, **app verified** and
**qualified on a named target** separately. Mark blocked, failed or skipped cases with a
reason. Only actual installed runs can establish app verification. Qualification also
requires the [level cases](adapter.md#8-levels-l0-to-l3), [offer checks](adapter.md#63-how-ci-fails-on-a-breaking-change),
[negative relations](permissions.md#14-negative-relations-required-in-ci), applicable
[reader and recovery cases](research/persistence-review.md#acceptance-matrix) and
[performance protocol](compute.md#comparison-protocol) on that build. Run the
[targeted build and test gates](migration.md#10-ordered-migration-steps) on the integrated
trees. Record unavailable CI separately. A green component, a built-in fallback or an
unavailable backend cannot close a host case.

### Cases the caller must exercise

The [contract review](research/contract-review.md) and [seven further counterexamples](research/final-challenge.md#what-to-break-first)
define controls for the affected gates. Carry them
through the consuming boundary when the route is introduced. An L1 writer test does
not require exposing an L2 queue operation.

| Owner and reviewer | Successful control | Change one condition and check the caller |
|---|---|---|
| K session and app UI → access reviewer, D183 | A visible committed edit wakes its scoped watch once. A current bound page commits once. | Edit hidden data, then switch focus. No wake or redirected draft. Revoke either principal after handoff. The host closes the draft even without another guest turn. |
| K and Provider host → budget reviewer, D184 | For a per-keystroke Provider with one ticket spent, batch 15 independent reads. Keep ordinary denials in their original positions. | Submit 16 instead. No prefix reaches the service. Delay a check in the mailbox through event expiry. No late approval. Count validation and waits through the final Job unit even without a checkpoint. |
| K runtime and host driver → resource reviewer, D185 and D189 | Seal spans and maximum reply before checkout. Charge draft blob submissions cumulatively. An offline Processor capped at 8 seconds work gets 5 by default and 8 with Larger offline. | Add one byte beyond the applicable bound, including a separately decoded shader. Refuse before use. Reselect the allowance. The cap stays 8, waits do not restart the request and a full pool stays full. |
| K broker and each writer → recovery reviewer, D186 | Confirm a verified set, then separately deliver two declared whole items. Page the publisher's authorized outcomes. | Trap after sealing, cancel after the first whole item, lose the reply or interrupt after switch. Preserve completed items. An identical outside replacement is never rolled back by hash. Block uncertain destinations until reconciled. |
| App shell and K binder → target reviewer, D187 | Match a qualified preview and mandatory final sink. Track the [effective offer](adapter.md#61-what-an-app-publishes) in the window, runner and binder. | Lose final evidence while keeping the offer bytes. Retire that slot, recompute counts and level, keep independent assets. Reject a proof from another build. Restore only after the matching route passes again. |
| EC and FC queue owners → output reviewer, D186 and D188 | Require `motion::Enqueue`, `files::Location`, edit authority and a current saved write grant. Pin a render preset separately from the output preset or exporter. Confirm the start or use a reviewed batch. | Omit either marker at compile time and at the wire gate. Swap classes, change a revision or revoke before commit. No row. Fail after start before any file. Keep a terminal stamp, zero files and a distinct retry stamp. Queue read, notices and publisher receipts confer no rights on one another. |

At E7 and F4 test [broker custody](permissions.md#output) on both sides of the durable
handoff. Revoke just before it and preserve the old files. Revoke just after it **before
any move**, then separately between the image and sidecar moves. Uninstall, interrupt
and reopen. Only the broker may reconcile that set under its original object guards.
Preserve any outside replacement, block uncertain targets and stop later items.
Do not resume the guest or report a partial set as successful.

Carry D190 into [Text](#the-text-pair) and D191 into [both writers](#what-the-video-comparison-must-show).
For steps 20–23 require D193's changed preview input and stale Apply tests. Step 33
must reproduce the recorded segment prefix for D194. If O13 is adopted, test D195
at licence import and again at each dependent handoff, including warm results.

Test D196 with the same static offer. Give one implementation only preview proof
and the other only final proof. Neither can qualify a placement requiring both.
Qualify both independently, pin a placement to one and withdraw only its final proof.
Keep the slot for the other candidate. Refuse the affected placement without silently
changing its implementation. Withdraw the last complete candidate and remove the slot.
Restore the missing proof for one, then substitute a predecessor from an older
build with identical offer bytes. Reject that chain. Fail missing, cyclic, skipped
or superseded dependencies. A retry must identify the exact replacement evidence.
Evaluate only the prerequisites for the claim in question.

Invalidate dependent evidence on changed code, pins, policy, package, fixture or target.
Walk the predecessor links and rerun each affected consumer. A lost mandatory sink immediately
disqualifies each candidate that depended on it. Restore from the last independently
verified combination only if its reader can safely handle current data. Otherwise keep the placement inert and protect the
newer files and recovery roots. Retain the failed attempt.

## Retirement and deferrals

Keep a row per legacy entry point with source revision, trigger, saved state, replacement,
positive and denied runs, recovery test and removal-candidate result. Compare separate old
and candidate binaries. Rerun after deleting registration, startup, rescan and indirect
calls. Compare against the original workflow for capability, speed and author effort. A missing behavior keeps cutover open. A documented exclusion records loss. It
cannot certify equivalent behavior.

- **EC retirement** depends on [the current loader and library](migration.md#7-effectcraft-adapter-and-cutover),
  download parity, the helper split, script roles and ordinary startup recovery. Retain
  non-plugin media and user-run automation. Keep pre-install preview and discovery gaps
  explicit. A later host download is independent of the first usable local install.
- **Other hosts** need their own old documents and registration inventories. Preserve
  [foreign audio records](research/platform-review.md#foreign-records) before repair.
  No discovery or execution of those plugins. Block unproved replacements, including
  missing player actions, codecs, live web DSP and unqualified native helpers.
- **Outside this rollout** are marketplace, catalogue, signing, launcher changes, guest
  network, local services, devices and a core script tier. The [18 product defaults](decisions.md#left-for-the-owner)
  remain proposals. Keep the [source limits for 266 originally grouped audio IDs](needs/checks/coverage.md#inventory-join),
  missing LoopCraft checkout and absent Craft Anything product study visible. No receipt closes a workflow
  beyond its measured subset.
