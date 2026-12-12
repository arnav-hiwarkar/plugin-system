# Where a package can run

Pass 15, 12 December 2026 UTC. Reviewed the proposal at `27417bb` through D158.
Three independent readings covered desktop controls, web and mobile, and legacy audio.
The [decisions](../decisions.md) record the resulting design. **No shipping target has
passed these tests.** Source checks and finite calculations below establish narrower claims.

## Reading the offer

Take an effect with a portable kernel, a native accelerator and a separate designer that
calls the host. Start with the [published rows](../adapter.md#61-what-an-app-publishes).
Bind the effect and designer independently. Require their exact runtime and sink evidence,
current grants and capacity at use. Missing designer support leaves generated controls.
A native-only placement keeps its identity on every target. Disable its switch and explain
the blocked output. Neither a new grant nor switching machines converts saved work.

| Deployment | First execution to qualify | What to omit and what survives |
|---|---|---|
| Linux desktop | Guarded Wasmtime, verified CPU output, then a named device and destination | Omit native until containment passes for that package channel and kernel. No delegation means no helper. Keep an eligible portable effect. |
| Windows desktop | Same portable fixture with the installed policy and actual filesystem | Omit native under unproved resource bounds or a conflicting outer job. A passing installer proves no processing route. |
| macOS desktop | Same fixture under the distributed signature and execution policy | Withhold native even for same-team fixtures without forced exit and clean reuse. If guarded compilation is unavailable, omit that Wasm path too. |
| Browser | Dedicated worker with no host calls first. Independently test the designer round trip and supported sinks | No desktop bridge or native guest. No live DSP offer. Keep eligible pure work when imports cannot suspend. With no worker retain independently verified inert assets and saved renditions. |
| Phone or tablet browser | Qualify the actual web deployment in the foreground, including touch or assistive review, interruption and memory pressure | Omit background hooks, unattended Jobs, durable folder watches and live DSP. Revalidate after suspension. A desktop web receipt gives no mobile coverage. |
| Standalone iOS, iPadOS or Android app | No plugin runtime target proposed in D105 | No executable offer, helper, remote control or install promise. A document reader needs independent preservation proof. LP100 concerns a picked project import on desktop. |

A host may open preserved records without starting an authority session. A platform that
cannot attest input provenance cannot approve a new grant. A headless runner uses current
decisions in its registered profile and cannot answer an outstanding review. Test policy
changes between planning and dispatch, including loss of the device. Remove a failed route
before reevaluating dependent slots. A checked CPU implementation in the same semantic
profile may serve new work. Never change an authored path to rescue a running export.

## Desktop execution

Qualify the portable engine in the distributed host with its actual crash reporter and policy.
Run a successful compute call, a deliberate guest trap, an interrupted loop and a subsequent
clean call. Confirm the trap stays inside the guest, the host survives and rejected output
never publishes. Repeat after a policy change and a compiled cache miss.

- [Microsoft's exploit protection reference](https://learn.microsoft.com/en-us/defender-endpoint/exploit-protection-reference)
  describes the conflict between Arbitrary Code Guard and dynamic code generation. Test with
  the mitigation enforced. Omit a route that cannot compile or load under that policy. Keep
  the mitigation in place.
- [Apple's translation guide](https://support.apple.com/en-au/guide/security/secebb113be1/web)
  describes running x86_64 code on Apple silicon. Record the executing architecture and
  translation mode. An arm64 result cannot qualify a translated host or its helper.
- The [Linux clock manual](https://man7.org/linux/man-pages/man3/clock_gettime.3.html)
  distinguishes thread CPU time, monotonic time excluding suspension and boot time including
  it. Suspend after dispatch and resume after expiry. Check elapsed time across sleep or
  retire on uncertain continuity. Apply the same test to each OS. A CPU counter alone
  cannot reject that stale reply. For the web, [High Resolution Time](https://www.w3.org/TR/hr-time-3/)
  defines time origins and coarsening. Use the owner's clock for both endpoints and recheck
  on receipt. Never subtract raw worker timestamps from page timestamps.

**Binding counterexample.** A portable-only slot offering an optional read and a native-only
slot without it can both serve a dual entry. A common implementation loses one slot. Sharing
the read table could expose an unavailable operation. Enumerate each slot's two eligibility
bits and one read bit independently. Of 64 pairs, 36 admit both slots, eight of those have
no common variant and 18 disagree on the read. The last two counts can overlap.

**Package check.** For two code entries on one native triple vary each entry's two variant
bits, module presence and the native record's two membership bits. Zero membership means
no library. Require both entry masks nonempty, module presence equal to the union's Wasm
bit and membership equal to the two native bits in entry order. Nine of 128 combinations
pass, including one with no Wasm. These checks cover metadata only. Exercise a missing
artifact, mismatched descriptor bytes and a native implementation failing its first call
separately during qualification.

## Browser evidence

- The [HTML worker standard](https://html.spec.whatwg.org/multipage/workers.html) permits
  a concurrency hint of one. Its termination algorithm runs in parallel and can discard
  queued work and abort execution. It supplies no application join. [HTML timers](https://html.spec.whatwg.org/multipage/timers-and-user-prompts.html)
  permit extra delay and exclude suspended worker time. Test a returned result after expiry
  before its timer fires. Refuse publication and retain uncertain charges.
- [CSP §4.4](https://www.w3.org/TR/CSP3/) governs Wasm compilation.
  [HTML structured serialization](https://html.spec.whatwg.org/multipage/structured-data.html)
  checks isolation for shared buffers. [ECMAScript Atomics](https://tc39.es/ecma262/multipage/structured-data.html)
  separately checks whether the calling agent can suspend. Test each path in
  [engine §12.3](../engine.md#123-browser), including suspension without shared memory,
  delayed replies and a page that supports neither. No browser version table is assumed.
- [WebGPU §4.2](https://www.w3.org/TR/webgpu/#gpu-interface) allows no adapter. Check
  fragment formats separately from compute and draw. The view's required fallback drawing
  remains useful without a device. It supplies no missing effect pixels.
- [Web Locks §2.6](https://www.w3.org/TR/web-locks/) leaves worker termination ordering
  open. Hold ownership in the trusted page. Freeze the owner, open a second tab and request
  removal. Require [a fence or confirmed exit](../permissions.md#changing-profiles-and-removing-installations).
  Test a profile switch with a pending reply and the same numeric slot in the new profile.
  Restoration of a suspended page must discard stale reviews and recheck owner, deadline,
  input and grants. No authority from an old screen.
- [Apple's Low Power Mode guide](https://support.apple.com/en-us/101604) and
  [Android's Battery Saver guide](https://support.google.com/android/answer/7664692?hl=en)
  describe limits on background activity. They establish no browser scheduling guarantee.
  Foreground-only execution is our proposed boundary. Check abrupt loss without a final
  callback as well as orderly pause. Show committed units and offer explicit Resume only
  from a verified eligible checkpoint.

## Offline and output

Start disconnected with the host, trusted worker bridge, exact package, source closure,
local decisions, optional licence and required models already available. Separately test
a cold offline launch and losing connectivity after launch. Claim cold support only for a
deployment that can start and validate the entire local closure. A missing shell prevents
launch. A missing worker blocks code. A missing required asset blocks its consumer.
Under [D195](../permissions.md#licence-files) expiry invalidates dependent work. A fresh
call sees `None` and the entry decides how to respond. Offer manual local import and recheck.
No activation call, background download, remote worker, guest network or implied peer
approval. Keep pending collaborative writes separate from accepted state. A disconnected
editor cannot certify a shared tally or a global removal.

[IndexedDB §2.7](https://www.w3.org/TR/IndexedDB-3/#transactions) covers atomic commit within
a database and treats durability as a hint. The [Storage Standard](https://storage.spec.whatwg.org/)
allows an entire best-effort bucket to disappear. Two heads in one bucket share that fate.
Use the [snapshot rule](../persistence.md#13-autosave-recovery-collaboration-and-web).
With a missing decision store do not revive cached approvals. Prove the unclean marker
survives the required failures or withhold execution. Where pressure itself must remain
private, isolate the reservation and storage budget or withhold the operation. Browser
quota estimates and generic refusal text cannot establish isolation.

For desktop files test the actual destination volume. The Linux [rename manual](https://man7.org/linux/man-pages/man2/rename.2.html)
requires filesystem support for non-replacement. The [sync manual](https://man7.org/linux/man-pages/man2/fsync.2.html)
separates file and directory persistence. Require both for durable recovery there. Neither
proves conditional overwrite. On all systems test a swapped target between check and move,
interruption after the move and an unrelated identical file before recovery. Withhold the
unsafe mode. Use only a supported [broker operation](../permissions.md#output).

The [HTML download algorithm](https://html.spec.whatwg.org/multipage/links.html#downloading-resources)
allows refusal and storage failure. In FilmCraft `05825bc05f5a`,
`apps/filmcraft-web/src/fs.rs:364–396` puts bytes in a path map and refuses exclusive OPFS writes.
`host.rs:164–216` queues paths and looks up their contents at flush. With A then B at one
path before flush the lookup can yield B twice. Pin immutable bytes and request identity
at enqueue. Test a synchronous document change during handoff and a declined second copy.
Neither a successful queue nor a page accepting bytes establishes external publication.

## Bounded checks

Calculated from the stated domains, independent of a host. Reproduce by enumerating every
combination or ordering. These are checks on the proposed rules, with no timing evidence.

| Case | Construction and comparison | Result |
|---|---|---|
| Web offers | Vary 12 bits in order from least significant. Slot, owner, policy, worker, valid maximum and free reservation are required for portable compute. Add isolation and wait, suspension, live proof, shader and file proof. Compare staged filtering to required masks 63 for pure, 255 or 319 for calls, 1087 for pure plus shader and 2303 or 2367 for calls plus file. | 4,096 combinations. 64 pure, 40 calling including 16 without isolation, 32 shader and 20 file. A hypothetical live proof bit admits 32 pure live cases. With that proof absent, zero. |
| Web memory | Independently choose module maximum and entry cap from 64, 128, 256, 512 MiB. Retain 0, 256, 512 or 768 MiB. Add 16, 64 or 128 MiB staging per lane for 1–4 lanes. Compare total to lanes fitting by integer division of remaining 1,024 MiB, checking the cap separately. | 768 cases, 299 fit. Ignoring retained charges adds 113 unsafe admits. Ignoring just the entry cap adds 85. |
| Late reply | Permute first exposure before commit attempt, retirement before slot reuse before an old reply, and an independent deadline. Close at the earlier of retirement and deadline. Compare a closed flag with event positions. | 60 orders. 20 exposed inputs, four commits. The other 16 exposures cannot be retracted. Slot number alone accepts 20 stale replies for exposed calls. |
| Restore | Vary matching base, owner, complete stage, transaction success, valid new closure, valid previous closure, bucket loss and independent copy. Compare head switching to ordered selection of surviving verified candidates. | 256 cases. Four current, 62 previous, 95 requiring re-import and 95 without a copy. |

## Native retirement

The [native chapter](../native.md#7-containment-and-qualification) describes candidate
controls. The following evidence narrows what they can prove. All three native routes
stay off, including offline helpers, until the shipped profile passes independently.

| Platform evidence | Counterexample to test | Required outcome |
|---|---|---|
| Linux [parent death](https://man7.org/linux/man-pages/man2/PR_SET_PDEATHSIG.2const.html) concerns the creating thread. Arming can miss earlier death. | End that thread while the parent process still owns a channel. Repeat before and after arming. | The post-arm exchange fails or the armed signal retires the child. No stale launch registers. Observe exit and reap independently. |
| Linux [cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html) permits temporary memory overshoot. Its population flag describes live processes in the subtree. | Set a reservation equal to the configured maximum. Hold a transferred buffer after the last process exits. | Refuse without a bound covering transient use. Transfer the buffer charge to its remaining consumer. Empty membership alone cannot refund it. |
| The Linux ordinary CPU quota excludes [deadline scheduling](https://docs.kernel.org/scheduler/sched-deadline.html), whose runtime can replenish every period. | Admit 0.6 of a core for ordinary work, 0.4 for deadline work and 0.1 for the bridge against one available core. | Refuse 1.1 before arm. At 128 frames and 48 kHz, consuming 1 ms of thread time each period takes 20 such allocations to reach the 20 ms CPU stop. Presentation expires earlier. |
| Windows [AppContainer isolation](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) describes resource grants. [Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects) distinguishes last-handle closure from ordinary completion messages, which may be lost. | Suppress an ordinary notification during revoke. Separately close the supervisor without leaving the observer a duplicate job handle. | Confirm process exit, empty membership on controlled shutdown and disposal of the private profile. Neither identity nor one-process admission proves bounds on threads, handles and storage. Require these separately. |
| [Apple Platform Security](https://support.apple.com/en-lamr/guide/security-pdf/sec5599b66df/1/web/1) describes Gatekeeper checks on downloaded plug-ins. | Use a signed inert fixture. Interrupt its connection with a request outstanding. Reconnect to the same service identity. | Require independent exit, fresh process identity and absence of old data or rights. Signature and connection state cannot establish those properties, forced exit or resource limits. |

For each target first run a permitted synthetic input and observe the output externally.
Repeat with retirement before load release, after load but before handing over a populated
region, and after mapping an empty ring but before its first input write. In the last case
inspect the bytes before any ready flag. Require zero new exposure after retirement. If
delivery won, close future publication and stop the old generation. Test losing the launch
caller, late registration, occupied slots and a pending consumer. Recheck all three boundary
identities separately, including a grant change with the same digest.

For a missed presentation keep the aligned substitute for the expired block. Reject the
late events as well as samples. A valid late call whose slot is open still plays. Keep
monitoring the original call. A separate offline request may start only with its own fresh
admission after the conflicting lease ends. Test unsupported direct decoding with a one-worker
sample instrument. Do not skip the attack, lend the device thread or start a second authority.
See [sample delivery](../native.md#sample-pages) and [offline cancellation](../engine.md#117-offline-audio-and-cancellation).

### Native calculations

| Case | Enumeration and independent check | Result |
|---|---|---|
| Selection | Vary portable eligibility, exact native target, qualified helper, native grant and equivalence. Start unpinned or with a native or portable origin on another machine. Hold all common requirements true. Filter eligible candidates by profile and compare to portable-first selection. Without equivalence a saved origin is exclusive. | 96 combinations, 40 portable, six native, 50 unavailable. No retry after failure is part of selection. |
| Replacement | Permute a load request before its exposure attempt, retirement before three independent confirmations (exit, group empty, I/O drained), and one attempt to start a replacement. Assume the other disposal conditions hold. Compare accumulated confirmations to the last confirmation's position. | 630 orders. 210 load releases, 42 exposures, 126 permitted replacements. A request arriving after retirement cannot revive the original generation. |
| CPU shares | Independently assign 0–10 tenths to ordinary work, two deadline workers and the bridge. Compare their sum with subtracting reservations from one available core. | 14,641 combinations. 1,001 fit. Separate checks for ordinary plus bridge and deadline work falsely accept 3,355 more. |
| Cumulative stop | Use rates 44,100, 48,000 and 96,000 Hz, quanta 64 through 1,024 by doubling and one to four quarters of a period of CPU each cycle for a still-running call. For cycles 1–128 compare repeated integer subtraction with a cumulative threshold of the larger of two periods and 20 ms. | 7,680 observations. 6,759 reach the stop. Resetting each period misses all of them. An elapsed-only stop fires early in 505 cases. |

## Foreign records

Retire discovery and execution together. A host can preserve the original data without
interpreting it. It cannot restore a missing effect by loading an old binary to produce
a new freeze. A native helper runs a verified Craft entry only. A file grant, paid licence,
wrapper, offline command or headless export changes none of those rules.

**Pinned checks.** At SoundCraft `6d26c3317e52`, inspect these paths under `crates/`.

| Path | Observation | Cutover test |
|---|---|---|
| `mix/src/instances.rs:38–57,114–126` | Collects inactive and master strips, inserts and instruments. The test factory skips third-party creation. | Observe the distributed build with synthetic records in every position. Verify no discovery or instance creation even with a previously populated cache. Compare a built-in reference through playback and bounce. |
| `ui-egui/src/mix_window/plugin_menu.rs:121–153,260–273,313–317`, `engine/src/cmd/{clap,vst3}.rs:18–21`, `playback/src/callback.rs:1248` | Menu, metadata, command and editor paths exist independently of processing. | Exercise both menu paths, search, rescan, editor reopen and headless dispatch. Require zero callbacks to the removed facilities. A label comes from saved data only. |
| `engine/src/cmd/plugin_state.rs:25–69` | A state setter addresses track and slot. | Move the old occupant while an update is pending. Reject the old write even if the next occupant has the same plugin ID. |
| `engine/src/io/bundle.rs:55–61` | Bare and bundled session text reach the same versioned reader. | Open both, save a copy, recover and undo explicit replacement. Never dispatch the old prefix. Test a previous reader refusing each new file before repair. |

`Cargo.lock:1703–1705` pins craft-libs `33da5638d0064983fb747f023e9b7e7e5aec3ada`.
In `crates/scraft-format/src/mixer.rs:434–452,472–479`, state is optional text.
Malformed base64 decodes as absent and setting empty bytes clears the field.
In `session.rs:411–425,794–798,817–842`, format 3 is the maximum. The writer picks
the minimum required version from three features. The reader checks it before repair.
Just raising the maximum still lets an otherwise plain session save as version 1.
Require the new marker in the [writer calculation](../apps/soundcraft.md#7-persistence).

LoopCraft remains [study evidence](../apps/loopcraft.md#1-snapshot). Require A11
before A3 and test its outer envelope against the actual previous reader before any
cutover. The earlier study reports version repair. A bumped field alone is insufficient.

### Affected workflows

Checked the task, proposed route and access columns of the [SoundCraft](../../redesign/apps/soundcraft.tsv)
and [LoopCraft](../../redesign/apps/loopcraft.tsv) inventories. These are supplemental refusal
tests within the existing [audio groups](../needs/audio.md#4-the-rest-of-the-inventory).
They do not promote grouped IDs to standalone product studies. External product behavior
was not reverified here.

| ID and inventory label | What would be needed | Test the boundary |
|---|---|---|
| SC037 Audio Units hosting | External instruments, effects and note processors | Refuse a scanner or editor even in a helper. Keep inert inserts and note sources. |
| LP038 Fruity Wrapper | Select a foreign bridge for an instrument or effect | No compatibility switch. Reopening a saved rack cannot request a launch. |
| LP099 CLAP | Load an installed third-party unit | No installed-library lookup by saved ID. Replacing the occurrence requires an explicit Craft binding. |
| SC087 PatchWork | Parallel and serial children in one slot | Permit fixed internal DSP or separate host slots. No child-loader call. |
| SC089 Metaplugin | Oversampled graph with independent child latency | A single processor can report its own delay. It cannot manage arbitrary hosted children. |
| LP020 Minihost Modular | Restore a legacy modular rack | Retain the rack's opaque state. No traversal into external instances. |
| LP081 PatchWork | Route several installed units inside one slot | Test two parallel paths. A host-owned chain does not recreate the nested rack. |
| SC100 RNBO | Export a patched device to another host | A Craft build cannot claim to emit a foreign plugin. |
| LP037 FL Studio as a VST plugin | Embed the workstation with separate outputs | No app-as-plugin target or surrogate local service. |
| LP100 FL Studio Mobile | Continue a phone sketch on desktop | A separate partial file route only. Require an independently verified grammar, picked bytes and validated project adoption. No phone execution implied. |

The first nine remain excluded. A host chain never grants an audio `nest@1`. Of the
30 shared audio grades, 07, 23 and 30 already record losses, 29 is blocked and 24
requires same-block note delivery. Prove 24 on the portable path. The native quantum
cannot satisfy it. Counts remain eight buildable on paper, 17 with loss and five blocked.

### Preservation calculations

- Enumerated four marker sets (none, inert, kit, both), all eight combinations of the three
  existing writer features, four state inputs (absent, empty, `??`, `YQ==`), four owner
  labels and two container labels. Simulated a JSON round trip with the maximum of the
  feature requirements. All 1,024 cases matched version selection by precedence. Omitting
  the marker check understated 768 versions. Of 512 cases with inert state, a decode and
  reset model lost 256 distinctions. Container labels do not test a real bundle reader.
- Across all 16 frozen output masks for four buses, 15 nonempty requests and two source
  stamp states, compared subset inclusion with checking each requested bus. Only 65 of
  480 cases had exact coverage. Accepting any overlap allowed 285 extra. Without valid
  coverage use the [missing-state rules](../persistence.md#15-old-documents). Never write a
  dry substitute from live recovery into a bounce.
