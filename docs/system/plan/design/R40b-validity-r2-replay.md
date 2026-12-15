# R40b · Replay of the validity rule, revision 2

> **Integrator note (Fable, 15 December 2026).** Task R40b, file written 08:34 UTC. Replay review of [D40 revision
> 2](D40-validity-rule-r2.md): all 30 replay rows agree; revise fields and roots; emission and upgrade portability are
> blocked. It advises neither lead to vote yet. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R40b · plugins-effectcraft `212e73e0a0af` · plugins-filmcraft `9a5b06ca4b9f` ·
plugins-photocraft `f488dbacd4bb` · plugins-craft-libs `51a9d4eea55d`.
Sol Medium independent review; source reading and arithmetic only. All four HEADs and seven inputs matched.
All outcomes below are design predictions. D40r2 line numbers refer to the reviewed draft.

## Replay

A = accept the candidate as current; F = refuse it; U = the draft alone leaves the route open.
The valid rows assume complete evidence, current rights and unchanged semantics except where the case changes them.
Provisional and historical display do not qualify as current. Reuse may bind a valid candidate to a new scope.

| Case | Independent result | Draft result | Agree |
|---|---|---|---|
| R38 S1 · same-ID reinstall | F. Root or live binding differs even when the ID matches. | F | Yes |
| R38 S2 · equal-stamp LUT rewrite | F. Resolve and hash the bytes parsed, or withhold current status. | F | Yes |
| R38 S3 · font substitution | F. The selected face or fallback sequence changes. | F | Yes |
| R38 S4 · different source, same descriptor | F. A new root differs. Unresolved live media supplies no current proof. | F | Yes |
| R38 S5 · pooled carried state | F. Work observing prior instance state has no reusable profile. | F | Yes |
| R38 S6 · tile order, growth, NaN, cancel | F. A changed visible order or growth outcome is unqualified, arithmetic NaNs canonicalize, and interruption discards the work. | F | Yes, if the fixed reservation guarantees guest-visible growth outcomes |
| R38 S7 · undeclared Job input | F. A Job with session reads is live-only. | F | Yes |
| R38 S8 · equal digest, different grants | F. A grant for one binding cannot authorize another reader. | F | Yes |
| R38 R1 · unread edit inside declared window | F. The committed packet or operand changes despite equal eventual observation. | F | Yes, valid refusal |
| R38 R2 · trim changes undeclared span | A. No span packet, and a cached result can be rebound after revision changes. | A | Yes |
| R38 R3 · equal source support after trim | A. Reuse the chunk after validating the reader's new projection. | A | Yes |
| R38 R4 · same error, different locale | A. The canonical error code is unchanged. | A | Yes |
| R38 R5 · other entry's grant changes | A. The changed grant is outside this binding and its dependencies. | A | Yes |
| R38 R6 · receipt written beside PC params | A. The authored projection is unchanged. | A | Yes |
| R38 R7 · otherwise equal duplicate | A. Bind to the new placement and grant. The placement ID is outside the packet. | A | Yes |
| R40 §2.1 · linked grandchild changes | F. Rebuild child closure before the decoded-composite cache hit. | F | Yes |
| R40 §2.2 · EC proxy swap | F. Both new-path and in-place rewrites change the root. An unresolved current binding has no proof. | F | Yes |
| R40 §2.3 · FC relink, equal name/size/ends | F. A same-path or other-path copy with altered middle bytes changes the root. An exact copy belongs under R40 §3. | F | Yes |
| R40 §2.4 · OS face update | F after resolving the new face. An explicitly frozen old face still serves its own snapshot. | F | Yes |
| R40 §2.5 · driver/device change | F for the affected GPU closure. A CPU expectation cannot be inferred from the GPU miss. | F | Yes |
| R40 §2.6 · promote preview to full | F. Demand or actual coverage/quality fails comparison. | F | Yes |
| R40 §2.7 · revoke, Rasterize/Convert to Layers, then export | F at eligibility; U with D40r2 alone; F with D47's checked adoption. Native warm and purged paths still need migration. | F at eligibility; U at route | Yes within D40r2 |
| R40 §2.8 · owner ID reused after undo | F. Old scope cannot commit, and namespace/high-water protects retained record edges. | F | Yes |
| R40 §2.9 · changed upstream plugin-derived data | F. The requested parent and live reader/producer rights must all match. | F | Yes |
| R40 §2.10 · wall time/locale affects result | F. Ambient observations disqualify this result. Canonical codes cover R4's distinct case. | F | Yes |
| R40 §3 · second machine | A with equivalent local closure, exact build and current authorization, under a trusted portable seal. | A | Yes, conditional |
| R40 §3 · move project folder | A after resolving equal bytes/interpretation and using the semantic index. | A | Yes |
| R40 §3 · compatible editor update | A if every relevant operation actually has equivalent semantics and the stored proof matches. | A | Yes, conditional |
| R40 §3 · unrelated layer edit | A. Only affected placements and dependents advance, so unaffected work keeps its scope. | A | Yes |
| R40 §3 · draft then return to full | A after rebinding the retained full result to the current full request. | A | Yes |

