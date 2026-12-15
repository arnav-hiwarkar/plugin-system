> **Integrator note (09:21 UTC).** Recorded from the private cache, sha256 `6c3278e12c866c5a…`, Sol Medium, Mac. Verdict: hold the vote; revision 2 stays in force. Its three required changes are not sent to a new contract writer: per the owner (09:17 UTC) the first working path (FP1) sorts every required change into blocks the first private picture, design in parallel now, or before a supporting release, and the next contract revision applies only the first bucket. The export publication boundary is first needed where export first appears.

# R04d · Independent review of the revision 4 contract candidate

15 December 2026 · R04d · Sol Medium · Mac. Pins EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f,
PhotoCraft f488dbacd4bb. Candidate SHA-256 47edf7e1352fdc4a63f67f5cfb50dc9f878d0f25eeb1abde40fe1b52cb16e76c.
Input SHA-256 prefixes: PACKETS 0407f4e1315b6408, r3 52645a8eb2d5255a, R04c bd883946e8d31ec9,
A13 replies 1bc2ca67ebeb7172, change table 0e2fa981f06cf16f, self-check f58c2e476a45a93d,
V04 28bcbb43613caa7e, V06 84e2b6436124e088, PK-SIG-R b1449a322135acad, PK-CONSIST 0623b680fc231361,
PK-VAL 1e734bea7c1c0a83d, assigned AM1 0d9e6f2088e6b6b2, reviewed AM1 3eba734758ddb944, A11 562d6a5ca98b5c3d.
Full digests including supporting ballot and citations are in input-digests.sha256.
Source reading and arithmetic only; nothing built or run.

**Hold the vote into force.** X captures all 24 A11 clauses literally and all eight V04 withdrawals are gone
(counts). The 73 change-table spans cover every substantive change (count). Independent diff counts 311 removed
and 299 added lines in 88 hunks, 776→764 total, with blank-line alignment outside the table and zero content
changes outside its spans. V06 is only partly integrated. Design revision 2 remains authoritative.

The deciding counterexample is a revoked export targeting an existing movie. EffectCraft calls
plugins-effectcraft/crates/export/src/encode.rs:425 and passes the real destination through
plugins-effectcraft/crates/export/src/pipeline.rs:1006 to plugins-effectcraft/crates/export/src/out.rs:26.
That open truncates before finish. Failure cleanup can remove the target (:1017–1024 in pipeline.rs).
A checked borrow consumed before an async write cannot authorize its eventual publication. Revocation after
the check but before the actual irreversible operation wins unless a single native owner serializes both.
X:166 and :321 state the desired boundary without specifying the mandatory private-stage path.

R04c replay (count five): change 1 open (owner table improved, metadata branch still ambiguous); change 2 open
(Glow mostly reconciled, PC selection and EC adjustment extent); change 3 open (PK-VAL plus V06 reconciliation);
change 4 closed (coverage estimate corrected); change 5 closed in words only (phase/fixture map supplied,
graph and exact route scope pending). PK-CONSIST 1 and 10 substantively present. Conflict 9 reflects the vote
in words. Conflicts 5 and 12 remain partial. The full clause and conflict matrix is R04d-m3-replay.md.

## Section verdicts

