# API 4 plan · entry point

Design and planning record for the 13–14 December 2026 engagement, from plugins-home `9142d80`. Nothing here is
built or proven in an app. **No host delivery gate has passed.** The live state, owners and objections are in
[LEDGER.md](LEDGER.md). This page is the map. Draft: the lead refines it as results land and finalizes it in P5.

## At a glance

- **Built:** nothing in any app. Every converted row is paper backed by dependency-free probes. No app, guest,
  codec or runner ran.
- **Waiting on the owner:** all implementation. Batch 1 of W8 needs ADR 0003 approved, API 4 reconciled with the
  goals milestone, and push and CI scope granted ([Before batch 1](#before-batch-1-owner)).
- **Decide now:** questions 2, 5, 9 and 10 ([index](#when-each-question-is-needed)).
- **Gate rows:** four installed rows pass the document validator: SoundCraft SC038, MaterialCraft MN112,
  TextureCraft TG174 and FilmCraft PR071. Each has two accepting reviews of its current hash, at least one of them
  a correctness review. That is a document check, not a delivery gate. TG174 still breaches amended X70(7) and is
  being rewritten. EffectCraft AE029 was rejected in every round from 3 to 16 ([Gate rows today](#gate-rows-today)).
- **Decisions:** the [decision log](#decision-log) marks each row Decided, Proposed, Open, Rejected or Redundant.
  The gate-runner rules X67–X70 are proposed. X71 (history operations and interacting axes) was adopted at 20:40
  UTC (ffac4fd).

## Terms

| Term | Meaning on this page |
|---|---|
| API 4 | The next plugin interface this plan designs. API 3 is the current wire API; goals step 5 freezes it ([goals](../../goals.md)) |
| Host delivery gate | A roadmap gate (Base, E0–E8, F0–F5, Text and later) that passes only when the real app runs the plugin and the check passes ([Gates in order](#gates-in-order)) |
| Study, join | One host's table that maps 100 sampled products to SDK operations, seams, permissions and a test ([joins/README.md](joins/README.md)) |
| Null outcome | What a do-nothing plugin leaves, so a test can tell it from a working one |
| Seam | A named place in an app's code, at a pinned commit, where the adapter connects |
| Converted row | A join row whose test is rewritten as cases with exact inputs and outputs and a held draw. Its status ends `+converted` |
| Gate manifest | `gates/<study>.tsv`: the converted rows a gate needs, each with its line hash and two accepting reviews, each review named with its role |
| Review role | `correctness` (oracle, feasibility, applicable X70 and X71 closures, declared residuals) or `recomputation` (figures checked and replay limits). The lead records the role after reading the review ([AR2](work/AR2-gate-method.md)) |
| Oracle | The independent reference that computes the correct output for a case |
| Held case, post-freeze draw | An input chosen after the row is frozen, so a plugin tuned to the known inputs fails (X65) |
| Receipt, cold receipt | A hashed record of an input and output that the verifier recomputes. A cold receipt would also show that the result came from a fresh dispatch, bound to placement, tick and parameters (X65). No runner exists yet |
| Round, stop condition | One rewrite of a converted row and its paired reviews. The stop condition is the proposed X70 test for when rewriting ends (see X70 below) |
| Observable (`obs.*`) | A fact the proposed gate runner itself would record in the app, such as which compositor drew a plane or which file fields were written (RN1, X69) |
| X, D, Q, O ids | X: decisions and objections in the ledger. D: design decisions in [decisions.md](../decisions.md). Q: ledger work queue items. O: owner items in decisions.md. Other codes name worker reports (CV pixel confirmation, RB row review) |
| Profile; `raster.effect`, `asset.preset`, `text.checker` | The three plugin kinds proposed for the first kit. A profile is the qualified subset one host offers |
| L0–L3, L1 slice | Adapter levels: L0 asset slots and the Plugins window, L1 processors and sinks, L2 document and commands, L3 elements ([adapter §8](../adapter.md#8-levels-l0-to-l3)). An L1 slice is one L1 workflow proven in one host pair |
| E8, F5 | The last EffectCraft gate (replay and freeze) and the last FilmCraft gate (both hosts again on clean installed builds) |
| Kit, Trust | Kit: the kit's own gate after Base; it also checks that a file install lands Off (X46). Trust: the consent surface with exclusive input ([roadmap](../roadmap.md)) |
| O2, O12, O13, O17 | Owner items in decisions.md: O2 SDK and kind support windows, O12 when to open network, local-service and device phases, O13 offline licence files, O17 whether every new public operation needs the owner |
| Sink | Every place a plugin's output ends up: viewport, preview, export, saved file |
| Gate runner | The proposed program that would drive the app, draw held inputs and record observables in place of row text (X68, X69) |
| Packages A–D | The ledger's four work packages: A host capabilities and coverage, B runtime and measurement, C SDK, author tooling and UI, D adversarial integration and permissions |
| Writer proof | One plugin's output written through each app's native file writers and read back |
| Text pair | WordCraft, then DesignCraft: the second host pair, for the text checker |
| Batch | One step of W8's 30-step build order, with at most two writers and one reviewer |
| Tier 2 | The full tier of EffectCraft's `run-gate.yml` CI, named in goals step 1 |
| D48, JSPI | D48 keeps web session entries closed. JSPI is a browser feature for suspending Wasm |
| Rule K | Proposed: plugin panels get no direct key, text or IME input (X43, owner question 5) |

## Validate the planning data

From plugins-home:

```sh
cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3
tools/xtask/target/debug/xtask joins docs
tools/xtask/target/debug/xtask seams docs/system/plan/joins ..
tools/xtask/target/debug/xtask joins docs --gates effectcraft
tools/xtask/target/debug/xtask joins docs --gates filmcraft
tools/xtask/target/debug/xtask joins docs --gates soundcraft
tools/xtask/target/debug/xtask joins docs --gates materialcraft
tools/xtask/target/debug/xtask joins docs --gates texturecraft
tools/xtask/target/debug/xtask products docs
cargo nextest run --offline --manifest-path tools/xtask/Cargo.toml --build-jobs 3 --test-threads 3
```

What each command checks:

- `joins` checks every study table against the 100-case sample, the seam inventory, defined SDK operations,
  permission families and null outcomes ([joins/README.md](joins/README.md)).
- `seams` checks each cited symbol at its pinned revision without fetching.
- `--gates <study>` checks that every converted row is named in [gates/](gates/) with the FNV-1a hash of its
  current line. It also needs at least two distinct review files in `work/`, each with exactly one line
  `Verdict <row>: accept <hash>`. So an edited row fails until two reviews accept the new hash. Before ae8af40 a
  substring match let `I do not accept <hash>` pass ([FR1](work/FR1-readme-review.md)).
- Each review is named with its role, `<file>=correctness` or `<file>=recomputation`, and at least one must be a
  correctness review. A missing, unknown or conflicting role fails. Before this rule (222a43b, 21:07 UTC) two
  figure-only recomputations could install a row a correctness reviewer had rejected. [AR2](work/AR2-gate-method.md)
  reproduced that on scratch copies of TG174 and of SoundCraft SC038 round 2: both exited 0.
- `products` checks the 24 samples and the [corrections overlay](../products/corrections.tsv).
- Run nextest after any data edit: `tests/products.rs` pins counts from the live docs.

What they do not check. These commands check names, offers, clause structure, membership, hashes, verdict lines
and recorded roles. The lead records each role after reading the review. The validator checks that a role is
recorded, not that the review did its job, and it does not read the reviews' reasoning. It cannot certify an
oracle, prove that a gate list is complete or show a post-freeze draw. A listed row can still pass after one of its
gate entries is removed ([RW1](work/RW1-readme-review.md); AR2 measured MaterialCraft with MG2 removed: exit 0).
If built, the runner must record the post-freeze draw and bind each cold attempt to the operand actually consumed.
Even then a cold receipt cannot show that the oracle is right or the gate list complete. Compare each manifest's
gate list with the proof plan by hand, and review the oracle independently.

Before installing a row, require two independent acceptances of the same revision, at least one of them a
correctness review. Correctness acceptance covers the oracle, feasibility, applicable X70 and X71 closures and
declared residuals. Recomputation acceptance lists the figures checked and the replay limits. AR2 asked for one of
each role. The lead adopted the weaker rule at 222a43b (21:07 UTC) because a second correctness review also replays
the figures it relies on: CV26 and CV27 both recomputed PR071's figures. The validator enforces exactly this rule.
Read both reviews for their actual scope, and resolve every blocking correctness finding on that revision before
installation.

## Gate rows today

Exits of the five gate commands at 21:14 UTC, run from plugins-home with the built validator (mtime 21:04 UTC, no
source newer):

| Command | Exit | Last line |
|---|---:|---|
| `--gates soundcraft` | 0 | `SO1/SC-R1 1` |
| `--gates materialcraft` | 0 | `MG2/MC-R1 1` |
| `--gates texturecraft` | 0 | `TC-S1 1` |
| `--gates filmcraft` | 0 | `F5/FC-R1 1` |
| `--gates effectcraft` | 1 | `review CV27-gates-confirm.md does not accept 1ec24ce3855d8b69` |

Every pass below is a document check, not a delivery gate. No app, guest, codec, writer, reader or runner ran for
any of these rows.

- **SoundCraft SC038.** Round 6 (`ad79817586c4d2b6`, installed 19:04 UTC) was the first installed row with two
  accepting reviews of its current hash. [RB48](work/RB48-sc-review.md) (recomputation) recomputed the header
  check against the pinned writer. [RB49](work/RB49-sc-review.md) (correctness) walked every field the reader
  consumes on reimport. SC038 reached two accepts in six rounds, with one review relaunched after a provider
  filter. No SoundCraft bounce, guest or reader ran, and the offline bounce and reimport proof remains open.
- **MaterialCraft MN112.** Round 4 (`ce17b55c2be46448`, installed 20:41 UTC, commit 57f849c) has two accepting
  reviews. [RB91](work/RB91-mc-review.md) (correctness) found no passing wrong implementation outside the declared
  residuals; four new faults inside them go to the catalogue. [RB92](work/RB92-mc-review.md) (recomputation)
  recomputed a subset and states its limits. It took four rounds and was the first row written under amended X70's
  enumeration. No MaterialCraft cook, guest, GPU, EXR file or runner ran.
- **TextureCraft TG174.** Round 4 (`68afe32bc9dc5a7c`, installed 20:57 UTC, commit 07978d0) has two accepting
  reviews: [RB105](work/RB105-tc-review.md) (correctness; no passing wrong host or guest outside the declared
  residuals) and [RB106](work/RB106-tc-review.md) (recomputation). It took four rounds. No TextureCraft guest,
  history, flatten, writer or reader ran. RB105 and RB106 accept this document revision, but it still conditions
  draw admission on reduced-precision faults, in breach of amended X70(7). RB105 measured 23.9% rejection of
  200,000 unconditioned attempts in its stored-word model, including the first attempt for recorded draw 6.
  Remove that condition from admission and keep the rounding comparisons as fixed or unconditioned controls.
  Regenerate the admitted records and seek both reviews of the resulting hash before crediting X70 compliance
  ([AR2](work/AR2-gate-method.md)). P15e is writing round 5 to clear the breach (ledger, 21:08 UTC).
- **FilmCraft PR071.** Round 16 (`872123ef68256186`, PX16, installed 20:50 UTC, commit 7d34edb) has two accepting
  correctness reviews for its four gate entries F2–F5 under FC-R1. [CV26](work/CV26-gates-confirm.md) found no
  surviving fault in the enumerated scope and checked separate positive controls for the Program buffer and the
  ProRes encoder operand. [CV27](work/CV27-gates-confirm.md) found no escape outside the declared residuals: its
  history faults need two Undo or Redo commands in a row, which the row declares uncredited (FilmCraft exposes
  single-step history only, X71). It took fourteen reviewed rounds (3 to 16). So the FilmCraft side of the first
  writer proof has a gating row, but no FilmCraft preview, ProRes export, guest or runner ran. It has no
  recomputation review, which AR2's two-role rule still asks for.
- **EffectCraft AE029.** `--gates effectcraft` fails, by design. Round 16 (`1ec24ce3855d8b69`) was rejected by
  both confirmations. CV26: the fixed red cluster at 10.0 cannot reach the working-float values the row's admission
  requires, because the pinned interpretation turns stored `0x41200000` into `0x41200001`, so a correct host and
  reference guest fail. CV27: a host that keys history pictures on (parent state, edit label) passes with
  eight-draw probability 1, and four more hosts pass because no history command starts below the top of the
  working line. PX17 writes AE029 round 17 alone, and PR071 stays as it is. CV28 and CV29 will review it, both
  for correctness (ledger, 21:12 UTC).

Every pixel round of the two rows before round 16 was rejected:

| Round | Reviews | What they found |
|---|---|---|
| 3 | CV1, [CV2](work/CV2-gates-confirm.md) | CV1 accepted; CV2 rejected both rows |
| 4 | CV4 | Rejected |
| 5 | CV5, CV6 | Rejected |
| 6 | CV7, CV8 | Rejected |
| 7 | CV10 | Rejected |
| 8 | CV9, CV11 | Rejected |
| 9 | CV12, CV13 | Rejected; CV13 found only one-sentence faults |
| 10 | CV14, CV15 | Rejected. CV15 found three faults outside the declared uncredited classes, each with a one-sentence fix, and nothing else; CV14 gave two tested fixes |
| 11 | CV16, CV17 | Rejected. Vertical reflection at the frame border passes both rows, and the faint witness never crosses a tile seam. Two faults can be named in text but proven only by a runner that observes them: which compositor delivered the FilmCraft preview, and EffectCraft's binary16 preview frames ([RN1](work/RN1-runner-observables.md) specifies those observations) |
| 12 | CV18, CV19 | Rejected, each with one-sentence fixes. CV19 judged the stop condition unmet: FilmCraft's preview delivers 8-bit sRGB, not a linear plane, and a tile witness on one axis misses a guest wrong on the other |
| 13 | CV20, CV21 | Rejected; both judged the stop condition unmet. Four one-sentence fixes between them, two found by both |
| 14 | CV22, CV23 | Installed, then rejected. CV22: a right-edge padding fault under an 8 px crop, and a one-ULP capture that flips binary16 tie bits. CV23: mirror-image padding faults, a disk-cache tier the host may never write, and binary16 packers wrong outside [0.5,1) |
| 15 | CV24, CV25 | Installed under the amended X70 (PR071 `15aa484dcf0c99e2`, AE029 `aeff5667df916de1`, commit 37a6cf4), then rejected. CV24: two pinned-host positive controls fail (ProRes float input; EXR channel RAM unreachable). CV25: Redo is never issued |
| 16 | CV26, CV27 | Installed under X71 (commit 7d34edb). Both accept PR071 and reject AE029 (above) |

CV23 judged that one sentence per fault will not reach the stop condition. So X70 (proposed, amended after
[X70r](work/X70r-convergence.md)) closes each fault axis by enumeration or declares it uncredited. The catalogue of
wrong implementations must be killed by fixed witnesses and is not an admission filter. PX15 wrote round 15 that
way, steered with the amendment. CV25's Redo finding led to X71, and PX16 wrote round 16 under it. A disk listing
can confirm that a cache entry was written. Proving that the reopened sink consumed that entry still needs
`obs.handoff`. The ledger tracks them.

## Decision log

Status at a glance. **Decided:** X4, X5, X9, X10, X12, X13, X18, X23, X26, X31, X33, X40, X42, X46, X54, X55,
X57 (installed-data part), X58, X60, X61, X62, X63, X64, X65, X66, X71 (adopted with changes, 20:40 UTC).
**Decided in part:** X3. **Specified, not built:** Q16. **Proposed, not decided:** D1 (owner question 2), X43
(question 5), X67, X68, X69 and X70 (the gate-runner rules). **Open:** X7 (until the L2 recount). **Rejected or redundant:** X47, X48, X49. Statuses follow
the ledger's resolution column. Each row's evidence and amendment history is in its linked report and in
[LEDGER.md](LEDGER.md).

Ids cited on this page but kept only in the ledger ([outstanding objections](LEDGER.md#outstanding-objections)):
X1 (the first SDK was specified at full size; D1 proposes a minimal core), X22 (browsers now list JSPI; D48 keeps
web sessions closed), X36 (EffectCraft scripts and FigCraft already reach the network), X39 (`scene@1` withheld),
X41 (live audio missed a 100 µs block, 2.870 ms maximum), X53 (DeckCraft and PdfCraft need local operations the
chapters lack). The objections carried into gates (X6 to X59) are listed under
[Objections carried into gates](#objections-carried-into-gates).

| # | Status | Decision | Evidence | Source |
|---|---|---|---|---|
| X3 | Decided in part | Tile, time and channel are work within one identical admitted scope, not separate grants. Pooling met the 5% lifecycle budget for the small 4K tiled probe (3.59% pooled, 7.01% on demand). Both dirty-page stress cases missed it, so per-tile fresh instances are allowed only with the pooling allocator and never with dirty memory. W09 leaves light interactive workloads open | measured | [W09](work/W09-runtime.md), [D1](work/D1-core.md) |
| X4 | Decided | Replay uses Wasmtime with fuel and a fixed, recorded copy-on-write setting. Keep wasmi off the measured glow and biquad routes: 14.79× and 7.09× native without fuel (7–15× slower than Wasmtime across kernels). wasmi is not an interactive runtime for those routes; qualify other workloads separately | measured | [W09](work/W09-runtime.md), [B2](work/B2-runtime.md) |
| X5 | Decided | "One package, many hosts" means unchanged entries under equivalent projections, qualified per entry and profile | source | [O1](work/O1-originals.md) |
| X7 | Open | Adapter cap: EffectCraft about 2,260 lines, FilmCraft about 2,515, just over 2,500. AL1 measured six seam mappings at 35.5 lines per M and 43.25 per L. FilmCraft fits only if L seams average 54.6 lines or less. At E8 and F5 run `xtask adapter-budget <app-root>` with declared hook ranges. The formal and the conservative count (adapter plus external wiring) must each be ≤2,500 handwritten lines; a 2,400-line adapter with 301 external lines fails at 2,701 ([P22](work/P22-adapter-budget.md)). Open until the L2 recount | paper arithmetic; measured seam samples (AL1) | [S2](work/S2-core-challenge.md), [AL1](work/AL1-adapter-lines.md) |
| X9 | Decided | The per-request compute `Plan` is not the author IR. Host-native editable graphs first; a shared Recipe only if the Mosaic test (Q17) needs it | source, symbolic probe | [C2](work/C2-authoring.md), [S1](work/S1-ir-challenge.md), [probe](probes/c2-recipe/) |
| X10 | Decided | Bit equality is promised for finite outputs only. NaN payloads are unspecified (canonicalization costs +126.6%) | measured | [B2](work/B2-runtime.md) |
| X12 | Decided | 22 hosts; ArtCraft deferred | source | [W01](work/W01-census.md) |
| X13 | Decided | Sample breadth: out of 10 public cases from other ecosystems, NoteCraft maps 6–7 and StencilCraft 6, so both keep their samples and add rows for the missing operations. Craft Anything maps 5, so it needs replacement rows for its own job (visual evidence, accessibility checks, caret edits). Network and process-launch cases are refused rows. Per-case maps agree on only 18 of 30, so treat them as leads. Installed: 3 NoteCraft, 4 StencilCraft and 11 Craft Anything rows added; all 18 displaced cases stay in reserves ([J13](work/J13-rows/rebalance.md)) | public, excerpt; two models | [S13](work/S13-samples.md), [S13V](work/S13V-blind-map.md) |
| X18 | Decided | FilmCraft `layers@1` reads only a host-picked clip (occurrence, track ID, `ClipId` at a pinned revision) at the current sequence tick. No track-position selector and no guest-chosen time, enforced at plan admission. Withheld until the F3 peer cases pass; native Track Matte Key keeps following the track | source, paper (pair-checked) | [D18](work/D18-layers-scope.md), [D18V](work/D18V-layers-check.md) |
| X23 | Decided | A host graph must fuse kernels or allow a custom kernel. Tiling alone leaves it at 1.71× native fused. Halos are derived, never authored | measured | [W09](work/W09-runtime.md), [B2](work/B2-runtime.md) |
| X26 | Decided | EffectCraft Jobs: tag undo entries by run and fold only the run's contiguous entries. A user edit during a run closes the group and stops the run; a trimmed baseline is an error. No rebase across user edits | source, paper (pair-checked) | [D26](work/D26-ec-negatives.md), [D26V](work/D26V-ec-check.md) |
| X31 | Decided | EffectCraft queue rows pin snapshot and presets at enqueue. Viewer and queue share one Source/Masked resolver with stage in cache identity. Live sampled lights stay withheld until both routes carry every light | source, paper (pair-checked) | [D26](work/D26-ec-negatives.md), [D26V](work/D26V-ec-check.md) |
| X33 | Decided | Consent renders on a host-owned decision surface with exclusive input. No guest layer may overlap it | source | [P1](work/P1-authority.md), [W11](work/W11-runtimes.md) |
| X40 | Decided | A join may only name operations the SDK chapters define; anything else is `missing:` | enforced by `xtask joins` | [R1](work/R1-w12-review.md) |
| X42 | Decided | `apply_preset` carries `E::Access: Has<common::OwnData, I>`, and a read-only invocation gets `Denied`. `pick_save` returns a move-only `Destination` with only `name()`, consumed by `create`. A replay after the action, session or revocation gets `StaleHandle`. `FileRef` stays the live read handle. No registry generator is needed for this | measured: 4 compile-fail and 3 positive doctests, each failure checked by rustc error code (E0277, E0599, E0382) | [V42](work/V42-x42-check.md), [probe](probes/x42-typed-files/src/lib.rs), [K1](work/K1-permissions.md) |
| X43 | Proposed | Awaiting owner question 5; current panel input stays until the owner decides. Rule K, narrowed by S3: plugin panels get no direct key, text or IME input and own no shortcut. Typed text reaches plugins only through bound property rows, one-shot command text questions (both already in ui.md and sdk.md) and a host Filter ([ui.md Open](../ui.md#open), item 4). Every affected control is listed, including collection rename and token search | source | [C3](work/C3-ui-seams.md), [S3](work/S3-proposal-challenge.md) |
| X46 | Decided (narrowed) | Narrowed by S3: the chapters already require installs to land off (permissions.md:14–35). The clean kit at 7c9c70be34e1 enables the entry for every app it names (`crates/ext-store/src/store.rs:200–202`, H5). At Kit, require a fresh unblocked file install to land Off in every named app. A blocked digest stays Blocked after reinstall. In the new host store only the activation boundary, or an isolated test host's synthetic decision, makes an entry Active. Trust and E2 still owe real approval and refusal evidence (R11 F6, PR11) | source | [G3](work/G3-author-loop.md), [S3](work/S3-proposal-challenge.md) |
| X47 | Redundant | Redundant (S3): document-api.md:81–106 and persistence.md:546–589 already require stable identity for saved references. Carried as acceptance tests (renamed target, removed parameter) for macros and expressions. S4 upheld X9 (X55); the runtime Mosaic test (Q17) remains open | source, scratch probe | [G1](work/G1-authoring-ways.md), [S3](work/S3-proposal-challenge.md) |
| X48 | Rejected | Rejected for the first kit (S3): the FilmCraft adapter can rebuild both clocks from native fields (four scratch tests). An editable EffectCraft shot returned from FilmCraft is qualified later with the existing fragment contract | source, scratch tests | [CP3](work/CP3-shared-features.md), [S3](work/S3-proposal-challenge.md) |
| X49 | Redundant | Redundant (S3): [permissions §11](../permissions.md#11-plugin-to-plugin-commands) already requires a typed bounded reply. The SDK binding completes it when plugin-to-plugin commands are offered | source | [CP3](work/CP3-shared-features.md), [S3](work/S3-proposal-challenge.md) |
| X54 | Decided | Join acceptance cells are drafts; joins are a coverage map (operations, scopes, seams, offers, statuses are machine-checked). Reviews found 58/100, 6/30, 8/44 and 13/40 sampled cells wrong after rewrites. Only VectorCraft (R8a) and DeckCraft (R9) passed, and MailCraft later (RA). Reviewers' corrected cells are applied. A host's gating tests are converted under review when its work package starts; focused review goes to FilmCraft first | review samples | [R6](work/R6-rewrite-review.md), [R7](work/R7-records-review.md), [R8a](work/R8a-review.md), [R8b](work/R8b-review.md), [R10](work/R10-calibration.md) |
| X55 | Decided | X9 holds for Mosaic (S4, second model). Q17P's source gaps are real: TextureCraft starts a fresh MaterialCraft export per linked request and loses output identity at the fill boundary. They close natively with a retained, bounded MaterialCraft worker, explicit typed port bindings and ID-based fill (estimated 540–870 changed lines, hypothesis). S4's Rust acceptance test decides at runtime (Q17) | source, 10 checks | [Q17P](work/Q17P-mosaic-paper.md), [G1](work/G1-authoring-ways.md), [S4](work/S4-x9-adjudication.md) |
| X57 | Decided (licence policy provisional) | No expiry (licence term, catalogue index, publisher key, platform signing certificate) disables an installed, approved package, changes its grant or makes its saved data unreadable. Licence expiry withdraws only named features. An out-of-date catalogue stops only refresh and catalogue installs. E2 tests the installed-data part (advance UTC, reopen offline, same decision, grant and slot bytes). Kit checks that the activation path has no catalogue or expiring trust dependency. Named-feature expiry is tested at E3 with an entitlement-reading guest only if the owner adopts O13. Licence policy itself is provisional under owner items O13 and O17. A free run continues across expiry; a dependent run's lease ends at the signed cutoff (R11, PR11). The clean kit at 7c9c70be34e1 already confines index expiry to `ext-core/src/index.rs:123` | source; public case in the failure check | [permissions](../permissions.md#licence-files), [roadmap E2](../roadmap.md), needs/checks/ecosystem-failures.md |
| X58 | Decided | Editable graph assets are tested at the MaterialCraft `material.node@1` gate (L1), not in EffectCraft's first kit, which has no saved editable graph (C4, second model). The test: save, reopen and rewire one graph asset. Nuke gizmos are 1,373 of 2,604 deduplicated listings; functional graphs are 73 of 100 in the graph-rich Designer sample; Photoshop's sampled catalogue is mostly recorded actions. The stored form stays with Q17 and S4 (X55) | public counts | [G2](work/G2-authoring-evidence.md), [C4](work/C4-graph-asset-cost.md) |
| X60 | Decided | Local withdrawal: a host-owned "Block this build" by digest survives remove and reinstall. It is checked at bind, admission, cache fill and sink handoff (E2). Now carried by the Blocked state (permissions.md §10) | source | [N3](work/N3-needs-integration.md) |
| X61 | Decided | Every host decoder of package or plugin bytes (fonts, presets, images, model packs) is classified and tested against engine §3.4. `SafeRust`: no unsafe in the decoder or its non-stdlib dependencies; strict manifest and preset JSON may use a reviewed, pinned pure-Rust closure whose internal unsafe sits behind safe slice APIs. Or `Confined`: Wasm under the existing runtime. Anything else is withheld (Kit, E1). R11 found the literal rule excluded the kit's own serde_json parsing; PR11 agreed and wrote the narrower rule. Measured: a 4K PNG decodes in Wasm at 1.39–2.14× native with identical pixels (M2) | source, measured | [N3](work/N3-needs-integration.md), [M2](work/M2-runtime.md), [R11](work/R11-decision-audit.md), [PR11](work/PR11-pair.md) |
| X62 | Decided | AniCraft adds host-owned `rig.bake`, `rig.restore` and `rig.capture-drawing` at L2 as single-host `app.anicraft` operations a plugin command may call (S6), not a new SDK kind. A plugin cannot read the evaluated rig. Evidence: two tools by two authors plus one stated workflow (S6). Sample every frame on one pinned revision, then write all keys in one publication | public, source | [AP7](work/AP7-design-anim/summary.md), [S6](work/S6-x62-check.md) |
| X63 | Decided | A converted gating row states two or more `case: input => output` clauses with distinct inputs and outputs and a `null:` outcome. `xtask joins` enforces the structure on rows whose status ends in `+converted`; reviewers still judge meaning | measured (validator tests) | [PX63](work/PX63-varied-inputs.md) |
| X64 | Decided | X64 keeps transport control host-owned: a guest never starts, stops or moves the project transport, including during recording. At a marker crossing, a guest transport request must leave the playhead and recording unchanged (three later host-owned routes). The native per-block recording flag exists. Recording-aware entries need read-only `missing:transport-recording@1` with permission `none`, for parity with that flag. Refuse their admission until the field and event are implemented | public, source | [AP13](work/AP13-reaper/summary.md), [PX64](work/PX64-transport-pair.md) |
| X65 | Decided | Each converted gating row adds a `held:` case whose input is drawn after freeze (recorded seed, or chosen by the reviewer), because a plugin keyed by the known inputs passes any fixed list. F4 and F5 also need a cold attempt receipt bound to placement, tick and parameters. The validator (`xtask joins`) checks the `held:` clause structure. The execution proof must establish when the input was drawn and which attempt used it | two blind reviews | [RB1](work/RB1-p04-review.md), [RB2](work/RB2-p04-review.md) |
| X66 | Decided | A converted pixel row carries a held whole-plane comparison against a cited reference model, over seeded plates whose constraints are meant to force every discriminator. Its receipts bind byte-exact SHA-256 hashes that the verifier recomputes. Held strengths are drawn on a 0.001 grid at least 0.002 from any multiple of 0.005, so rounding to 0.01 or 0.005 fails. Kernel plates put an impulse on each of the four borders. For each current row hash, cite a joint replay witness containing every fixed or drawn value and its order seed ([RV9](work/RV9-r3-check.md) found AE029's first count infeasible). CV22 provides round-14 fixtures and order seeds for both rows. Those witnesses establish paper feasibility for the named comparisons, and both round-14 rows were rejected. The report states its oracle, draw and receipts inline, because the manifest hash binds only the row ([RB12](work/RB12-p07-review.md)). Applied to FilmCraft PR071 (F2–F5 under FC-R1) and EffectCraft AE029 (E4, E6–E8 under EC-R1). Receipts prove custody only for planes the kit labels itself | ten reviews for PR071, six for AE029 (RB9, RB10, RV7, RV8 found the rounding, border and post-rewrite writer gaps) | [P04 report](work/P04-filmcraft-gates/report.md), [P06 report](work/P06-effectcraft-gates/report.md), [gates/](gates/) |
| X67 | Proposed | A caching row ends its held run with a seeded edit walk on each sink, with 18 amendments. On trial since round 14 of PR071 and AE029. Full rule: [X67 below](#x67--seeded-edit-walk) | CV2, CV4 found three omissions in three rounds; CV5 and CV6 found blind draws and unwalked inputs; CV8 partial invalidation; RB15 Undo-restored revisions; CV10 one-direction steps and never-issued triggers | [CV4](work/CV4-gates-confirm.md), [ledger](LEDGER.md) |
| X68 | Proposed | Build the gate runner rather than adding more row text. Full rule: [X68 below](#x68--build-the-runner) | MX2's in-sample paper scoring; see below | [MX1](work/MX1-finding-classes.md), [MX2](work/MX2-mx1-challenge.md) |
| X69 | Proposed | Runner-owned mediation of the actual operand through its consumer, with destination custody (RN2r). Full rule: [X69 below](#x69--runner-observables) | Of 27 RN1 claims, 11 hold on paper as written; no live passes | [RN2](work/RN2-runner-contract.md), [RN1r](work/RN1r-review.md), [RN1](work/RN1-runner-observables.md), [RN2r](work/RN2r-review.md) |
| X70 | Proposed | Close each fault axis by enumeration or declare it uncredited, instead of adding witnesses one review at a time. Full rule: [X70 below](#x70--close-each-fault-axis) | X70r's classification of 27 distinct findings; probe of twelve binary16 plates | [X70r](work/X70r-convergence.md), [CV23](work/CV23-gates-confirm.md), [CV20](work/CV20-gates-confirm.md)–[CV22](work/CV22-gates-confirm.md), [MX3](work/MX3-x67-checklist.md), [RB74](work/RB74-tc-review.md); trials PX15 (rejected by CV24, CV25) and PX16 (PR071 accepted, AE029 rejected by CV26, CV27) |
| X71 | Decided (adopted with changes, 20:40 UTC, ffac4fd) | History operations and interacting axes become X70 axes: issue every applicable one-command history operation and cover every pair of enumerated axes, or declare the gap uncredited. Full rule: [X71 below](#x71--history-operations-and-interacting-axes) | CV25 (Redo never issued), RB83, RB87 (an enumerated colour and strength never combined); X71r checked seven pinned history surfaces | [X71r](work/X71r-review.md), [CV25](work/CV25-gates-confirm.md), [LEDGER](LEDGER.md#outstanding-objections) |
| D1 | Proposed | Proposed first kit: one API 4 kit with qualified profiles; `raster.effect`, `asset.preset`, pure `text.checker` first; full replacement gates unchanged. Keep D179's package-wide registry check for the first release | stub, 20 tests; S2 found one staging defect | [D1](work/D1-core.md), [S2](work/S2-core-challenge.md) |
| Q16 | Specified, not built | Q16 specifies bounded, versioned opaque bytes in the native slot and a persistent placement ID. Package 10 must implement the craft-libs carrier (codec and checks in craft-libs). Preserve must prove those bytes and IDs survive edit, save, reopen and recovery with the entry absent | measured probe | [Q1A](work/Q1A-preservation.md) |

## Gate-runner rules

X67 to X70 are proposed, not decided. X71 was adopted at 20:40 UTC and applies to rounds dispatched from 20:30
UTC. Each rule tries to stop the review rounds from finding new faults one sentence at a time. Until a mechanism
runs, rows keep inline obligations and two reviews.

### X67 · seeded edit walk

**Summary.** Proposed. A converted row whose host caches or reuses results ends its held run with a seeded edit
walk. On each sink independently, after a primed and receipted warm hit, the walk applies one edit at a time. It
covers every input class in the row's closed list of cached inputs, in a seeded random order, and each edit is
kept. The row states that list. Inputs outside it are held at stated values and are uncredited. After every step
the whole output is compared with the reference for the current inputs. Every walk edit is valid and in range, so
a refusal or a missing output fails the step. Every reuse binds the SHA-256 of the full current input bytes, which
the verifier recomputes. On trial since round 14 of PR071 and AE029. The [MX3 checklist](work/MX3-x67-checklist.md)
and the ledger row restate it.

**Reason.** CV2 and CV4 each found a cache that omitted one input, and no enumerated edit exercised that input.
The omissions were mask opacity, the upstream plane, the mask edge, and a reduced copy of the input. Enumerating
omissions one review at a time does not converge.

**Amendments.**

- After CV5 and CV6:
  1. A draw is admitted only if every reachable one-edit transition changes the independent reference by more than
     twice the tolerance; otherwise it is redrawn.
  2. Before each sink, the pre-walk inputs are restored. Receipts name their sink, and no other sink's hit counts.
  3. The row states a closed list of cached input classes, which the walk covers. Every other input is held at a
     stated value and is uncredited for cache coverage.
  4. The held draw is replayed from the runner's recorded values (every drawn value and input hash), not from a
     seed alone. The report's witness lists every drawn value (RB18, RB20).
- After CV8 and RB15:
  5. A geometric edit is admitted only if every band it crosses changes the reference. For example, an isolated
     3 px edge step must change each crossed column.
  6. The first delivery after each restore is compared.
  7. After the last step, Undo once, then apply a different value of that class, because a revision counter
     restored by Undo can collide.
  8. The runner executes eight independently admitted draws, and all must pass. Each fault's detection depends on
     which states the walk can reach. RB52 gave four wrong implementations that pass all eight admitted draws,
     including a missed Undo restore for a class with two values. Give a two-valued class its own native Undo
     witness when it cannot enter the final Undo fork.
- After CV10:
  9. Draws cannot catch a fault whose trigger is never issued, so the walk also carries fixed witnesses. These are
     a dense lit row that every geometric edit crosses, isolated geometric steps of each small size in both
     directions, continuous levels not exact in reduced precision, and a reverse-order return pass.
- After CV9, CV11 and MX2:
  10. Small steps also run from five covering-array states, so every pair of other classes takes all four value
      pairs. Faults that depend on three or more classes, or on edit adjacency, are uncredited.
  11. Plates present out-of-range input, and the row states its credited range.
  12. The order is redrawn until its last class has a third value, and the return pass skips classes already at
      baseline.
- After CV12 and CV13:
  13. Out-of-range witnesses are admitted by their effect after storage, and range endpoints are fixed samples. A
      sink whose writer floors or clamps compares against the reference transformed the same way.
- After CV14 and CV15:
  14. Every credited range endpoint is a fixed sample in each channel. Any output tolerance has one fixed witness
      whose correct output lands just inside the band a flush or rounding guest would alter. Errors that never
      exceed the tolerance are declared uncredited. The row names the compositor of every plane it compares.
- After CV16 and CV17:
  15. A draw is admitted only if each frame side's padding is distinguishable from edge repeat and from
      reflection. Every near-tolerance witness also runs across a tile boundary. The runner itself observes which
      compositor produced each compared plane and the stored format of the delivered frame. It binds both to the
      same sink, frame and attempt.
- After RN1:
  16. Every field of a written file that the app's own reader consumes on reimport is bound by a clause, checked by
      the runner on the closed file (`obs.file_fields`).
- After CV18 and CV19:
  17. Every delivered frame is compared at two named points, cache hits included and across reopen. A
      pre-conversion capture is compared against the reference. The delivered bytes are compared against that
      capture's pinned conversion (rounding mode stated). Tile witnesses sit one sample before an interior tile
      corner. Border checks also run on an input whose leading column is transparent.
- After CV20 and CV21:
  18. A byte comparison names the pinned conversion function and its settings, never "its conversion". Every
      one-sided witness (padding strip, tile seam) runs on both sides and at every width the credited range
      allows. Every rounding rule a row states has a fixed sample that forces its tie.

### X68 · build the runner

Proposed, amended after MX2. Build the gate runner rather than adding more row text.

- **Build now:** the admission check against the independent reference. Every reachable transition, plus every
  isolated, Undo and return step, must change the reference by more than 2ε, and every crossed band must change.
  Also build validator witness binding with exact replay, and typed comparators with decoded artifacts.
- **Build once app adapters run:** the per-sink and reversible-branch driver, and read capture with per-handoff
  substitution.
- The kit entry cache that binds request and return digests is an acceptance requirement of W8 package 31, not a
  runner step.
- Once a mechanism runs, rows may drop the clause it automates and cite a versioned rule. Until then they keep
  inline obligations and two reviews.
- Freeze the mechanism specs by hash and score later rejections blind before quoting a block rate.

**Evidence.** MX1 sorted 127 findings from 36 reports into 19 classes. MX2 expects these mechanisms to block 9 of
10 sampled rejections and cover 2 of 10 fully, in-sample and on paper. One later rejection, RB24, is also judged
blocked. Faults in host-owned caches still need adapter-named geometry, and only people can judge which result is
correct. Keep human review, inline clauses and versioned evidence until each mechanism passes its control and
rejects the historical fault. CV23 still requires stronger fixtures even if runner instrumentation exists.

### X69 · runner observables

Proposed after RN1, RN1r, RN2 and RN2r (both reviews: adopt with changes; supersedes the RN1 wording, see git
history before this commit).

- Require runner-owned mediation of the actual operand through its consumer.
- Freeze and verify recorder, call sites, read paths and tested build. Refuse recorder dependencies and unaudited
  unsafe changes in the candidate.
- Host labels are diagnostic.
- GPU claims require the runner's device and queue through completion and use.
- Reopen only the frozen artifact in an empty profile.
- Use the eight versioned predicates in RN2. Add `obs.guest_work@1` only for scoped Wasm work.
- Build order: admission, replay and typed files first (RIFF first). Then consumer custody with CPU/Wasm dispatch,
  native guards and publication. Then the AniCraft presentation barrier, then GPU binding.
- Keep inline obligations and two reviews until the actual mechanism passes the control and rejects the historical
  fault.
- RN2r (second model) adds destination custody. Bind each claimed sink to a runner-owned destination and
  observation interval; for a viewport that is the window, surface and acquired frame. Record every presentation in
  it. Refuse a second path to that destination even when the first path's record is correct.
- For `obs.guest_work@1`, declare the target and metering profile, disable copy-on-write initialisation,
  canonicalise NaNs and treat epoch cancellation as outside any exact-consumption comparison.

**Evidence.** Of 27 RN1 claims, 11 have a deciding operand as written, 2 need a new anchor and 14 need a missing
seam. RN2 counted 11/3/13; RN2r corrected it after checking 14 against pinned source (#1 holds, #6 is blocked). No
live passes. Fresh instances exclude private carry-over under isolation. Fuel alone proves neither private reuse nor
stopping at finding 129.

### X70 · close each fault axis

Proposed after CV23; amended after X70r (adopt with changes; supersedes the 19:49 wording, whose
catalogue-as-admission-filter rule is withdrawn because filtering biases the held draw). A converted row closes
each fault axis by enumeration or declares it uncredited; it does not add witnesses one review at a time.

1. **Geometry.** Every geometric witness runs under the frame's four symmetries (identity, x-flip, y-flip,
   half-turn) and an explicitly constructed transposed witness (a lit column beside the lit row). Cover every
   translation in the full credited set (PR071: all 288 nonzero (dx,dy) in [−8,8]²). Cover every credited tile grid
   (AE029: all 25 odd u,v in [23,31]) with both corner placements. Each witness is admitted on each input after
   crop and never pooled across plates.
2. **Values.** Monotone faults are closed by fixed endpoint witnesses. Interior faults are closed by a fixed δ-net:
   isolated impulses at pitch 3 spanning each credited channel range, one plate per legal strength. A fault
   confined to an input band narrower than the row's stated δ is uncredited.
3. **Conversions.** Every value conversion the comparison crosses gets bypassed plates. Per channel they hold every
   representable value in the credited range, with the value one f32 ulp below its upper tie, the tie and one ulp
   above (binary16: 143,198 samples, 12 plates; FilmCraft LUT: 4,095 boundaries, 1 plate). Add one plate of
   uniformly random f32 samples. Delivered bits are compared with the pinned conversion of the plate's input bits,
   never of the host's capture. Wherever the reference is exact the comparison is bit-exact.
4. **Cache tiers.** The row lists the tiers found in the pinned host source. Each is forced deterministically and
   confirmed by a runner observation outside the host. A tier not listed, or a host path conditioned on wall-clock
   time that the runner cannot force, is uncredited.
5. **Provenance.** Provenance clauses (compositor, capture, first delivery, handoff) stay uncredited or under two
   reviews until the X69 mechanism passes its control.
6. **Positive control.** The pinned host with the reference guest must pass the row (a paper model of each pinned
   conversion until the runner runs).
7. **Catalogue.** The cumulative catalogue is typed. Every plate mutant must be killed by the fixed witnesses alone,
   or be killed in eight unconditioned draws with probability at least 0.95. Host mutants become runner
   historical-fault controls. Admission never conditions the draw on the catalogue.

**Stop condition.** A confirmation review rejects only for a wrong implementation that escapes an enumerated
closure, or whose eight-draw pass probability under the unconditioned draw exceeds 0.05 outside the declared
residuals. Its other new mutants are added to the catalogue without a new round.

**Evidence.** X70r classified 31 findings (27 distinct) from CV12–CV23: spatial 9, value 7, a correct host failing
the row 5, conversion 3, cache tier 1, provenance 1, cache key 1. 12 of 27 are mirror or next-step images of earlier
fixes (4 of 5 in round 14). New kinds per round: 3, 3, 4, 2, 2, 1. Value range found nothing after round 10 once
endpoints were fixed and a residual declared. Probe: twelve binary16 plates (143,198 samples) kill all nine
structural packer mutants. CV22's host is caught at 10,112 of 20,224 ties only against the plate's input. Filtering
on four CV23 mutants needs about 1,470 draws per admitted draw. RB74 shows a forced tie is feasible only when the
conversion is pinned bit for bit.

### X71 · history operations and interacting axes

Adopted with changes at 20:40 UTC (commit ffac4fd) after [X71r](work/X71r-review.md) (second model, adopt with
changes; supersedes the lead's 20:30 wording). It applies to rounds dispatched from 20:30 UTC. The rule, verbatim
from the ledger:

> For each credited cached or history class, issue every applicable history operation the pinned host exposes as
> one command: single-step Undo, single-step Redo, and a multi-step Undo or Redo only where the host provides that
> operation in one command. Compare the first delivery after each command. Name unavailable operations uncredited
> and withdraw the closure claim for any affected class. For every pair of enumerated axes, either test the full
> product or a strength-2 covering array containing every level-pair, or give a row-specific, checkable invariant
> proving the pair factorises. Unproved pairs and faults requiring three or more axes are uncredited.

- **Pins with a one-command multi-step history:** EffectCraft (`edit.history` steps and redo,
  `edit.history.goto`) and GridCraft (`edit.undo` and `edit.redo` with steps). FilmCraft, MaterialCraft, AniCraft,
  PDFCraft and MailCraft expose single-step history only (X71r table).
- **Limit:** a strength-2 covering array never closes a three-axis fault (000, 011, 101, 110 miss 111).
- **Estimated cost:** PR071 +14 comparisons per sink walk per draw, and 0 for its class pairs, because its 448
  transitions already cover them. LC082 +204 comparisons per draw.
- **Evidence:** CV25 (Redo never issued), RB83 and RB87.
- **First trial:** pixel round 16. CV27 found PR071 closed under it; AE029 escaped through a same-class sibling
  that its goto commands can reach.

## Gates in order

From [roadmap.md](../roadmap.md) (the gate table) and [M1 §Sequence](work/M1-adoption.md#sequence-when-implementation-is-authorized).
None has passed.

| Stage | Gates | What each checks (short form) |
|---|---|---|
| Base | Base | Clean and archived references matched; every workspace, lock, feature, loader, writer and sink recorded; a native control saved |
| First controls | E0, D-read, R, A | E0: native save, close and reopen with a fresh result. D-read: readers and recovery traced. R: every FilmCraft stack consumer found. A: one private Rust operation through an EffectCraft layer, FilmCraft clip and adjustment |
| Shared | Kit, Preserve, Trust, Draft | Kit: the kit's own checks, including install-lands-Off (X46) and no expiring trust dependency (X57). Preserve: old saved data survives. Trust: consent and exclusive input. Draft: typed writers and history |
| EffectCraft | E1–E8 | E1 package, E2 off and code-free, E3 guarded, E4 compute, E5 placement, E6 stack and cache, E7 every claimed writer, E8 replay and freeze |
| FilmCraft | F0–F5 | F0 off install and separate grant, F1 save and history, F2 clocks, scale and order, F3 clip and adjustment, F4 every writer, F5 both hosts again on clean installed builds |
| Text, Suite | Text, then Suite | Text: WordCraft, then DesignCraft. Suite: each later host, one workflow at a time |

A host is ready for cutover only when its gates pass in the app, its converted rows pass `--gates` with two
accepting reviews (at least one for correctness), and BM1's verdicts hold: correct, then complete with an adapter of at most 2,500 lines, then
fast enough against its own native control. This sentence summarises roadmap.md and BM1; it adds no rule.

## Blocked capabilities

| Capability | Why | Owner |
|---|---|---|
| All implementation (W8 batch 1) | The owner has not approved ADR 0003, reconciled API 4 with goals steps 0–9, or granted push and CI scope ([Before batch 1](#before-batch-1-owner)) | Owner |
| EffectCraft AE029 gate row | No round has two accepting reviews; rounds 3 to 16 were rejected (CV2–CV27). Round 16, the second trial of proposed X70 and the first under X71, was rejected by CV26 (working-float admission infeasible) and CV27 (same-class sibling in history). PX17 writes round 17. FilmCraft PR071 round 16 passes the document check (CV26, CV27; see [Gate rows today](#gate-rows-today)) | Lead; gate runner proposed (X68) |
| Guest network, local services, devices | RULES and goals: plugins get no network. Existing EffectCraft and FigCraft systems already reach the network (X36), so removing them loses a capability | Owner decision |
| Hard real-time live audio | Guarded Wasm with epochs reached a 2.870 ms maximum against a 100 µs block limit on this desktop (X41) | Measure on a real-time host |
| 3D scene reads (camera, lights) | `scene@1` withheld (`sdk.md:421`); 12 EffectCraft rows ([F1](work/F1-acceptance.md), [RV2](work/RV2-app-plans.md)) and Element-class products need it (X39). EffectCraft also withholds `geometry@1`; fourteen rows need one of those two reads, including 12 that need camera or light (RV2) | SDK, author tooling and UI work (Package C) |
| EffectCraft capability backlog | F1 counts 74 missing operations in 50 of 100 rows: live camera or light (12), sampled masks and glyphs (11), bounded user programs (7), generated media as assets (3), larger output extent (3), click order (2), timed peers (2). [F1](work/F1-acceptance.md#recurring-missing-operations) | SDK, author tooling and UI work (Package C) |
| Hosts without a local checkout | LoopCraft has no checked-out source seam. Its join has 97 paper rows and 3 blocked rows (`xtask joins docs`) | Clone, then seams |
| Direct key, text and IME input in plugin panels (proposed); unregistered decoders | Rule K would withhold direct input only if the owner adopts it (question 5; current panel input stays until then). X61 (engine §3.4) already withholds unqualified decoders; a host Filter cannot express guest-computed search (S3). BM1 says a lost capability blocks retirement: count the affected rows in each host's join before its retirement, as for X36 | Owner (question 5) and each host package |
| Theme assets beyond seven hosts | `asset.theme` is scoped to the seven linked hosts. Trusted surfaces keep built-in themes, and no guest report is rendered as a decision (X50) | Each linked host |
| ArtCraft adapter | Deferred pending a live camera and keyed-frustum round trip (X51) | Before any ArtCraft adapter |
| Sample libraries, impulse responses, large packs | API 4 has no sample-library or impulse-response asset kind. Large packs need a later content-root contract (X52) | Later package |

Two technical objections stay open. **X24:** EffectCraft drops an enabled effect whose definition is missing and
returns the input on a failed slot (`pipeline.rs:906–916,725–732` at `c365cc90aa69`). At E6, with two enabled
placements, remove the first definition and let the second succeed. Require refusal, with failure recorded before
the fix and success after it ([N2](work/N2-writer-path.md)). **X41:** live audio needs a real-time host measurement.

## Objections carried into gates

These ledger objections are not open questions: each is carried as a test at a named gate. No gate has run.

- **First FilmCraft proof.** The L1 supported-device or explicit-refusal case (X6). F3 missing-definition refusal
  (X16). F4 caption order, missing-media refusal, whole-set publication and actual encoded specimen checks (X15,
  X17, X19 and X21). FilmCraft L2 also owes the locked-track and revoke cases for reviewed ripple (X20).
- **Cache and action authority.** X30 partitions caches by authority generation and rechecks it at fill and
  delivery. Test revoke after lookup at an unchanged revision. X32 binds each displayed action to its transaction
  base. It invalidates the single-use action independently when its view or selection becomes stale.
- **Kit compatibility.** X56 pins the API 4 span stride and permits append-only growth only on the open wire
  records at the stated byte boundary. At Kit freeze the reader, registry, offers and fixtures by digest. Refuse
  each unapproved lost entry, app, target or slot against that snapshot.
- **Broader EffectCraft qualification.** Run the singular-parent all-or-nothing check, key-ID survival, checked
  recovery and persistent placement identity checks (X25, X27–X29). Count stable plugin panel placement and
  missing-panel recovery as new adapter work (X34–X35).
- **Later hosts.** Craft Anything L2 must refuse to report Passed when the plugin check errors, is absent or used a
  stale input (X37). At LightCraft LC060 verify fresh placement IDs, kept blobs, visibly missing external links and
  an unchanged Library store after cross-catalogue copy (X59).

## Per-host changes, order and parallel work

- Per-host removal, data to keep, adapter size and first falsifiable test: [M1](work/M1-adoption.md). Sizes come
  from [joins/seams.tsv](joins/seams.tsv).
- **What each host retires** (M1 §What each host changes). EffectCraft, PhotoCraft, AniCraft and FigCraft drop
  their wasmi loaders. VectorCraft drops its wasmi and vectorcraft-js package loaders. SolidCraft and Craft Anything
  drop their Wasmtime WIT loaders. SoundCraft retires CLAP, VST3 and AUv2 scanning only after an approved
  replacement for live and offline work. LoopCraft's reported CLAP and VST3 loaders wait on source qualification.
  CADCraft replaces extension autoload, and arbitrary LISP execution stays a retirement blocker. StencilCraft
  removes a reachable embedded wasmi registry once its replacement is qualified. MaterialCraft replaces its
  unsupported Plugin Manager placeholder. PdfCraft keeps standards-format form evaluation under document trust. The
  other hosts have no guest loader and gain kit entries only. Native macros, CLI batches and command replay stay.
  Every host passes M1's preservation test before old code goes: open a saved fixture with the entry absent, edit,
  save, reopen, and show zero starts of retired code.
- **Order.** The EffectCraft → FilmCraft writer proof comes first. Start with native controls in both hosts.
  Replace EffectCraft's loader and Library under the retirement gates, preserving ordered placements and unknown
  data. Keep EffectCraft retirement blocked until an independently authorized pre-install preview proves fresh
  output from two exact digests with the same label, with no package installation or registration
  ([delivery review](../research/delivery-review.md#which-old-behavior-needs-a-new-test)). Until then, installed
  writer receipts qualify only the scope they exercise.
- **Freeze and pair.** Freeze one kit and guest at E8; FilmCraft binds that same guest independently to clips and
  adjustments. At F5 repeat E8 and F0–F4 on clean installed builds. Decode both the baked and live segments at two
  strengths. Reject bypass of either segment, stale output and a wrong plane, with cold dispatch and authorized warm
  replay. Successful F5 would qualify one video L1 slice; neither writer receipt exists yet.
- **Text pair.** Through F5 the checker gets typing tests only. Keep the official Text gate after F5. The text pair
  (WordCraft, then DesignCraft after local drafts and DesignCraft L1) follows on a writable WordCraft fork. Its
  converted rows (WC002, DC063) are paper drafts under review, not started work. Any earlier private X2 trial needs
  separate approval plus the writable WordCraft target, private drafts and DesignCraft L1. Use admitted paragraph
  slices for the pure checker and final writer output for PDF tag-tree cases.
- **Later hosts** go in four groups after the text pair (M1 §Sequence; lanes in
  [M1](work/M1-adoption.md#sequence-when-implementation-is-authorized)):
  - image and motion: PhotoCraft and AniCraft first, then LightCraft, VectorCraft and FigCraft;
  - surfaces and fabrication: MaterialCraft before TextureCraft, then CADCraft, SolidCraft and StencilCraft;
  - records, layout and workbench: GridCraft, DeckCraft, PdfCraft with DesignCraft, MailCraft, NoteCraft and
    Craft Anything;
  - audio: SoundCraft, then LoopCraft.
- **DeckCraft and PdfCraft** keep their checker subsets with the text pair but move later for full workflow
  delivery. At most 85 (possibly 82) of their 200 rows need local operations or output bindings the chapters lack
  (X53, [T3b](work/T3b-repair.md)). R9 found 6 of T3b's 91 covered by existing chapter operations, 3 more likely.
  Imposition is a PdfCraft writer binding owed ([R9](work/R9-light-review.md)).
- **Agents.** At most three agents per batch: two writers in separate worktrees and one independent reviewer.
- RV2 recount ([RV2](work/RV2-app-plans.md)): the first proof does not change, because the coverage glow is a
  `paper` join row in both hosts and the writer path uses rows that stay buildable. What it proves does.
  EffectCraft's 100-case claim fell from 89 attachable to 41 buildable with a null outcome, FilmCraft's from 85 to
  42 and AniCraft's from 90 to 35. Current paper totals per 100 are 41, 42 and 35; older attachment counts used
  different cases and criteria. Only the fixed-radius subsets of AE029 and PR071 are converted; neither host has
  passed a delivery gate. Cite join counts, not adapter levels, for coverage. These counts come from acceptance
  cells X54 calls drafts, so they are upper bounds until each host's tests are converted under review. EffectCraft
  no longer offers `scene@1` or `geometry@1` (X39). FilmCraft's adapter estimate is about 2,515 lines, 15 over the
  cap (X7).
- Decision record for the owner to approve before batch 1: [ADR 0003](../../decisions/0003-api4-first-kit.md)
  (where, what, order, invariants, exclusions, owner gates).
- Implementation order, 45 packages with writer, reviewer, files and exit test, critical path 30, parallel pairs:
  [W8](work/W8-implementation-order.md). [RW8](work/RW8-review.md) reviewed it: no cycle, no shared kit manifest in
  any batch; amended for six findings. Before batch 1 the owner grants standing push authorization for the project
  forks and a targeted CI gate; before batch 5, names the writable craft-libs fork.
- **Parallel pairs** (W8 §Critical path and batches): 01+02, 03+04, 05+06, 07+08, 09+10, 11+12, 13+14, 15+16,
  17+18, 19+20, 21+22, 25+26, 31+32, 34+35 (34 moved after 33 by RW8) and 43+44. Every other package runs alone,
  so 45 packages take 30 batches.
- First proof fixture and the first failing command proposed for each gate E0–F5: [N2](work/N2-writer-path.md).
  Treat N2's `$DRIVER` commands as specifications for packages 01 and 03; no proof driver exists yet. Dependency
  half of Base resolved: [LEAD-base-resolution](work/LEAD-base-resolution.md). Locked metadata resolved 1,398
  EffectCraft and 1,502 FilmCraft packages on Linux x86-64. Base still needs the canonical kit consumer check,
  native controls and the proof driver. The clean kit pin contains only ext-core and ext-store; the `craft-ext` CLI
  is only in the read-only archive.
- Reuse beyond parity and the three host capabilities that unlock it: [O1](work/O1-originals.md). Reuse exact writer
  bindings first, then scoped native edits, then typed handoffs with independent destination approval.
- Work split: start from the clean kit `7c9c70be34e1`, EffectCraft `c365cc90aa69` and FilmCraft `05825bc05f5a` at
  reviewed full revisions, and follow W8's 30 batches. Writer A owns kit manifests and locks, generated files, the
  EffectCraft pin and integration. Writer B takes disjoint work including craft-libs. Resolve file paths for
  packages 15+16 and 43+44 before they overlap ([RW8](work/RW8-review.md)). Review independently and rerun both
  checks on the merged tree. M1's per-host sizes mix canonical, worker and nine provisional estimates.

## Before batch 1 (owner)

ADR 0003 and W8 make these preconditions; none is granted here ([RW1](work/RW1-readme-review.md) finding 1).

1. Approve ADR 0003: exact interfaces, file owners, tests, worktrees and destinations, format breaks, the File cap in
   bytes, consent wording and exceptions.
2. Reconcile API 4 with [goals](../../goals.md) steps 0–9, which bar new capability before 13 in-app proofs and a
   second adapter before step 5. Keep three consecutive green Tier 2 runs at exact revisions unless expressly
   changed. The [3 December 2026 owner decision](../../../STATUS.md) holds catalogue re-signing and publication
   (goals steps 0 and 6). Record separately if the owner reopens either step or changes its date. Authorize changes
   to steps 2–5, early capability work and a second adapter, or wait.
3. Decide questions 2, 5 and 10 below now; record X42 at interface review. The
   [index](#when-each-question-is-needed) gives the timing of every question.
4. Question 9: scoped push authority for the kit and both app forks and a named targeted CI gate. Ask separately
   about craft-libs push scope: package 10 already writes craft-libs. Confirm its writable fork and base before
   batch 5, and land it before packages 13 and 14 pin the same revision.
5. UI runs and publication need separate permission. Settle contract changes before freeze.

No date binds this plan while the 3 December decision holds. If the catalogue index expires on 2026-12-28,
catalogue browse and install fail in every app, and installed plugins keep running (STATUS.md, 3 December entry).

## Benchmarks and rejection criteria

[BM1](work/BM1-benchmarks.md) is the benchmark and rejection set. Order of verdicts:

1. Correct and installed first: every positive must fail on a no-op (K1's 22 permission tests).
2. Then complete and simple: no lost capability, no surviving old dispatch, adapter ≤ 2,500 lines.
3. Then fast enough against the same host's native control.

No host qualifies for cutover today. Measurements: [W09](work/W09-runtime.md), [B2](work/B2-runtime.md). Three
older thresholds in `research/engine-perf.md` are contradicted by the chapters
([BM1](work/BM1-benchmarks.md#which-written-claims-break)). Trial the per-case native ceiling in question 4. The
owner still needs to set the E8 cold-start bound. Keep the separate previous-release noise check and the required
improvement over the retired path before cutover.

## Open questions for the owner

Each question carries the lead's recommendation and the evidence it rests on. Recommendations marked "amended by
FR1" were amended at 15:12 UTC by the handover review [FR1](work/FR1-handover-review.md) (Astra High), where it
found the evidence or reasoning short. None is decided here.

### When each question is needed

The timing below is the lead's proposal for the owner to confirm.

| When | Questions |
|---|---|
| Now, before batch 1 | Before-batch-1 items 1 and 2; questions 2, 5, 9 and 10 |
| At interface review | Question 8; record X42 |
| Before any affected retirement | Question 1 |
| Before cutover | Question 4 |
| Before release | Questions 6 and 7 |
| After F5 | Question 3 (D48 holds through F5) |
| Before the gate credit that depends on them | Questions 12 (VC010), 13 (FG062) and 14 (AC116) |
| Before EffectCraft Jobs are built | Question 11 (the current rule stands until then) |

### Questions

1. X36: keep the no-network rule and accept losing the network-enabled behaviour of existing EffectCraft scripts
   and FigCraft plugins, or define a brokered exception?
   **Recommend (amended by FR1):** keep guest networking closed and preserve ordinary automation. Block affected
   retirements until equivalent workflows pass, or until the owner explicitly changes the parity rule and goals for
   named losses. A broker could preserve gated TCP and HTTP (EffectCraft `crates/script/src/socket.rs`, FigCraft
   `crates/plugin/src/sandbox.rs`); decide any broker separately under O12.
2. X1 with D1: ship a narrow first SDK while keeping every replacement gate, or hold the SDK until full capability?
   **Recommend (amended by FR1):** approve the three profiles as a private proof candidate, subject to the milestone
   decision. Keep every replacement gate. Successful F5 would qualify the video pair; the checker is qualified at
   Text afterwards.
3. X22: browser listings show JSPI in all three engines; reopen web session entries (D48)?
   **Recommend:** keep D48 through F5. Reconsider only after deployed Chromium, Firefox and WebKit pass session wait
   and suspension tests; listed support is not a deployed session test (H1). No milestone step before 8 needs the
   web.
4. BM1: trial ≤1.10× of matched native time per case as the cutover ceiling, while keeping separate startup,
   regression and retirement gates (N3)?
   **Recommend (amended by FR1):** trial ≤1.10× matched native elapsed time per cold, warm-miss, hit and edit case,
   including interactive p95. Keep separate previous-build noise checks, startup budgets and the required win over
   the retired path. The owner still needs to set the E8 cold-start bound (N3). Measure both qualified decoder
   classes (`SafeRust`, `Confined`) end to end. M2's 1.39–2.14× includes copies outside the apps and keeps Wasm
   eligible. Withhold unqualified readers.
5. X43, before the first kit: adopt Rule K as narrowed by S3 (no direct key, text or IME input for plugin panels;
   typed text only through bound property rows, command text questions and a host Filter)? This also decides the
   first-view input policy.
   **Recommend (amended by FR1):** adopt Rule K for panels: no direct key, text or IME events or shortcuts; bound
   rows, one-shot command questions and host Filters, with filter queries kept local. The history-clearing
   behaviour is in craft-libs `823197fcff9e` `crates/ui-contract/src/contract/text.rs:212–225,1077–1082`; the plugin
   undo trace is a hypothesis (S3). Gate direct input on each host's undo test, decide canvas and tool scope
   explicitly, and count lost search workflows before retirement.
6. X60 and N3: the chapters give this rollout no unblock. May a later release add one (the entry returns to Off and
   needs fresh consent; a reinstall of a blocked digest stays Blocked), and may an app build ship a deny list of
   digests?
   **Recommend (amended by FR1):** keep local "Block this build" now and leave shipped deny lists out of F5. A warned
   user selects the exact digest in Versions. After durable closure, new work and warm delivery are rejected across
   this OS user's shared store, even after offline restart and reinstall, with prior receipts and other digests
   preserved. There is no automatic fleet protection; decide app and catalogue distribution of withdrawals
   separately. A later durable unblock returns only to Off, with data intact, old authority invalidated and fresh
   Enable and consent where required.
7. N3: what support clock do plugins get (the 24-month window for old plugins is backed by public cases; the SDK
   window of two minor versions and 12 months rests only on O2), and does a platform's end date shorten it?
   **Recommend (amended by FR1):** propose 24 months per kind major and target, counted from a working successor.
   Show any earlier unavoidable platform cutoff for an affected route, Wasm included (a lost browser worker can
   remove the only qualified route). Preserve saved placements. Keep two SDK minors and 12 months, with removal only
   in a major, provisional under O2.
8. Q16 and RULES 3: generic opaque frames and ownership checks stay in craft-libs with no kit dependency, typed
   payloads stay in the kit, and the native key and namespace are supplied at the format boundary. If craft-libs must
   own shared plugin grammar, approve that exact exception to RULES 3, or put the grammar in the kit (R11, PR11).
   **Recommend:** the split as written, which needs no exception: craft-libs carries opaque bytes, the kit owns
   plugin grammar.
9. W8 owner gates before implementation. ADR 0003 names only the three forks; package 10 writes craft-libs. None of
   the three clean pins has `run-gate.yml` (RW8). Three grants are needed:
   - a standing authorization to push this unit's project branches of the kit, EffectCraft and FilmCraft forks;
   - separately, push scope for the craft-libs fork, and which writable fork and base revision packages 10 and 13
     use;
   - a targeted CI gate on the forks.

   **Recommend (amended by FR1, RW1):** approve scoped pushes for the three forks and name the targeted CI before
   batch 1. Grant craft-libs scope explicitly. Confirm its writable fork and base before batch 5 (package 10), and
   pin both consumers to the same landed revision in packages 13 and 14.
10. O13 (provisional): adopt offline licence files now, or leave licensing out of the first kit?
    **Recommend (amended by FR1):** ask the owner to defer O13 for F5. Keep X57 at Kit and E2, and digest blocking
    unconditional. Condition every licensed fixture, including block versus expiry in both orders, on adoption. If
    adopted, test named features, free runs and dependent handoff at E3. Revisit O13 independently of store
    publication.
11. X26: when a user edits during an EffectCraft Job, the run stops and its folded units stay one undo step. Should a
    stopped Job instead continue in a new undo group?
    **Recommend:** stop, as decided. Continuing adds a second group per interruption and a resume rule. Revisit only
    if a tracking workflow shows that stopping loses work the user expects to keep.
12. VC010: VectorCraft's Scale Strokes & Effects scales native Offset Path, but today it skips plug-in effects
    (plugins-vectorcraft 98524ed58d7e, params.rs:344-347). Should a plug-in's offset scale with it?
    **Recommend:** yes, scale it the same way as native Offset Path when Scale Strokes & Effects is on, so a plug-in
    effect behaves like the built-in one. The on case remains uncredited pending this decision
    ([P10 report](work/P10-vectorcraft-gates/report.md)). VC010 round 4 drew one accept (RB57) and one reject
    (RB56). Round 5 (`acba408cb638692a`) split the same way: RB78 accepted and RB77 rejected it. RB99 and RB100
    rejected round 6 (`9ccf3f3ff1240cc2`). Round 7 is being written by P10h, relaunched after P10g stopped on a
    provider content flag (ledger, 20:58 UTC).
13. FG062: may a FigCraft instance override a plugin placement's parameters, as it can override native properties?
    FigCraft rebuilds instances from the main and re-applies overrides (plugins-figcraft 3edf3755897f,
    components.rs:1–34), but plugin parameters have no override group today. FG062 assumes yes.
    **Recommend:** yes, with the override stored in the instance's override set, so a main-component edit still
    reaches every parameter the instance did not override. Treat the FG062 override-dependent cases as provisional
    until this question is decided. No live collaboration or app ran. FG062 round 2 split: RB69 accepted and RB68
    rejected it. RB93 and RB94 rejected round 3; RB94 found no fault, because its brief lacked the recomputation
    verdict rule. Round 4 (`4bd2d49b244b4af9`) split again: RB111 rejected it and RB112 accepted it. Round 5 (P16e) is queued
    (ledger, 21:12 UTC).
14. AC116: how is a placement's random seed derived when the user does not set one? compute.md bans wall-clock seeds
    but gives no formula, and a relation test cannot reject a coarse clock (two runs in the same second agree).
    AC116 round 3 pins the low u64 of SHA-256 over `anicraft.placement.v1`, the element ID and the placement
    ordinal.
    **Recommend:** adopt that formula as a kit rule for every host, with the host's own namespace and stable
    placement ID in place of the ordinal, so seeds repeat across processes and survive reorder. AC116's
    ordinary-placement case earns no gate credit until you decide ([P13 report](work/P13-anicraft-gates/report.md)).
    If approved, create two ordinary placements with distinct saved seeds, reorder them, save and reopen in a fresh
    process. Compare each stable placement ID and its exact seed before reorder and after reopen. A host that hashes
    the current stack index must fail. RB64 rejected round 3 on that swap and RB65 accepted it. Rounds 4 and 5
    split too: RB81 rejected and RB82 accepted round 4; RB109 rejected round 5 (a variation clamp at 999 and an
    index-derived restoration seed) and RB110 accepted it. Round 6 (`35da3956aac887f6`) is under review by RB127
    and RB128 (ledger, 21:12 UTC).

## Code, chains and graphs (P4)

No shared author IR: each way keeps its host's stored form and only the requested evaluation is lowered to `Plan`
(X9, held by S4). Rust code and value recipes go in the first kit; native graph assets at the MaterialCraft gate;
macros before the PhotoCraft and GridCraft cutovers. Prove the edit, reload and rerun author loop in the Kit using
an admitted first-kit profile. Qualify source scripts and expressions later, with their saved targets and refusals.
Table, change conditions and rejection criteria: [LEAD-p4-authoring](work/LEAD-p4-authoring.md).

## Second track: authoring ways, more apps, more things

Added by owner steering at 13:52 UTC. Each package traces source evidence to workflow, SDK operation, app seam,
permission and a test with a null outcome.

| Area | Package | Output |
|---|---|---|
| How people make plugins | G1 shared representation across six authoring ways; G2 public evidence of methods; G3 author loop | `work/G1-*`, `work/G2-*`, `work/G3-*` |
| More apps | See the list below | `work/AP1-artcraft/`, `work/AP2-*`, `work/AP3-notes-files/` … `work/AP13-reaper/` |
| More things | CP1 UI and app features; CP3 plugin services, hand-offs, importers, collaboration, diagnostics; CP2 content packs; N3 failure and API-evolution lessons | `work/CP1-*`, `work/CP2-*`, `work/CP3-*` |
| Hand-over | Revision 2 alignment (RV1) and app plans (RV2); recounts of self-graded results (H4, Q21–Q23); decision register carry-overs below | [LEDGER](LEDGER.md#priority-queue-lead-backlog) |

More apps. Secondary-source coverage now reaches all 22 hosts. Most samples are purposive; AP11 is seeded.

- AP1: ArtCraft study (research and seams, adapter deferred).
- AP2: host verdicts and second sources.
- AP3: NoteCraft, 40 cases across Obsidian and Logseq.
- AP4: EffectCraft (node compositor) and FilmCraft (OpenFX).
- W4: SoundCraft (Pro Tools). SoundCraft keeps the two existing 100-case Logic and Pro Tools studies.
- AP5: PhotoCraft (GIMP) and VectorCraft (Inkscape).
- AP6: LoopCraft (Ableton) and LightCraft (Capture One).
- AP7: FigCraft (Penpot) and AniCraft (Moho: reopened for rig baking, X62).
- AP8: MaterialCraft and TextureCraft (Blender).
- AP9: MailCraft, GridCraft, WordCraft (Thunderbird, LibreOffice).
- AP10: CADCraft (FreeCAD) and SolidCraft (Onshape).
- AP11: DesignCraft (Scribus), DeckCraft (Slides add-ons), PdfCraft (PDF-XChange).
- AP12: Craft Anything and StencilCraft.
- AP13: SoundCraft third source, 20 REAPER cases (X64, paired by PX64: transport stays guest-refused; recording
  state is needed for parity and is missing today).
- The rest of the AP follow-up studies add 20 cases per host.

Two app plans changed. AniCraft adds host rig operations at L2 (X62). SoundCraft refuses guest transport control and
needs read-only `missing:transport-recording@1` for parity, refusing entries that require it until implemented
(X64).

Decision register carry-overs: see Q21–Q23 for revision 2 and the recounts. In the decision register, D123 refines
inference (D114), D124 applies vector expansion (D111), D125 applies CAD and manufacture (D113), and D134 refines
shared widget records (D112).

## Evidence quality

Tags: `paper`, `source`, `probe-old`, `measured`, `public`, `excerpt`, `hypothesis` ([LEDGER](LEDGER.md#evidence-tags)).

**Joins.** Independent meaning reviews of the joins found 20–37% of sampled rows wrong before rewrites. R5 found
62.5–70% of sampled text rows still wrong after the first rewrite (X45). The validator now reports
`distinct_shapes` and `repeated_nulls`: a study filled from a template scores few shapes and many repeated null
outcomes. All 24 installed joins carry a null outcome on every unblocked row and have zero exactly repeated null
texts. `xtask joins` rejects a missing null or more than 10 repeated nulls (c93d956). It checks presence and exact
repeats only, so semantics still require review. Treat a join that passes the validator as well-formed, not true.

After the second rewrites, reviews still found 58 of 100 (R6), 6 of 30 (R7), 8 of 44 (R8a), 13 of 40 (R8b) and 6
of 30 (R9) sampled cells wrong. Only VectorCraft and DeckCraft passed, and MailCraft after its rewrite (RA). So
acceptance cells are drafts (X54). Reviewers' corrected cells are applied (K2), and FilmCraft gets a full
row-by-row pass (W6). On the same 20 rows, R10 found 7 wrong and R6 found 13, with 14 agreements and kappa 0.45.
Each rate is one reviewer's judgment of its own sample. Both marked the same five class-b rows (a passing check
that relies on a missing feature). Reviews now name the cheapest wrong plugin and use two blind reviewers on 10 rows
([joins/README.md](joins/README.md)). Product name, kind and source fixes are applied through the checked
[corrections overlay](../products/corrections.tsv).

**Converted rows.** Converted gating rows (X66–X69) are a second, stricter evidence tier. At commit 2d5ac0d
(13 December, committed 19:30 UTC) the 18 pixel confirmation files (`CV*-gates-confirm.md`) and 53 row review files
(`RB*-review.md`) in [work/](work/) held 87 verdict lines in 59 files: 13 accept and 74 reject. Reviews still
running will add more. Later, at 20:12 UTC, [CT1](work/CT1-convergence-tracker.md) counted 120 verdict lines in
86 files, with 19 accepts and a single matching accepting pair (SC038) at its snapshot. CT1 numbers the pixel
rounds by distinct hash, so its round 12 is this page's round 14.

At P5 four rows pass the document validator: SC038, MN112, TG174 and PR071 ([Gate rows today](#gate-rows-today)).
EffectCraft AE029 round 16 was rejected by CV26 and CV27. No host delivery gate has passed. The split decisions show why a correctness review is required alongside
recomputation.

**Replay.** Evidence tied to a scratch probe is local. A source digest identifies a probe if its bytes are still
available; it cannot reconstruct them. Give quantitative credit only to checks replayable from the repository, with
the generator, ordered admission rules, all admitted values and the exact probe or an executable equivalent. Bind
the replay artifact's digest to the reviewed row. Keep the other figures provisional (AR2). RB96 shows the failure:
PDFCraft PD034 round 1's two checked seeds reproduced with the scratch generator, but the report gave only the
seeds and one example ([RB96](work/RB96-pd-review.md)). TG174 round 4 keeps its generator and all eight admitted
records in the repository, while its executable model and control logs live in scratch.

Every pixel review pair from round 9 to round 15 found one to five new one-sentence faults, so row prose was not
converging. Round 16 is the first in which both confirmations accepted one row (PR071); they still rejected AE029.
X68 therefore proposes moving the remaining checks to a gate runner, and X69 names its observables. RN1r then found
that 7 of those 8 observables rest on in-host hooks that do not exist at any pin. The RN2 recheck, corrected by
RN2r, found only 11 of the 27 runner closures hold even on paper (2 need new anchors, 14 are blocked). So the
runner is a design, not evidence.

Five rows are installed as converted rows: SC038, MN112, TG174, AE029 and PR071. The separate paper drafts cover
WC002 and DC063 (the text pair), VC010, PC035, AC116, LC082 and FG062, and the first rows of four more apps:
PDFCraft PD034, MailCraft MA119, GridCraft GC102 and SolidCraft SO121. Four proposals drew split verdicts in the
2d5ac0d snapshot (AC116 and PC035 round 2, MN112 round 2, the text pair round 6): the recomputation review
accepted and the correctness review rejected. That is why a gate needs a correctness review. Later splits include
FigCraft FG062, VectorCraft VC010, LightCraft LC082, AniCraft AC116, PhotoCraft PC035, TextureCraft TG174 round 3
and PDFCraft PD034 round 2; check the ledger for the current pair and hash. Every converted row is paper backed by dependency-free
probes; no app, guest, codec or runner ran.

## Add another host or another 100 products

This adds a planning study: a 100-row join of the app's products to SDK operations, its seams and its gating rows.
It does not adopt the app. Adoption adds an M1 row (retire, keep, first test), picks an adapter level (L0–L3,
[adapter §8](../adapter.md#8-levels-l0-to-l3)) and passes the [gates](#gates-in-order).

The steps are in [M1 §Repeat](work/M1-adoption.md#repeat-for-another-host-or-another-100-products) and
[joins/README.md](joins/README.md). A dry run on ArtCraft ([RC1](work/RC1-recipe-dryrun/report.md)) showed what they
leave out:

1. Register the study once: add `("<study>", "<CODE>")` to `STUDIES` in `tools/xtask/src/lib.rs` (the joins
   validator now derives host codes from it). Add the host's code to every row of the kinds.md §3.2 extension
   table that the host offers. Until then the validator reports `unknown study`, and every extension is unoffered.
2. Supply a nonempty report and 100 sequential workflow IDs in `docs/redesign/apps/<study>.{md,tsv}`.
   - Cover each ID once in the matching `docs/redesign/pair/{studio,documents}.md` plan table. A second study of an
     existing host maps to it in `joins.rs::host`. Rebuild, then `xtask plan docs/redesign` must pass.
   - Use `docs/system/products/additions.tsv` and `reserves.tsv` to reach 100 selected products with zero
     shortfall (`xtask products docs`). The join must then cover exactly the 100 IDs that `products docs --sample`
     selects (joins/README.md).
   - Registration alone fails. RW1 measured `products` exit 1 without the inventory files, `plan` exit 1 without a
     plan group, and a 50-row shortfall when only half the fixtures had eligible kinds.
   - The join must match the exact exported sample even on a scratch copy.
3. Run `xtask seams` with a root that holds checkouts under the exact repo names in `seams.tsv` (ArtCraft's live in
   `~/Projects/artCraft/work/main`).
4. The native control goes in the join's `comparison` column.
5. A withheld or unoffered extension is written `missing:`; a native product feature is not evidence of plugin
   support.
6. Review with two blind reviewers on the same 10 hashed rows (joins/README.md), and check that each reviewer's
   sample reproduces from its hash inputs (RG1's did not).
7. Converting a gating row follows X66: oracle, draw and receipts inline in the row. For each current row hash,
   cite a joint replay witness containing every fixed or drawn value and its order seed. Add a manifest in
   `gates/<study>.tsv` naming two accepting reviews of the current hash, each as `<file>=correctness` or
   `<file>=recomputation` with at least one correctness review, and run
   `xtask joins docs --gates <study>`. Then run `cargo nextest` in `tools/xtask`.
8. Before converting a caching row on a new app, apply the [X67 checklist](work/MX3-x67-checklist.md#the-checklist).
   Its first step is a trace. With a file:line at the app pin, list:
   - every route that can change each cached input;
   - every cache and its key;
   - the producer and pinned conversion of every compared plane;
   - every history and reopen path;
   - every field each written file carries.

   Items 2–11 restate X67 (1)–(18) without loss (MX3's claim). In a retrospective sample of 45 findings at mixed
   draft revisions (44 unique), MX3 marked 24 as covered by the checklist: 17 from the row alone and 7 only with a
   source read (20 of 45 if four borderline marks are excluded). The trace adds 8 more that depend on app code the
   row never named. These are paper marks by one reader. MX3r agreed on 14 of 15 sampled marks after seeing the
   original classifications, and confirmed the two-valued Undo gap. The other 13 were new classes, so a checklist
   does not replace two blind row reviews.