Inputs to the recount are R38's S1–S8 and R40's §2.1–§2.10 (8 + 10 = 18 stale attempts), and R38's R1–R7
plus all five R40 §3 rows (7 + 5 = 12 valid cases). Agreement is all 30 listed rows under their stated
premises. Before, stale accepts were S2 and §2.7; unknowns were S4 and §2.1, .2, .3, .5; the remaining
11 refused. After, eligibility refuses all 18 with zero stale accepts. One of those 18 remains unresolved
at delivery in D40r2 alone. D47 closes it on paper. The valid-refuse count falls from four (R1, machine
move, folder move, update) to one (R1). The two previous valid unknowns were R2 and the unrelated edit.
These are eligibility counts with repeated families as listed. They measure neither shipped routes nor
the frequency of temporary refusals while acquiring roots.

At the pins, EC LUT loads are stamp-gated and PC's source-image cache returns a hit before decoding
nested content. These are migration sites, not evidence that any proposed check runs.
plugins-effectcraft/crates/effects/src/utility.rs:446
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:384

## Seven guest fields

Test for an encoding alias rather than a SHA-256 break. Hold the other guest fields fixed and change the
old field's effective value. D40r2:32–64 supports the following only if an independently projected native
dependency is mandatory wherever work occurs outside the packet.

| Dropped from the guest tuple | Counterexample tried, and whether a conforming recipe aliases |
|---|---|
| offer | A granted effective feature chooses a high-precision branch versus an 8-bit branch. The declared answer changes `messages`. A hidden host choice must change the applicable execution profile or native parent. No alias with that dependency. |
| demand | Request half versus full with the same source. A guest that renders to different physical grids gets different task inputs; a host resize of identical guest bytes is a native child. A higher-resolution candidate cannot qualify against the wrong coverage. No alias for the same phase and contract. |
| signal | Same scalar bytes interpreted as straight versus premultiplied alpha. Tag in `messages`, `sources` interpretation or the selected parent's identity. A host-only conversion requires native proof. Checking only the output tag would miss this input change. |
| clock | Sample the same frozen parent while a guest oscillator is evaluated at time zero versus one. Declared time changes `messages`; an unused timeline offset intentionally shares the key. |
| controls | Change an effective radius, including a sampled default, with the same picture. The resolved wire value changes. A lane edit that leaves the used value equal may share the key. |
| state | Change the seed or immutable initial-history operand. The seed changes the packet, and the referenced backing identity changes its source/resource/parent entry. Hidden carried state is ineligible. |
| program | Reverse two guest calls with the same operands. Actual wire order or the exact pinned program changes. Different host-only dispatch/grouping that affects output must change the profile or a native node; if no identity changes it is a recipe omission. |
| reads | Swap interpolation weights while retaining the same ordered images. Resolved weights differ on wire, or in the native sampling node's reads. Swapping the images changes the selected ordered parents. |
| composition | Give the same guest plane to host composites with opacity 0.25 and 0.75. The guest key is deliberately equal for the identical guest plane. Reusing it as the final composite would alias; the required native composition key and sealed child rule out that reuse. |