| X section | Verdict and required text or evidence |
|---|---|
| §0 One page | **Revise.** Say sound is deferred beyond P6 and remove dry fallback from the first qualified sound route. Define the public Result shape or label it host-only pseudocode. |
| §1 Common guarantee | **Revise.** Retain the 24 clauses. Replace raster failure row with clearing affected views and stopping exports. Distinguish future sound proof and first qualified stereo gain. Link 14 duties to the two missing §1.5 rows (validity and offer). |
| §2 Requests | **Block.** Add PK-VAL private leased staging, local checked terminal claim serialized against invalidation, and refuse unguardable exits. State ordered metadata subroute and map the seven named legacy gates through their actual owners, with one reason per terminal result. Remove historical-preview exception from E2. |
| §3 Ports | **Revise.** Keep named bindings and closed defaults. Give Fit(rule) a registered mapping and put the EC layer source vs composition adjustment cut in the preset. Draw optional planning as a bounded metadata subroute before final declaration and binding. |
| §4 Validity | **Block.** Keep separate 7/16 schemas with explicit canonical absent messages, live authority outside D and fresh delivery through P6. Amend :306 (D cannot stay outside itself), :319 (name procedure versus F6/F7 fixtures) and :321 (normative terminal handoff text). Record that saved production reuse needs K-16 and a separate policy vote. |
| §5 Change | **Revise.** Add first-profile undo/redo veto, exact captured base and Result head on joins, future-only durable Result proof. Keep two-base publication and no computed reads. |
| §6 Jobs and carried state | **Revise.** Keep private staged Job semantics. Sound beyond P6, silence on loss and explicit rearm after revoke, master gain first, EQ after proof. Keep guest audition deferred. |
| §7 Grants | **Accept.** Exact digest and reinstall, explicit preview approval for the built digest, owner chooses appearance. Clarify cross-reference to terminal Revoked code if an operation observes Denied. |
| §8 Authoring | **Revise.** Keep 13 nonblank / four authored lines and 20 expanded / 18 bundled concepts (counts). Explicit SDK Result alias or remove pseudo-error claim. Pin applicable AM1 S and O rules with exceptions. Name PC selection split and withhold affected PC selections. Retention window goes to owner. Add the EC adjustment cut. |
| §9 Removals | **Accept.** The listed removals keep receipts, route checks, explicit opt-in rounds and measurement gates. |
| §10 Coverage | **Accept.** 13–47 is a planning estimate of possible matches out of 406 gaps. Set seven named D44 PC routes as the inherited count unless the eighth is named, without converting the estimate to a capability count. |
| §11 Decisions | **Revise.** Integrate V06 adopted and provisional lines with explicit owner holds. Replace old browser “open” text with named refusal. |
| §12 Fixtures | **Revise.** Add sentinel overwrite at open and cancellation after staging, exact interleaving around final commit, stale view clear, metadata gate order, PC selection hold, and unrelated undo veto. |
| §13 Trickle-down | **Block.** Define K-11 CPU centre and EC control before FC P5, K-13 P7, COUT v2 and protected reference reader-floor timing. Add RGB U8 raster Apply first and per-depth qualification, FC supported writer and unsupported entry holds, no history/saved delivery or protected references through P6. Keep graph and installed proof owed. |
| §14 Reversals | **Revise.** Move universal ancestry route hold out of withdrawal conditions. Retain the 30-gap threshold and mark that its status join is still owed. |

## Three required changes

1. **Make publication one guarded, irreversible action.** Kit and editor owners replace H2 and align H1/H6 and
   adapter instructions. Private staging only across await, with opaque leased work and a fresh destination-bound
   single-use checked proof at each recipient. Serialize final comparison and native rename/send/swap with every
   invalidation. Make metadata planning its own admitted branch and name the old-to-new gate order. Add a P0
   no-plugin existing-movie sentinel and P5 two-order fixture. Cancel or revoke before commit preserves old
   bytes and produces no success. Commit first publishes once. Withhold routes where the terminal ordering or
   atomic visibility cannot be provided.
2. **Apply V06's release and policy decisions as one delta.** The leads amend §§1,2,4–6,8,11,13 against the M3
   matrix. Clear affected views and require fresh P6 delivery. Resolve undo veto and exact future Result joins.
   Make CPU centre a prerequisite and keep GPU/temporal K-13 in P7. Apply the protected reference, PC RGB U8
   raster Apply, per-depth and FC software writer rules with owner-held route losses explicit. Defer sound
   and guest audio under the voted scope. Keep PC selection, PSD, nested display, H2 scope, retention, signing
   and release tradeoffs pending their owner decisions. Record outstanding co-lead countersignatures.
3. **Finish the small SDK reference and audit hooks.** SDK/guide owners define Result's public error boundary
   and the missing normative AM1 references, spell the EC adjustment cut and canonical native absent field,
   and publish one comparable walkthrough inventory. Keep four authored Glow lines and host-owned colour and
   finish selection. Test both an ordinary smaller EC layer and the composition-space adjustment. Reconcile
   D44's seven named PC routes and the missing eighth claim separately from real coverage.

## Vote sheet

| Decision | Selected design for next candidate | Alternative | Installed check owed |
|---|---|---|---|
| Terminal output | Private work and fresh guard plus irreversible action under one owner | Guard enqueue or finish only | Existing bytes, revoke/cancel between staged write and commit, inverse race order |
| First release | Fresh unary raster only, actual eligible consumption, views clear on loss | Retain marked history, saved delivery or advance sound | Warm viewer/picker/writer, unavailable build, restart and eligible twins |
| Glow | Four authored edits, one explicit Halo recipe, host-owned verified return | Host proxy, growing Halo or implicit integer downgrade | Real pixels at same demand, default bindings and hidden-colour reload |
| Legacy graph | Reader and writer prerequisites per route, protected reference floor at first protected write | Advance a broad GPU/compatibility bundle first | CPU-only strict writer, old reader refusal and independent no-plugin controls |

No runtime evidence exists behind the fixture claims. The settled review result is a drafting hold and a
bounded next version, with source-level evidence for EffectCraft's destructive open.
