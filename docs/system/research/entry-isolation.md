# Can two entries safely share a session instance?

**Historical review of D47 and D58.** D117 adopted separate mutable instances. The [later review](authority-review.md) follows authority across host calls, recovery and retirement.

Keep one package mailbox and immutable compiled code. Give each entry its own mutable state, further separated by live document and access scope. An entry grant can govern new host calls in a shared instance. It cannot govern access to bytes already there.

The earlier design put all session entries for a package and profile in one instance across documents. The current [engine §§6.2–6.4](../engine.md#62-authority-contexts) and [permissions §4](../permissions.md#4-one-gate) separate them. Suppose a command reads a private caption in document A and keeps its last result for redraw. A panel with no caption access in document B can see that result without requesting a read. Conversely, a panel can change a pending choice that the command later uses with its own rights. Both grants can be valid throughout. Rechecking handles, clearing transfer spans, hiding SDK methods and retiring on revocation all miss this case.

## Where to draw the boundary

1. **The host assigns identity.** Mint an opaque engine authority for the installed digest, variant, generation, app session, profile, entry, live document instance (or none), audience and effective access. Include any narrower origin, mount, placement, bound inputs, field or selection scope and grant lifetime. Reuse mutable state only on equality. Use the host's existing scope identities and generations. When equality cannot be proved, start fresh. Two windows can differ even while showing the same document.
2. **Separate scheduling from memory.** Keep the session actor and its ordering. Route each message, coalescing key and reply to the matching authority and generation. Allocate lazily, apply each entry's own memory limit and charge all instances to the shared budget. An invocation with temporary rights gets a disposable instance. If a picker expands access mid-call, isolate before delivery, restrict all subsequent outputs and retire that instance on return. On narrowing or close, stop admission and invalidate dependent deliveries, views, watches and cached results before acknowledging the change. Leave unrelated entries running.
3. **Apply this beyond panels.** Keep one instance per uninterrupted Job segment under its own authority. Resume fresh. Pin audio to its authorized placement and stream generation. Pool compute without reset only inside an identical allowed input set. A narrower tile or time range needs a fresh instance or verified full reset including globals, tables, memory and host bindings. Purity sampling cannot establish isolation. For Wasmtime, retiring the [Store](https://docs.wasmtime.dev/api/wasmtime/struct.Store.html) releases its instances. Measure cold starts, first touch and peak resident memory alongside warm throughput before claiming the existing reuse figures.
4. **Respect process boundaries.** [Native §4](../native.md) treats a helper as a single trust domain. Different authorities require different processes. Under the existing one-helper document limit, queue and reap before switching, or declare simultaneous use unavailable. A pinned stream cannot share its helper with a differently authorized Job. Offer a compatible isolated variant where available. Keep the same separation for web workers and their retained data.

## Preserve the useful sharing

[SDK §§5, 7–8](../sdk.md) needs a migration. Limit arbitrary shared values and their wakeups to one instance. For cross-entry data, declare a bounded, versioned record with named writers and readers, binding, audience and lifetime. The host owns copies and revisions. By default deny undeclared routes. Check the writer, then check each recipient at delivery against every private input available to the producing instance, including inherited data. Apply the same rule to record existence, keys, counts, drag payloads and change events. A schema cannot establish where a value came from. Deny an incompatible write to a wider destination before it changes visible state. Keep sensitive data under [D65 and D97](../decisions.md).

- **Ruler.** In [example (i)](../sdk-examples.md), let the tool append bounded line coordinates and the Measurements panel remove or clear them in one canvas session. Both receive authorized snapshots and changes. Keep the live drag local. The pair needs no new permission prompt. Older packages relying on shared Rust objects must migrate explicitly.
- **Stabilise.** Keep [D60](../decisions.md) as a deliberate host-mediated route. Bind the approved Job to the input and target placement, validate its typed track and source revision at commit, then supply the committed value to that placement's Processor. Preserve undo and persistence. Package membership alone grants no access to another placement's working memory. Additional private inputs still constrain publication.
- **Commands and Jobs.** A record change carries no right to start privileged work. Intersect caller and callee rights for delegated calls. Require an independent host-authorized action to exercise wider rights. Show restricted progress in trusted host UI. Deliver guest text, fractions, completion events and store changes only to authorized observers. Keep user preferences behind trusted controls.

## Acceptance scenarios

| Fixture | Required observation |
|---|---|
| Change only A's private caption. Run command then panel in both documents, reverse the order and repeat with both grants live. | Panel text, accessibility tree, events and visible store metadata stay identical. Panel choices cannot change a privileged action outside its declared inputs. |
| Narrow a selection, end a picker invocation, switch audience and reopen the same file while replies are queued. | Each transition drops stale replies and retained restricted state. An unrelated panel stays usable. |
| Draw two Ruler lines, remove one from the panel, clear the other. Repeat with a second canvas open. | Overlay and accessible bars agree after each change. The other canvas receives no changes. |
| Run Stabilise on one of two placements. Change its source before commit, retry, undo and reopen. | Reject the stale result. A valid track affects only the bound placement and follows document history. No automatic restart. |
| Alternate disjoint compute inputs and request two native authorities with one slot. | Results match fresh runs. No overlap or slot reuse before confirmed process exit. |

Design review only. These scenarios remain unrun. The proposal addresses direct data and authority transfers. It makes no timing-channel guarantee.