| Kept | What breaks if removed |
|---|---|
| domain | Identical packet/payload bytes and pin could satisfy a different ABI or output semantic contract, such as a data plane versus a mask. |
| producer | A replacement package under the same ID can produce different pixels with identical input packets. A live check for the current pin cannot make an unbound key distinguish cached producers. |
| implementation | The same WASM and packet can cross a changed NaN, engine or numeric implementation. A reused semantic revision already creates this failure if the declaration is false. |
| messages | Radius, clock or sample selector changes become invisible when underlying roots and parent identities are unchanged. |
| sources | A source reference with the same selector and slot can resolve to different file/proxy bytes or a different indexed row. |
| resources | An external LUT at the same resolved slot can change without changing the package root. A declared in-pin model does not make this field redundant. |
| parents | A selected upstream result (e.g. mask pixels after a native edit) can change behind the same operand reference. Ordered binding is also needed for noncommutative operands. |

No unconditional alias from dropping the nine fields for a complete, conforming recipe. There is an
equal-key/different-output witness under a false semantic declaration. The same qualified native shaper
revision can be retained across a rounding change. With all its hashed inputs equal, a changed glyph
position produces different pixels under the same native D, and the old sealed pixels can still qualify.
Require a per-field ownership map for hidden host work and normative cross-machine binary encoding
(including scalar byte order, stable typed reference encoding and a versioned schema). Test changes in
host-only signal/conversions and effective controls/dispatch with identical guest packets.

## Emission at the three pinned sites

| Site | Pinned behavior and required creation point |
|---|---|
| FC GOP | The exact hit constructs `Taken` from `want_pts` at plugins-filmcraft/crates/codecs/src/gop.rs:992. The PTS-keyed map can replace an equal-PTS row at plugins-filmcraft/crates/codecs/src/gop.rs:844. Create evidence at decoder completion, carry access-unit/row provenance beside `DecodedFrame`, attach it at `store_output`, and forward at lookup. Disambiguate equal-PTS rows in the index/cache or refuse them. Nearest-earlier keeps its own proof. Raw-to-finished crop/rotate or resident-to-CPU conversion needs its own emission on the transformed backing; recovery needs a new allowed CPU plan. plugins-filmcraft/crates/codecs/src/video.rs:9; plugins-filmcraft/crates/codecs/src/gop.rs:781; plugins-filmcraft/crates/codecs/src/gop.rs:894; plugins-filmcraft/crates/codecs/src/gop.rs:1097 |
| FC VideoToolbox | Submission passes the PTS in the refcon; the callback ignores its PTS and duration and uses that refcon to build `DecodedFrame`. Register a session-scoped token on the actual read access unit at submission. Mint only after successful returned image copy and unique returned timing/row correlation. Refcon alone witnesses the submission; equal callback timestamps alone cannot disambiguate rows. Reject ambiguous, missing, contradictory or retired completions. plugins-filmcraft/crates/platform/src/videotoolbox.rs:121; plugins-filmcraft/crates/platform/src/videotoolbox.rs:136; plugins-filmcraft/crates/platform/src/videotoolbox.rs:147; plugins-filmcraft/crates/platform/src/videotoolbox.rs:316 |
| EC decoded picture | `push_decoded` maps no PTS to zero, converts a picture and stores only PTS, draft and frame. Mint on completion after decoder/index correlation, with observed timing when present and a separately verified exact row witness for any untimed output. Preserve the evidence in the cache; a substitute keeps its actual identity and cannot seal as the requested row. plugins-effectcraft/crates/media/src/craft_source.rs:2056; plugins-effectcraft/crates/media/src/craft_source.rs:2059; plugins-effectcraft/crates/media/src/craft_source.rs:2501; plugins-effectcraft/crates/media/src/craft_source.rs:2512; plugins-effectcraft/crates/media/src/craft_source.rs:2521 |

