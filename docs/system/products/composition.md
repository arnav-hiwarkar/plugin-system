# Qualify the task a user can finish

[Study guide](README.md) · [Per-source proofs](proofs.md) · [Binding](../engine.md#24-binding-capability-negotiation) · [Access](../permissions.md) · [Performance protocol](../compute.md#comparison-protocol)

A tracker can have a working panel, a fast renderer and a successful analysis job while still
exporting the wrong shot. Prove that the result the artist reviewed reaches the intended
placement and writer. Apply the same rule to a grammar correction, solver trial, audio repair
and data merge. This is a proposal to test against API 4. It does not add a permission, change
a file format or qualify a host.

## One author declaration and one host report

Start with the [five-entry example](../video/authoring.md). Let the author name a user task
in the development tests. Generate dependencies from existing typed entry declarations and
the test's named actions. Require a separate case for each optional path the publisher advertises.
Prototype this in the test runner before considering any manifest addition.

| Action under test | Required entries from that example | Data the app must resolve |
|---|---|---|
| Apply a single-image glow | glow | Current picture, parameters, color, extent and writer |
| Apply a wipe | sweep | Valid cut, two endpoints and both time maps |
| Play approved stabilization | stabilise | Saved track for this source key, required live inputs and permitted output |
| Analyze and adopt through a review page | track, review, stabilise | Fresh input projection, authorized job start, eligible adoption and a working consumer |
| Reopen the approved result with analysis off | stabilise | Committed record and matching source. No job, review page or new approval granted by opening |

Generate the 32 enable combinations for those five entries on each target. With all other
preconditions held true, each single-entry task has 16 eligible configurations. The three-entry
task has four. Run a second matrix with a missing implementation, denied input, expired session,
stale selection and absent source independently. The two unrelated entries must never affect
whether tracking works. An eligible configuration still needs the remaining authority and data.
Expose the first unmet condition in the Plugins window with a drill-down to all causes.

For each required entry choose **one complete implementation** for its target under D196.
Then check the connections in the same installation, document occurrence and authority lifetime.
One entry may use a GPU graph while a different session entry runs in Wasm. Two partial candidates
for the same requirement cannot be spliced. A probe with a Wasm-only preview and a helper-only
export must fail before invoking either for a task that requires both routes from one candidate.

The runner should report the package digest, host build and target, case ID, requested entry
versions, selected implementation per entry, unavailable operations, relevant grant generations,
input revisions, reference output and actual sink receipts. Keep opaque identifiers local. Show
the author a reason such as “Review is enabled. FilmCraft cannot analyze the incoming side of
this cut.” A rejected case must identify the missing operation without disclosing an inaccessible
clip name. Prefer the existing host offer and diagnostics if they can generate this report.

## Handoffs between entries

Use the existing [isolated entry model](../permissions.md#1-the-model-in-one-page), typed Job
inputs and host-owned drafts. Reuse the validation sequence below. Keep the actual proof of
freshness in the app. A source key for replay cannot serve as a live ticket to accept edits.

| Step | Kit responsibility | App responsibility | What invalidates it |
|---|---|---|---|
| Start | Authorize caller and callee for this invocation. Propagate the caller ceiling. Bind a fresh operation identity. | Freeze the selected projection, allowed intervals and affected objects. | Grant change, document switch, lost focus where required or unavailable target. |
| Compute | Page immutable inputs under one budget. Record dependencies on reads, including reusable results. | Supply only declared inputs, detect changed interpretation or revision, and cancel outstanding leases. | Undeclared source, missing page, overrun or retired generation. |
| Review | Hold output privately. Project display data to the authorized view and keep a staged edit separate. | Show the actual affected set and destination, including indirect changes. | Review closed, recipient changed, base moved or hidden dependency discovered. |
| Adopt | Revalidate all required live authorities and claim this result at most once. | Serialize the claim with the native transaction. Record an outcome or a recoverable operation identity. | Stale ticket, lost grant or invalid host predicate. On uncertain outcome consult the journal before retrying. |
| Deliver | Check audience and release policy again on downstream calls, cached views and file handoff. | Resolve saved versus live dependencies and verify receipt from the actual sink. | Revocation before handoff, changed dependency, incompleteness or wrong output identity. |

Apply the strongest applicable existing rule. WordCraft checks the actual authorized text edges
and proposal scope through acceptance (D190). GridCraft reruns the selected trial on a closed
native calculation graph (D144). SoundCraft checks the ordered set of allowed source fragments
(D122). A reviewed transfer follows the durable consumption protocol (D172). Do not make a generic
“accept blob” method that can bypass any of these checks.

**Revocation has a boundary.** Before adoption, revoke the source while the review page has a
cached derived result. Also invalidate dependent handles, sessions and cached projections, including
those owned by a different entry. After an authorized edit, preserve the user's document and undo
history. Reopening can use independently committed, permitted state under its saved-data policy.
It cannot reissue access to the original document, file or private inputs. Already handed-off
outputs follow the existing broker journal. Revoke before the next item. Never promise retroactive
erasure. Test both orders at every handoff.

**Constrain the flow at the host.** A renderer's display surface is not a readable file handle.
Private presenter material must stay out of public thumbnails, logs, accessibility output and
fallbacks. A plugin able to read and publish can encode its input in an output. Carry the
conservative set of visible input classes through private state and joins. If the host cannot
demonstrate separation, deny the combination or require a separate user-reviewed release permitted
by policy. Labels supplied by the guest are insufficient. Do not claim detection of every covert
channel. Use the [privacy rules](../permissions.md#12-privacy-and-activity) even for local files.

## More power without a wider grant

- **Multiple placements.** First let the host collect user-selected placements and expose only
  namespaced published controls from matching approved instances. Test one bulk gesture over eight
  audio inserts. Reject the entire linked write if one placement becomes ineligible. An aggregate
  panel needs independent access to every target. Existing single-placement own-data rights must
  never enumerate matching installations. Consider a typed multi-selection operation only after
  demonstrating why the ordinary scoped transaction cannot implement this.
- **Fast editors.** Keep drag capture, meter interpolation, focus, contrast and preview compositing
  in Craft UI. Send bounded patches and final committed values. Pause the guest panel for 500 ms.
  Verify that audio, ordinary controls, cancellation and native panel recovery remain usable. On
  review cancellation, neither autosave nor an observer should have seen the temporary state.
- **Last operation.** An audio dither or print separation check can only claim finality if the app
  names a qualified terminal stage. Inject a resample or color conversion downstream. Withdraw that
  promise or move it into an explicit final host operation. Verify the delivered samples or plates.
- **Optional native code.** Use a separately granted contained process only where its target has
  passed containment and data transport tests. No direct editor pointers or raw device handles.
  Loss of the helper invalidates unfinished work. Host graph and Wasm alternatives must qualify
  independently before selection. A native helper cannot unlock network, shell or loopback access.

## Performance gates that can fail

For each selected [host case](proofs.md) run the same native action, guarded guest implementation
and host-planned implementation where applicable. Compare equal precision, same enabled operations,
same scope, same output path and the actual writer. First reject missing work, stale output and
wrong quality. Then compare plan, execution, copies, idle load, interruption and end-to-end latency.
Apply the [defined targets and A/A controls](../compute.md#comparison-protocol) independently.

| Pressure test | Arithmetic and rejection condition |
|---|---|
| Three RGBA32F surfaces at 3840 × 2160 | 398,131,200 bytes before history, conversion or staging. One additional full input copy at 60 Hz moves 7,962,624,000 payload bytes per second. Refuse a supposed resident path that downloads the picture for its panel. |
| Two manual bilinear sampling passes at 7680 × 4320 | Eight reads per output pixel give 265,420,800 visits. One additional full validation traversal reaches 298,598,400, over the proposed 268,435,456 limit. Count the actual lowering before admission. A split submission cannot reset the budget. |
| Stereo at 48 kHz with 64-frame blocks | The entire device cycle is 1.333 ms. Four serial inserts taking 0.35 ms each already exceed it before the mixer. A good average ratio against native cannot rescue missed deadlines. |
| One source, two views and a writer | Record every conversion and physical copy. Hide the panel and compare sink bytes. Change the source once, verify all dependents invalidate, and ensure the second view cannot trigger a duplicate solve. |

[Wasmtime interruption](https://docs.wasmtime.dev/examples-interrupting-wasm.html) distinguishes
fuel and epoch checks. Keep guards in the measured build. Measure host operations and already
submitted GPU work separately. Exercise cancellation between bounded chunks and during submission.
Do not infer target speed from an engine description or assume linear float filtering. Test available
formats and use the [WGSL precision rules](https://www.w3.org/TR/WGSL/) when defining comparison
tolerances. A driver fault, lost device or missing hardware run cannot earn an output claim.

## Order and ownership

1. Keep the [first writer proof](../video/README.md#first-vertical-slice) ahead of feature work.
   The kit owner and both adapter owners retain the exact package and consume the wrong-plane control.
2. Add a joint negative test while the independent second picture and typed time projection are
   being introduced. The host owner changes a source during review. The access reviewer revokes
   after a cache hit. The writer reviewer substitutes a stale plane. All three must be detected.
3. Apply that test to the text pair and a workbook trial before generalizing a receipt type.
   Generate the simplest portable author example only after the second adapter rejects the same
   bad request for the right reason.
4. Qualify interactivity and real-time work separately. Publish an offer only for measured profiles.
   Record unsupported modes alongside the product name. Keep remote accounts, device control and
   proprietary runtime compatibility outside the local architecture.
