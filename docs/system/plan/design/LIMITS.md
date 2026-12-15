# Limits register · what the design cannot do yet, why, and who closes it

15 December 2026 · checkpoint 4 · integrator Fable. This is the one list of known limits for the three-editor
plugin design. The [queue](QUEUE.md) shows who is working on each. The chapters hold the evidence.

**Honest state.** Nothing in this design has run in an installed host. No number here is a measurement of the
new system. The best grade any capability holds is "expressible on paper". The
[capability audit](D17-capability-audit.md) walked 18 hard workflows: 7 expressible on paper, 7 partial,
4 unavailable, none higher.

## Rules for this register

- A limit keeps its original claim until evidence and an independent review change it. No row is closed by its
  own author.
- A native-only feature is never counted as plugin capability. A paper design is never counted as a working one.
- The end goal does not shrink. A row may end as "blocked by policy" or "blocked by an outside dependency", and
  then it says what decision or supply would unblock it.
- Every row names the first step that fails, the cause class, an owner task and a deciding test.
- Cause classes: SDK operation, host change, policy, hardware, licensing, external dependency, missing
  information.
- "Phase" is where the limit first binds in the [first freeze order](QUEUE.md#first-freeze-order). "D11" means the
  release plan still owes the phase.
- L-001 to L-015 are the audit's ranked list, kept in its order. L-016 onward come from the other wave 3 and
  wave 4 chapters and are not ranked yet. The "was" column maps the provisional numbers used in the queue at
  checkpoint 3.

## A · Ranked by the capability audit (CA1)

| ID | was | Limit today | What the artist sees | First failing step | Cause | Remedy proposed | Owner task | Phase | Deciding test |
|---|---|---|---|---|---|---|---|---|---|
| L-001 | L-12 | The actual writer can bypass the placement. FilmCraft's H.264 encoder also takes planes prepared ahead by frame index and size only ([D21](D21-receipts.md) §1) | A plausible but wrong final file | A direct-byte, preview or skip-existing route is chosen | Host change | Per-writer adapter and an output receipt ([D21](D21-receipts.md)) | A5 delivered, D23 running | 8 | Poison an existing file and a prepared plane, decode every writer variant |
| L-002 | none | The exact package pin and opaque state have no round-trip owner | A lost edit, or a placement that silently points at another build | First durable save | Host change | Framed placement record with stable owner and cleanup roots ([D19](D19-placement-record.md)) | PS1 running | 5 | Resave with the entry absent, with a wrong digest and with an old reader, then restore and edit again |
| L-003 | L-12 | A trap, a missing binding and an identity result can look the same. PhotoCraft's missing plug-in is quiet ([D08](D08-photocraft.md)) | A broken effect looks like a clean frame | Run or re-evaluate | Host change | Outcome per occurrence, generation and route, with strict preflight ([D04](D04-contract.md)) | RH1, RH3 running, RH2 ready | 1 | Trap entry A while healthy entry B shares its id |
| L-004 | L-13 | Revoked or stale work can survive a cache or the final hand-off | Old pixels are delivered after a revoke or replace | Warm lookup or adoption | Host change, policy | Eligibility rechecked at lookup, insertion, device submission and publication | RH1, RH3 running | 1, 8 | Put a barrier between lookup and publish, revoke, keep input bytes fixed |
| L-005 | L-02 | A requested time does not prove which picture was decoded, across clocks and renditions (A2-O2, D13e) | Wrong plate, echo or denoise, with no error | Resolve or acquire the picture | Missing information, host change | Immutable presentation index and a decode receipt ([D13a](D13a-temporal.md), [D21](D21-receipts.md)) | RH1 running, RH2 ready | 2, 8 | Replace one valid-size frame in a variable-rate file |
| L-006 | L-03 | Peer stage and project placement are conflated. EffectCraft collapses source and masked stages off-time (A2-O1, fails at the pin per [D06](D06-effectcraft.md)) | Missing masks or effects, or the other layer in the wrong place | Staged peer binding | SDK operation, host change | Stage and space carried in typed ports | RH1 running | 2 | Unique stage markers at the current and an off time under different stretch |
| L-007 | L-04 | Runtime placement and speed on signed macOS are open. The runner likely needs `allow-unsigned-executable-memory`, more than first assumed ([D13b](D13b-runtime-permissions.md)) | A package refuses to run, or runs far slower | Arm the signed runtime | Hardware, policy | Separately entitled runner, four-arm experiment D13b in [D10](D10-evidence.md) | PQ1 running. The experiment needs the owner's go | 7 | Signed runner against in-process on the same output, including retirement |
| L-008 | L-01 | FilmCraft's picture mapper ignores animated speed keys | A five-frame effect on a speed-ramped clip tracks the wrong time | Retime capture | Host change | One time map shared by preview, export, audio and handles ([D07](D07-filmcraft.md)) | A6 ready (D24) | 2 | Non-midpoint ramp, reverse boundary and hold against an independent integral |
| L-009 | none | Two pictures and two audio sides have no single transition offer | The wipe and the sound part company | Bind the second audio endpoint | SDK operation, host change | Linked clocks and one persisted offer | A6 ready (D24) | 2, 4 | Asymmetric video alpha with disjoint sound impulses and one missing handle |
| L-010 | L-09 | No sealed raster choices after the guest exits | Cannot pick one of three generated variants safely | Return the job result | SDK operation | `JobEnd::Choices`, a private candidate set, one adoption ([D13c](D13c-model-jobs.md)) | J1 delivered, review ready | 9 | Choose candidate two after teardown, then revoke and prove no edit |
| L-011 | none | Slot layout agreement does not prove portability between editors | Alpha joined wrongly, a lost spot ink, or an entry that cannot be placed | Offer match | SDK operation, host change | Negotiated semantics and versioned ports. Colour encoding on ports is brief B2 | B2 ready | 3, 4 | Same digest across adapters, one refused layout, one extra-plane marker |
| L-012 | none | No qualified live audio guest insertion | Gaps, a missing tail or automation drift | Arm against the mixer | Host change, hardware | Pre-armed state and qualified routing | Not assigned | D11 | Device-block deadlines and automation against an independently decoded bounce |
| L-013 | L-10 | An import report does not bind a durable lazy multistream source | Absent media, or the wrong track or time after reopen | Attach decoder identity | SDK operation, host change | Demux and source-provider glue | GR1 running (G2) | D11 | Reopen, random seeks, relink per stream, export receipts |
| L-014 | L-05, L-06 | UHD frame loans and resident time windows can exceed admission. Five-frame 3 × 3 at UHD is 373,248,000 device visits against a cap of 268,435,456. A whole-frame 32F kernel needs 1,392 to 1,519 MiB of named planes, and plain copying into a runner needs 18 planes where [D04](D04-contract.md) counts 12 | A high-end kernel is refused, or a wrong reduced result appears | Reserve | Hardware, policy | Literal schedules and measured budgets. On paper the five-frame case fits only as a revisioned host kernel at 144,428,400 visits ([D14](D14-gpu-memory.md)) | PQ1 running, D04 r3 owed by Fable | 7 | Global peak across bands, resident and cold 32F routes, a deterministic refusal when short |
| L-015 | L-11 | Recorded native jobs and gestures have no scoped plugin replay or mount bridge | An edit is lost, applied twice or sent to the wrong document | Mount, or resolve a journal step | Host change | Package-bound UI and replay brokers ([D15](D15-ui-session.md)) | C3 delivered, review ready | D11 | A stale gesture or Apply, and batch replay across two documents |

## B · Added by the other chapters (not ranked yet)

| ID | was | Limit today | What the artist sees | First failing step | Cause | Remedy proposed | Owner task | Phase | Deciding test |
|---|---|---|---|---|---|---|---|---|---|
| L-016 | L-07 | A result that depends on two layers cannot be delivered as separate layers (A1-O1) | Layered export refuses or bakes | Layer isolation at the writer | Host change | Native pair occurrence, D13d | GR1 running | 9 | Reopen a layered file and edit each layer again |
| L-017 | L-08 | Service-backed generation and other online features (PC097, PC098) | Not available | Any network call | Policy: plugins have no network | Stays blocked. GR1 states what a later owner decision would have to cover | GR1 running | none | None while the rule stands |
| L-018 | L-09 | Local generative fill has no qualified model. A 4 GiB pack cap and a quarter-of-RAM pool exclude the largest image models. Licences were read only as excerpts ([D13c](D13c-model-jobs.md)) | No generative fill yet, and later only with smaller models | Load the weights | External dependency, licensing, policy | Host inference service in the runner behind `craft-nn-1` | Licence read on primary pages, ready | 9 | One licensed model inside the caps produces three candidates on a named machine |
| L-019 | none | Video model jobs have no store for generated media in EffectCraft or FilmCraft | No generated clips | Publish the job result | Host change | Generated-media store per editor | Source trace ready | D11 | A generated clip survives save, reopen and relink |
| L-020 | L-11 | Session depth for script and automation plugins is unproven | A large script family cannot be hosted | First document operation beyond parameters | SDK operation, host change | First twenty document operations per editor (G3) | GR1 running | D11 | Three ranked script targets written against the list with no gap |
| L-021 | L-14 | 33 of 140 partial cases name no missing operation (EffectCraft 9, FilmCraft 3, PhotoCraft 21) | Coverage looks better than the evidence | The case join | Missing information | Audit each case, keep its grade until reviewed | CA2 running on Archbox | 10 | Every one of the 33 has a named limit or a reviewed upgrade |
| L-022 | L-15 | The consumer list is a positive list, not a census (A3-O1). The three host chapters add inventories. None is independently confirmed | An unlisted path can show or write a stale result | Any unlisted consumer | Missing information | Complete per editor, one stale-result fixture each | RH1, RH3 running, RH2 ready | 1 | A reviewer finds no unlisted path in a second trace |
| L-023 | L-16 | The first ranked lists are weak. After Effects filled all 100 slots from one store. Premiere Pro has 72 and Photoshop 60 of 100 at the lowest evidence tier ([targets](targets/README.md)) | "Top 100" is a shortlist, not yet a ranking | The adoption evidence | Missing information | Second pass with at most 40 slots per source, plus a long tail | T1b, T2b, T3b running | 10 | An independent breaker cannot move more than ten slots |
| L-024 | none | PhotoCraft's web build runs plug-ins today. No runtime option in [D04](D04-contract.md) covers a browser ([D08](D08-photocraft.md)) | Web users lose plug-ins, or keep an unsandboxed path | Choose the runtime placement | Policy, external dependency | A guest tier for the browser, or an owner decision to drop it | Owner decision 7. Design task ready | 7 | One entry gives the same pixels in the web build under the same limits |
| L-025 | none | Three gate defects in the editors today: FilmCraft `Session::execute` has no gate, PhotoCraft `authorize_render_command` passes when no gate is set, EffectCraft `Session::without_gate` is public ([D13b](D13b-runtime-permissions.md), confirmed by the integrator) | A permission the user denied can still be exercised | Command dispatch | Host change | Close each seam before any real consent | C1 delivered, review ready | 6 | A denied command fails on every dispatch route in each editor |
| L-026 | none | Custom kernels cannot be promised within 1.10 times native. Interrupt checks alone cost about 10% on paper ([D13b](D13b-runtime-permissions.md)) | Heavy custom effects render slower than built-in ones | The inner loop | Hardware, external dependency | Keep the 2 times custom tier in [D10](D10-evidence.md), prefer host kernels and shaders | PQ1 running | 7 | The four-arm experiment with a matched native control |
| L-027 | none | Derived data (tracks, mattes, analysis results) has no result kind of its own ([D16](D16-discovery.md)) | Trackers and analysers cannot hand results to other effects | Publish a non-pixel result | SDK operation | A third result kind beside pixels and edits | D22 running | 4, 9 | A tracker's result drives a second entry after save and reopen |
| L-028 | none | An effect cannot be placed on a source, only on a clip or layer use | Camera-level fixes must be repeated on every use | Placement | SDK operation, host change | Brief B3 | Ready | D11 | One source placement reaches every use and every writer |
| L-029 | none | No entry can analyse the final encoded output | Quality-control and loudness-after-encode tools are missing | Read the written file | SDK operation, host change | Brief B4 | Ready | D11 | An analyser reads the delivered bytes, not the pre-encode picture |
| L-030 | none | No named channel sets or deep samples on ports | Multi-pass and deep compositing tools are missing | Port declaration | SDK operation | Brief B5 | Ready | 3 | A multi-pass file round-trips through one entry with every channel named |
| L-031 | none | A saved result cannot be trusted once the guest is gone unless every value the guest observed was recorded ([D20](D20-saved-results.md)) | Export stops for a missing plug-in even when a saved result exists | Reuse a saved rendition | SDK operation, host change | Recorded observations re-checked by the host. A dynamic final delivery stays refused | D20 delivered, D23 running | 9 | Change only a probe picture: the reuse is refused. Change nothing: it is accepted |
| L-032 | none | Recovery paths are not all covered: autosave, queued snapshot and clipboard are the first escapes from disposable storage (A4-O1, A4-O3) | A recovered project loses or retargets a placement | First escape | Host change | [D19](D19-placement-record.md) gate at first escape | PS1 running | 5 | Interrupted replace, prior-reader refusal, clipboard and queue recovery |
| L-033 | none | PhotoCraft caches a pass-through under the filter's key, and no writer re-renders smart filters ([D08](D08-photocraft.md)) | An export shows the unfiltered or an old result | Export | Host change | "A qualified saved result, or the export stops" | RH3 running, D04 r3 owed by Fable | 8, 9 | Export after disable, revoke and replace gives a refusal or the right pixels |
| L-034 | none | An on-canvas tool cannot answer per-frame pointer feedback through triggers ([D15](D15-ui-session.md)) | Laggy or missing tool overlays | Pointer move | SDK operation | A host-evaluated declaration tier | Astra's vote owed (A6), keyboard walk ready | 4 | A keyboard-only and a rapid-edit walk of one canvas tool |
| L-035 | none | Publication can be incomplete: a failure or restart across sidecar and member moves (A5-O2) | A job reports success with files missing or attached twice | Drain and publish | Host change | Separate drain and publication records ([D21](D21-receipts.md)) | D23 running | 8 | Fail and restart at each member move with no false success |

## Claims withdrawn

The capability audit asked for three claims to be withdrawn. Fable accepts all three. Astra's vote is owed in
task A6. Until both leads agree, the chapters keep their text and this table is the warning.

| Claim | Where it was made | Why it goes | What stays |
|---|---|---|---|
| One typed raster entry already covers the EffectCraft layer bind and the FilmCraft transition end to end | [D03-merge](D03-merge.md) | No author binding and no installed proof across editors, before audio and layered delivery are even counted | The single-entry direction, as a goal |
| Keeping the previous result and adding placement state makes a missing or failing plugin safe across save, reopen and export | [D03-merge](D03-merge.md), [D04](D04-contract.md) | Today's paths include silent pass-through, loss of the exact pin and unchecked consumers | Retention and fail-closed delivery, as requirements |
| An in-process interpreter is about ten times slower and a runner leaves graph and shader speed unaffected | [D04](D04-contract.md) §4 | The ratio is outside guidance and older isolated tests, never an editor measurement | The runtime choice stays open until a guarded end-to-end measurement |

## Corrections made to earlier chapters

| Found by | Error | Fix |
|---|---|---|
| C1, C3 | Briefs called kit commit `7c9c70be34e1` the old kit. It is a clean 40-file snapshot. The old kit and its defects are at `68bd8c3e27f5` | Recorded in D13b and D15. Later briefs use the right commit |
| C3 | [D03-fable](D03-fable.md) used an attribute `#[param(animated)]` that does not exist. Parameters animate by default | Fixed at checkpoint 4. The first-plugin link C3 also checked is right |
| T1 review | The After Effects list took all 100 slots from one store | Method amended: at most 40 of 100 ranked slots from one adoption source. Astra's vote owed |
| A5 | D10 lost explicit BM1 references and engine names in editing | D10 r2 owed by Fable |