There is no `Emitted<T>` at these sites today. Under the proposed API an adapter or guest cannot mint
from a request. A privileged emission module can still attach request-derived identity to an unrelated
completed view if the constructor accepts that identity. A private constructor and successful backing
prevent neither a mislabeled completion nor a false claim by the issuer. Require an opaque,
producer-specific completion witness carrying the actual row, selected backing and execution outcome.
The issuer derives identity from that witness, and the reader independently projects the expectation.

The kit compares actual root, track, row/interval, correlated access unit, rendition/quality, signal,
coverage, executor and backing against the request's exact or bracket support and ordered parent set.
It also checks success and current authority. It cannot prove correct decode or math, truthful witnesses,
or that the expected plan itself included every required operation. R34 §4.3 shows why matching bypass
pixels and receipt bytes do not prove the pinned filter ran.
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:255
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:644

## Roots, costs and the six file sequences

D40r2:133–137 uses decimal GB and 1,000,000,000 B/s. Inputs 4, 40 and 100 GB are 4,000,000,000,
40,000,000,000 and 100,000,000,000 B. Divide each by the rate for 4, 40 and 100 s per hash pass.
A separate same-rate serial 40 GB traversal adds 40 s, for 80 s in total. Actual storage throughput,
snapshot acquisition/copy, output verification and decode are unmeasured. Hashing during a copy can
share the traversal and is bounded by the slowest stage.

R40 and r1 comparison inputs are 3840 × 2160 pixels × 4 channels, at 2 or 4 B/channel. One plane
is 66,355,200 or 132,710,400 B. Five inputs cost 331,776,000 or 663,552,000 B, and six planes including
output cost 398,131,200 or 796,262,400 B. At 24 fps one new 2 B/channel plane per step is
66,355,200 × 24 = 1,592,524,800 B/s. Five 32 B roots plus assumed 2,048 B packet material give 2,208 B
of hash input per key after issuance. An FC hint reads 2 × 1,048,576 = 2,097,152 B. R40's 100 GiB
input is 100 × 2³⁰ = 107,374,182,400 B, a different input from r2's 100 GB.
plugins-filmcraft/crates/engine/src/relink.rs:29
plugins-filmcraft/crates/engine/src/relink.rs:69

D40r2:224–228 uses 500 eligible results, 0.20 s rerender and 0.02 s reuse each, all roots available.
The products are 100 and 10 s, a 90 s saving. Charging the same scenario one newly required 40 GB root
on the reuse path leaves 100 − 10 − 40 = 50 s of the quoted saving, before any other transfer costs.
If both paths acquire the same root, charge both. This verifies arithmetic only.

Each case starts with a 40 GB camera asset and a cached result for old root A. B changes an image-bearing
middle range and keeps the sampled ends unless stated. “Refused” means refusing the tested candidate
for the current live request. A recompute may still supply fresh output. Export uses the acquired
frozen snapshot. Where a route promises the path at commit, acquire and publish under that version policy.

