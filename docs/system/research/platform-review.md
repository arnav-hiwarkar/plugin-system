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
launch. A missing worker blocks code. A missing selected asset or expired entitlement
blocks its consumers under the declared contract. Offer manual local import and recheck.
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
