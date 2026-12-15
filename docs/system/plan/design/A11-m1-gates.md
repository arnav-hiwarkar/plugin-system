# A11 M1 · 15 December 2026 · proposed replacement for D04 §§1–2,5–6
All milestones are paper design. Source hashes in A11-m1-inputs.md relative to cur, including the D06r3
fallback verified against the same manifest by basename. EC 212e73e0a0af, FC 9a5b06ca4b9f, PC f488dbacd4bb.
Kit owns gates, adapters own native evidence. No execution or approval implied.

Read each numbered gate in order on its branch. Numbers in parentheses refer to D04:196–218.
A guard compares current principal chain, grants and generations, exact pin, open recipient, incarnation,
occurrence, request, cancellation, recipient snapshot and demand. Compare relevant evidence available at that
gate, including actual backing and producer closure for transfers. A failing guard goes straight to E1.
The observing gate is recorded separately from the unique reason owner. No unchecked hit or later transfer.

|Home|Obligation and branch|Owned failure codes|
|---|---|---|
|Freeze F1 capture (2,3,14)|Owner thread fixes ticket below before input, one per recipient or fresh arming. Queue takes its own frozen cut, live takes its current cut. Resolve installed entry and initial approval.|NotHosted, Off, MissingEntry, Denied (initial or outside grant)|
|Freeze F2 child|scratch_for issues fresh prepared snapshot and route under intersection of parent rights and child scope, shared charge and cancellation. No inherited Ready. Parentless headless needs own F1.|NoParentAuthority|
|Bound B1 declare (4,5,+)|Seal read AND write scopes before any read. Static or equivalent cached declaration, optional metadata-only plan. Each bounded probe repeats B1–B5 and R gates within ceilings. No write expansion.|UndeclaredAccess, BadPlan, RangeAboveCeiling, RoundLimit (probe limit)|
|Bound B2 resolve (5,12)|Bind immutable projections, graph, selector, stage, edge, actual decode and transitive parents. A changed parent invalidates descendants. Bind preallocated views per armed unit.|Unsupported (including selector/rate), MissingInput, Cycle|
|Bound B3 admit (6,7)|Seal closure, sample identities, live CPU/device bytes, worker count and cumulative work including children. Charge before use including plan, cache and validation. Wait or retile equivalently only off live path. Preallocate latency, tail, pre-roll, resets, deadline and aligned fallback at arm.|OverBudget(needed,limit,unit)|
|Bound B4 lookup (13)|Guard before lending a plan, cached or saved result. Rebuild expectation independently, verify bytes, success and ordered parents. A bad candidate is a miss. Validated result hit skips compute to H2. A plan hit resumes declaration. Metadata plan lookup uses this same gate before B1 consumes it.|Ineligible when no fresh route|
|Bound B5 dispatch (13)|Before each operation resolve actual arguments, direction, verb and nested effects under initiating origin. Issue move-only authorized proof, including for metadata plan before it runs. Never dispatch raw session.|InvalidOperation|
|Run R1 submit (8,9,13)|Guard immediately before guest or device submission, including a plan or probe. Kit worker uses lent tiles or host kernels privately. No guest for closed recipes. No guest, lock, allocation, wait, log or last drop in callback.|Failed(trap, timeout, device or resource loss, worker failure)|
|Run R2 check (10,+)|Require nonempty evaluation demand, exact layout, extent, finite words and full coverage. Host records every deciding read and negative query against frozen projection. Seal actual emissions or typed proposal. No private mutation escapes.|Invalid(output, diff or empty demand)|
|Hand off H1 insertion (13)|Guard and verify sealed evidence at each reusable insertion. No carried state reuse. A skipped insertion grants no right to deliver.|CacheIntegrityFailure if mandatory storage fails|
|Hand off H2 publish (1,11,13,14)|On recipient path atomically guard and consume Checked for each actual transfer including conversions and final writer. Evaluation adds no undo. Branches H3–H6 execute inside their applicable final claim.|RefusedByHost(reason) including protection or destination refusal|
|Hand off H3 adoption (16)|Compare exact reviewed choice, Job review generation, current selection when consumed and policy plus all scoped witnesses before adoption. Progress, worker completion and checkpoints never commit.|Conflict(review, scope, policy, selection or publication head)|
|Hand off H4 apply (19)|Session only. Apply ordered change below, install history and native state together or discard all.|Empty (valid no-op)|
|Hand off H5 armed|Bounded lock-free claim orders unit vs invalidation by lineage, loop, position, length, sequence and predecessor. Advance wet state only on success. First miss closes lineage, advance independently authorized aligned dry or silence, no automatic restart. Fresh admission starts F1 off path. Bounce wet or fail.|Late, Discontinuity|
|Hand off H6 durable (16)|Offer only one atomically replaceable object or one directory generation behind an atomic root. Flush staged members and receipt, guard at root switch, persist directory before acknowledgment. On restart read committed root before cleanup, discard unreferenced staging, block ambiguous or corrupt sets and older readers. Never complete an uncommitted switch on restart.|InterruptedSet|
|End once E1 (15,17)|One serialized winner per recipient, unit and arming. Guard failure precedence before a win is revocation, cancellation, stale identity. Fence immediately, reclaim loans after quiescence. Shared work settles independently. Earlier transfers stand.|Revoked, Cancelled, Stale (closed, superseded, changed pin, revision or demand)|
|End once E2 (18,20)|Record one outcome and observing gate per occurrence × generation × route. Mark permitted historical preview stale, forbid fresh derivatives. No saved LastIssue. Re-evaluate every writer. Process death loses volatile tickets, durable outcome follows H6 receipt.|No second ending|