| Sequence and candidate | Interactive live request | Final export |
|---|---|---|
| In-place A → B, preserve size and mtime | **Refused rightly** for A. Available changed ctime triggers refresh; if metadata and watcher miss, A can only keep frozen-snapshot or provisional status for display. | **Refused rightly** for A; a stable reread hashes B. |
| Write B elsewhere, then atomic rename over A before lookup | **Refused rightly** for A. Reopen the binding when file identity changes. A held old descriptor can still serve its explicitly frozen request. | **Refused rightly** for A. Open the new version before rooting; a valid pre-rename pinned export may finish under frozen policy. |
| Coarse-time network volume, A → B between ticks, no watcher signal | **Refused rightly** for A as current. Provisional A may linger indefinitely if no full validation is scheduled for an apparently unchanged live binding. | **Refused rightly** for A. Stable B invalidates it; if active writers cannot be excluded or snapshotted, refuse rather than infer stability from stamps. |
| Growing recording, request latest complete row beyond A's end; no coordinated snapshot | **Refused rightly** for the A candidate; old prefix may be displayed with its captured extent. A new immutable capture can serve only independently proved rows under its own request. | **Refused rightly** for this latest request without a stable version. Acquire a stable complete view or wait for recording to finish. |
| Explicit relink to byte-identical copy, same interpretation/rights | **Accepted rightly** after the full root resolves and the new scope binds. Before that, current reuse is temporarily refused despite equal bytes. | **Accepted rightly** after stable rooting. An old filesystem locator cannot veto a verified key. |
| Backup restores byte-identical A over current B, with saved stamps; A proof retained | **Accepted rightly** for A after refresh and full validation; any displayed B remains provisional until then. **Refused rightly** for B as current. | **Accepted rightly** for A after resolving and rooting the restored file; B refuses. A backup with differing bytes follows the B case. |

None of the six permits a stale current accept under the provisional rule. In-place and coarse-network
cases can show old pixels for an unbounded time. Copy and restore can incur a temporary valid refusal
while awaiting a pass. The growing case gives no current delivery where the requested stable version
cannot be captured. Make the source-binding state explicit and require a live-path revalidation trigger
independent of metadata changes, with provisional status until it resolves. For a commit-time path
promise, define a host version/lease that couples path validation and publication, or refuse that policy.
A full hash of a staged copy still only identifies the captured bytes and cannot certify source stability.

## Upgrade and second-machine admission

D40r2:36, :43 and :215 effectively delegate compatibility to the kit profile registry and owners of native
operation revisions. It names no approver or qualification record. A wrong unchanged revision admits
the old result and can contaminate descendants; a wrong bumped revision needlessly refuses valid work.
A later bump drops mismatching keys going forward. There is no explicit withdrawal of an existing bad
equivalence, including portable copies. Require a qualified manifest mapping exact executor/operation
builds to semantic revisions, plus withdrawal of a build/revision association, evaluated for the whole
closure. Use exact operation builds where equivalence is unqualified.

“Trusted portable CPU” requires versioned domain/schema and recipe/key, exact package root and entry,
qualified CPU engine and native operation revisions throughout, declared packet, rooted selectors and
resources, ordered checked parents and their selected output identities, successful outcome, coverage and
representation tied to exact output bytes. Authenticate that bundle with a locally provisioned trusted
issuer. Check current revocation and exact local build and rights, and create a new local scope. Old
allocation epochs and grants are not portable. D40r2:218 describes these requirements but leaves the
canonical signed envelope and concrete policy transport unspecified.

An honestly labeled result from B fails a request pinned to A. A trusted but buggy issuer can execute B
under a stale ID-keyed executable handle, derive the A producer tag from the request, and sign A's key
with B's returned bytes. The receiving machine can verify every signed byte and recompute A's inputs yet
accept B's pixels. The same trust problem applies to a falsely qualified CPU native build. Bind the seal
to the actual loaded module and its verified assets and entry at invocation, and document that a trusted
issuer that lies about execution remains outside the proof.

## Agreements and conflicts across drafts

- D48 §3.6 agrees with D40r2:35, :39. The manifest's declared pack digest enters the exact package root,
  and the actually loaded pack digest enters resources. The outer root's domain tag and the model's raw
  file SHA-256 need a specified mapping or both encodings in the resource identity.
- D48 §3.4–5 rehashes on first process load and relies on a read-only installed file. D40r2:113–120 needs
  the same immutable bytes for verification and inference. Hash one permanently immutable backing and
  load from it, or reacquire before use. Path, mode bits and an earlier hash cannot certify a later load.