B3 reserves a conservative cap before any earlier optional work, then tightens at sealing. A plan cannot
borrow future admission. E1 classifies lost authority after approval even if a call reports Denied.
MissingEntry concerns the installation, MissingInput the bound data. Cancellation observed anywhere signals E1.
H6 drops arbitrary multi-path sidecar publication until journal recovery is proved. Readers without atomic
visibility get no such offer. Kill after member one, before switch and after switch. Expect old, old, whole new
respectively on a process crash. After power loss accept either intact generation before durable acknowledgment.

    ChangeTicket = Frozen { document, incarnation, original_serial, snapshot, consumer, route,
      occurrence, target, demand, effect_time_values, principal(user, origin_chain, entry, digest),
      authority_generation, request_generation, policy_generation, selection_if_used(ids, generation),
      review_if_job(choice, generation), cancellation, parent_if_child }
      + Bound { read_scope, write_scope, projection, limits }
    Proposal = { label, ordered_ops, private_payloads, host_witnesses }
    Outcome = Committed(receipt, one_native_undo) | PublishedResult(receipt)
      | Empty | Conflict(detail) | Denied | Revoked
      | Cancelled | Stale | Invalid(detail) | Failed(detail) | RefusedByHost(other_gate_code)

Freeze fixes only Frozen. Bound appends once. Host witnesses include occurrence birth, field stamps and values,
ranges, absent members, gaps, relations, affected uses and selection order, active item and mask where relevant.
Compare every dependency, including restored values with advanced stamps. No whole-revision fallback for Jobs.
Without tracking withhold the offer. Propose waits for explicit review, Edit uses invocation authority.
Under exclusive native ownership rebuild on current head, compare external facts to capture and each verb's
relations to evolving draft. Earlier creates alone supply local handles. Reject forward references, duplicate
writes, invalid intermediate states and extra derived effects. Allocate outside history. Validate final graph,
names, locks, tracking, expansion, scratch and undo capacity, then compare full publication head and Result
heads again at swap. No speculative head reuse. Preserve serial, redo, dirty and notifications on refusal.
Result-only publication updates the joined head and dirty state without authored undo.
Include principal and inverse in one nonmerging step. Redo uses native payloads. No guest replay.
A 500-key Job survives unrelated B on current head, undo keeps B. Change then undo target L conflicts.
Cancel after worker completion before adoption leaves no keys. Re-review same choice also conflicts.

Basis D04:75–93,157–218,379–471, R04c:78–94,138–169, D13b r3:20–38,173–193,
D08 r3:48–54, D44 r2:12–56,69–96, D40 r2:15–32, R11:298–319,375–408.