- D48 §6 describes adopted media and live inference. Require checked explicit adoption under D47,
  preserve the live model dependency until that succeeds, and give native inference a qualified or live-only
  profile. If it is a reusable, precomputed native parent, qualify actual backend, support and input closure.
  Stateful session reads cannot enter the reusable guest profile. Scope the bit-identical promise to
  retained authored bytes; new conversions have separate identity.
- D48 §9 fixture 4 must actually repin the occurrence. Installing B and reopening a document still pinned
  to A leaves A eligible if its model, exact build and rights still hold (D48 §3.8 and D40r2:216).
- D47:308–329 closes the adoption escape at design level. Warm and purged arms require the exact pin;
  failure aborts before child fallback. D40r2's route-open replay remains accurate for the standalone text.
  The pinned methods still consume raw cache surfaces or take the fallback.
  plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1085
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:216
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:284
- D40r2:101 allows independently proven untimed rows; D47:327 rejects missing EC PTS categorically.
  Adopt the stricter initial route or specify and test the independent exact row witness in both drafts.
- D40r2:283 preserves historical viewing when the original build is missing; D47:66 clears with a missing
  pin or revocation. D48 §6 also proposes a marked PC historical rendition and EC input-only display.
  Define a historical-only surface, distinguish a missing pinned build from explicit revocation, and decide
  whether a model-missing hold or badged EC bypass can appear there. D47's R/K and checked adoption
  must reject all such displays. D47's publication guard also needs the D40r2:150–151 live-path policy
  explicitly wired into routes that promise commit-time freshness.

## Verdicts

| D40r2 section | Verdict | Required text or evidence |
|---|---|---|
| The rule | Accept | Retain independent expected recipes and ordered proof. |
| Fields and live scope | Revise | Add the normative encoding and dependency map; guarantee guest-visible growth outcomes and add hidden host-work and cross-machine fixtures. |
| Evidence at production | Block | Specify completion-witness APIs and their provenance through reordering, duplicate PTS, raw/finished transforms and fallback. Give the kit a verified actual executable identity. |
| Roots for mutable files | Revise | Specify provisional-to-rooted transitions, trigger independent of stamps, stable acquisition and commit-time path semantics. Coordinate model storage. |
| Replay | Accept | Keep the eligible/route distinction and all compatibility/trust premises next to the counts. |
| Native owners for undefined cases | Accept | Require current recursive closure, rooted proxy and relink acquisition, and the actual execution profile at admission. |
| Upgrades and a second machine | Block | Need authority and qualification for compatibility, live withdrawal, and a canonical portable envelope, issuance and revocation policy. |
| Chapter edits | Revise | Carry the stable binding and executable-witness constraints into the receipt and persisted-result chapters; resolve D47/D48 conflicts before adopting replacement text. |
| Falsifiers | Revise | Add wrong unchanged compatibility revision, withdrawn seal, actual B mislabeled A, live file growth, and metadata-blind refresh. Retain the two-arm adoption fixture. |
| R40 disposition and open decision | Block | Name D47's checked route API as a release condition. Require agreement on historical display and prohibit first-release current delivery without the original authorized build. |

**Three changes required before a vote**

1. Specify canonical, revocable issuance and admission. Bind completions to actual row/backing and actual
   loaded executable. Qualify semantic revisions and define portable verification and withdrawal.
2. Define rooted live-source states, acquisition and publish-time freshness. State what triggers full
   refresh despite equal hints and require the same immutable backing for model verification and use.
3. Adopt D47's checked consumption and explicit adoption contract, including all fallback paths, and
   reconcile historical display and missing-model/build behavior with D48. Require warm and purged fixtures.

**Both leads cannot vote on the rule as written.** The open evidence, compatibility and route conditions
affect which outputs can count as current. No runtime behavior or timing was verified.
