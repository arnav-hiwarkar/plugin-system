# API 4 plan · entry point

Design and planning record for the 13–14 December 2026 engagement, from plugins-home `9142d80`. Nothing here is
built or proven in an app. **No host delivery gate has passed.** The live state, owners and objections are in
[LEDGER.md](LEDGER.md). This page is the map. Draft: the lead refines it as results land and finalizes it in P5.

## Validate everything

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

`joins` checks every study table against the 100-case sample, the seam inventory, defined SDK operations,
permission families and null outcomes ([joins/README.md](joins/README.md)). `seams` checks each cited symbol at its
pinned revision without fetching. `--gates <study>` checks that every converted row is named in
[gates/](gates/) with the FNV-1a hash of its current line and at least two distinct review files in `work/`, each
with exactly one line `Verdict <row>: accept <hash>`, so an edited row fails until two reviews accept the new hash
(before ae8af40 a substring match let `I do not accept <hash>` pass, [FR1](work/FR1-readme-review.md)). Each review
is named with its role, `<file>=correctness` or `<file>=recomputation`, and at least one must be a correctness review:
before this rule two figure-only recomputations could install a row a correctness reviewer had rejected
([AR2](work/AR2-gate-method.md)). The role is recorded by the lead after reading the review; the validator checks that
it is recorded, not that the review did its job. These
commands check names, offers, clause structure, membership, hashes and verdict lines. They do not read the reviews'
reasoning: before accepting a manifest, read each review. They cannot certify an oracle, prove that a gate list is
complete (deleting a manifest line still passes, [RW1](work/RW1-readme-review.md)) or show a post-freeze draw. A
cold runner receipt can show when an input was drawn and which attempt consumed it; it cannot show that the oracle is
right or the gate list complete. Compare each manifest's gate list with the proof plan by hand. `products` checks the 24 samples and the [corrections overlay](../products/corrections.tsv). Run nextest
after any data edit: `tests/products.rs` pins counts from the live docs.

`--gates soundcraft` passes. SoundCraft SC038 round 6 (`ad79817586c4d2b6`, installed 19:04 UTC) was the first installed row with two accepting reviews of its current hash: [RB48](work/RB48-sc-review.md) recomputed the header check against the pinned writer and [RB49](work/RB49-sc-review.md) walked every field the reader consumes on reimport. It took six rounds of paired reviews. This is a document check, not a delivery gate: no SoundCraft bounce, guest or reader ran, and the offline bounce and reimport proof remains open. `--gates materialcraft` passes too: MaterialCraft MN112 round 4 (`ce17b55c2be46448`, installed 20:41 UTC, commit 57f849c) has two accepting reviews, [RB91](work/RB91-mc-review.md) (no passing wrong implementation outside the declared residuals; four new faults inside them go to the catalogue) and [RB92](work/RB92-mc-review.md) (recomputation). It took four rounds and was the first row written under amended X70's enumeration. The same limit applies: no MaterialCraft cook, guest, GPU, EXR file or runner ran. `--gates texturecraft` passes as well: TextureCraft TG174 round 4 (`68afe32bc9dc5a7c`, installed 20:57 UTC) has two accepting reviews, [RB105](work/RB105-tc-review.md) (no passing wrong host or guest outside the declared residuals). It still conditions draw admission on reduced-precision faults, which amended X70(7) bars: RB105 measured 23.9% rejection in its stored-word model, including the first attempt for recorded draw 6. Remove that condition, keep the rounding comparisons as fixed controls, regenerate the records and seek both reviews of the new hash before crediting X70 compliance ([AR2](work/AR2-gate-method.md)) and [RB106](work/RB106-tc-review.md) (recomputation). It took four rounds. No TextureCraft guest, history, flatten, writer or reader ran. The `--gates effectcraft` and `--gates filmcraft` commands fail at present, and that is by design. [CV2](work/CV2-gates-confirm.md) rejected round 3 of both rows. CV4 rejected round 4, CV5 and CV6 rejected round 5, CV8 rejected round 6, CV7 and CV10 rejected round 7, CV9 and CV11 rejected round 8, and CV12 and CV13 rejected round 9, CV13 finding only one-sentence faults. CV14 and CV15 rejected round 10. CV15 found three faults outside the declared uncredited classes, each with a one-sentence fix, and nothing else; CV14 gave two tested fixes. CV16 and CV17 rejected round 11: vertical reflection at the frame border passes both rows, the faint witness never crosses a tile seam, and two faults (which compositor delivered the FilmCraft preview, and EffectCraft's binary16 preview frames) can be named in text but proven only by a runner that observes them ([RN1](work/RN1-runner-observables.md) specifies those observations). CV18 and CV19 rejected round 12, each with one-sentence fixes, and CV19 judged the stop condition unmet: FilmCraft's preview delivers 8-bit sRGB, not a linear plane, and a tile witness on one axis misses a guest wrong on the other. CV20 and CV21 rejected round 13 and judged the stop condition unmet, with four one-sentence fixes between them, two found by both. Round 14 is installed. CV22 and CV23 rejected it: CV22 with a right-edge padding fault under an 8 px crop and a one-ULP capture that flips binary16 tie bits, CV23 with mirror-image padding faults, a disk-cache tier the host may never write, and binary16 packers wrong outside [0.5,1). CV23 judged that one sentence per fault will not reach the stop condition, so X70 (proposed, amended after [X70r](work/X70r-convergence.md)) closes each fault axis by enumeration or declares it uncredited; the catalogue of wrong implementations must be killed by fixed witnesses and is not an admission filter. PX15 wrote round 15 that way; CV24 and CV25 rejected it (ProRes and EXR channel RAM positive controls; Redo never issued). Round 16 (PR071 `872123ef68256186`, AE029 `1ec24ce3855d8b69`, PX16) is installed under X71. CV26 and CV27 both accept PR071, so `--gates filmcraft` passes: the FilmCraft side of the first writer proof has a gating row with two correctness reviews of its current hash ([CV26](work/CV26-gates-confirm.md), [CV27](work/CV27-gates-confirm.md)). It is a document check: no FilmCraft preview, ProRes export, guest or runner ran. Both reject AE029: the pinned footage interpretation turns the fixed working red 10.0 into 10.000000954, so the row's own admission fails the reference (CV26), and a host keying history pictures on parent state and edit label passes because same-class siblings and commands issued below the top of the history line are never exercised (CV27). PX17 writes AE029 round 17. The ledger tracks them.

## Decision log

| # | Decision | Evidence | Source |
|---|---|---|---|
| X3 | Tile, time and channel are work inside one authority, not separate grants. Per-tile fresh instances only with the pooling allocator, and never with dirty memory | measured | [W09](work/W09-runtime.md), [D1](work/D1-core.md) |
| X4 | Replay uses Wasmtime with fuel and a fixed, recorded copy-on-write setting. wasmi is not an interactive runtime (7–15× slower) | measured | [W09](work/W09-runtime.md), [B2](work/B2-runtime.md) |
| X5 | "One package, many hosts" means unchanged entries under equivalent projections, qualified per entry and profile | source | [O1](work/O1-originals.md) |
| X9 | The per-request compute `Plan` is not the author IR. Host-native editable graphs first; a shared Recipe only if the Mosaic test (Q17) needs it | source, symbolic probe | [C2](work/C2-authoring.md), [S1](work/S1-ir-challenge.md), [probe](probes/c2-recipe/) |
| X10 | Bit equality is promised for finite outputs only. NaN payloads are unspecified (canonicalization costs +126.6%) | measured | [B2](work/B2-runtime.md) |
| X12 | 22 hosts; ArtCraft deferred | source | [W01](work/W01-census.md) |
| X23 | A host graph must fuse kernels or allow a custom kernel. Tiling alone leaves it at 1.71× native fused. Halos are derived, never authored | measured | [W09](work/W09-runtime.md), [B2](work/B2-runtime.md) |
| X33 | Consent renders on a host-owned decision surface with exclusive input. No guest layer may overlap it | source | [P1](work/P1-authority.md), [W11](work/W11-runtimes.md) |
| X40 | A join may only name operations the SDK chapters define; anything else is `missing:` | enforced by `xtask joins` | [R1](work/R1-w12-review.md) |
| X43 | Proposed, awaiting owner question 5; current panel input stays until the owner decides. Rule K, narrowed by S3: plugin panels get no direct key, text or IME input and own no shortcut; typed text reaches plugins only through bound property rows, one-shot command text questions (both already in ui.md and sdk.md) and a host Filter ([ui.md Open](../ui.md#open), item 4). Every affected control is listed, including collection rename and token search | source | [C3](work/C3-ui-seams.md), [S3](work/S3-proposal-challenge.md) |
| X42 | Decided: `apply_preset` carries `E::Access: Has<common::OwnData, I>`, and a read-only invocation gets `Denied`. `pick_save` returns a move-only `Destination` with only `name()`, consumed by `create`. A replay after the action, session or revocation gets `StaleHandle`. `FileRef` stays the live read handle. No registry generator is needed for this | measured: 4 compile-fail and 3 positive doctests, each failure checked by rustc error code (E0277, E0599, E0382) | [V42](work/V42-x42-check.md), [probe](probes/x42-typed-files/src/lib.rs), [K1](work/K1-permissions.md) |
| D1 | Proposed first kit: one API 4 kit with qualified profiles; `raster.effect`, `asset.preset`, pure `text.checker` first; full replacement gates unchanged. Keep D179's package-wide registry check for the first release | stub, 20 tests; S2 found one staging defect | [D1](work/D1-core.md), [S2](work/S2-core-challenge.md) |
| X7 | Adapter cap: EffectCraft about 2,260 lines, FilmCraft about 2,515, just over 2,500. AL1 measured six seam mappings at 35.5 lines per M and 43.25 per L; FilmCraft fits only if L seams average 54.6 lines or less. At E8 and F5 run `xtask adapter-budget <app-root>` with declared hook ranges: the formal and the conservative count (adapter plus external wiring) must each be ≤2,500 handwritten lines; a 2,400-line adapter with 301 external lines fails at 2,701 ([P22](work/P22-adapter-budget.md)). Open until the L2 recount | paper arithmetic; measured seam samples (AL1) | [S2](work/S2-core-challenge.md), [AL1](work/AL1-adapter-lines.md) |
| X46 | Narrowed by S3: the chapters already require installs to land off (permissions.md:14–35), but the clean kit at 7c9c70be34e1 enables the entry for every app it names (`crates/ext-store/src/store.rs:200–202`, H5). The Kit gate now checks it in the new host store: a file install is Off in every app it names, and only the activation boundary or an isolated test host's synthetic decision makes it Active; real approval is tested at Trust and E2 (R11 F6, PR11) | source | [G3](work/G3-author-loop.md), [S3](work/S3-proposal-challenge.md) |
| X47 | Redundant (S3): document-api.md:81–106 and persistence.md:546–589 already require stable identity for saved references; carried as acceptance tests (renamed target, removed parameter) for macros and expressions. S4 upheld X9 (X55); the runtime Mosaic test (Q17) remains open | source, scratch probe | [G1](work/G1-authoring-ways.md), [S3](work/S3-proposal-challenge.md) |
| X48 | Rejected for the first kit (S3): the FilmCraft adapter can rebuild both clocks from native fields (four scratch tests). An editable EffectCraft shot returned from FilmCraft is qualified later with the existing fragment contract | source, scratch tests | [CP3](work/CP3-shared-features.md), [S3](work/S3-proposal-challenge.md) |
| X49 | Redundant (S3): [permissions §11](../permissions.md#11-plugin-to-plugin-commands) already requires a typed bounded reply; the SDK binding completes it when plugin-to-plugin commands are offered | source | [CP3](work/CP3-shared-features.md), [S3](work/S3-proposal-challenge.md) |
| X54 | Join acceptance cells are drafts; joins are a coverage map (operations, scopes, seams, offers, statuses are machine-checked). Reviews found 58/100, 6/30, 8/44 and 13/40 sampled cells wrong after rewrites; only VectorCraft (R8a) and DeckCraft (R9) passed, and MailCraft later (RA). Reviewers' corrected cells are applied; a host's gating tests are converted under review when its work package starts; focused review goes to FilmCraft first | review samples | [R6](work/R6-rewrite-review.md), [R7](work/R7-records-review.md), [R8a](work/R8a-review.md), [R8b](work/R8b-review.md), [R10](work/R10-calibration.md) |
| X55 | X9 holds for Mosaic (S4, second model). Q17P's source gaps are real: TextureCraft starts a fresh MaterialCraft export per linked request and loses output identity at the fill boundary. They close natively with a retained, bounded MaterialCraft worker, explicit typed port bindings and ID-based fill (estimated 540–870 changed lines, hypothesis). S4's Rust acceptance test decides at runtime (Q17) | source, 10 checks | [Q17P](work/Q17P-mosaic-paper.md), [G1](work/G1-authoring-ways.md), [S4](work/S4-x9-adjudication.md) |
| X57 | No expiry (licence term, catalogue index, publisher key, platform signing certificate) disables an installed, approved package, changes its grant or makes its saved data unreadable; licence expiry withdraws only named features; an out-of-date catalogue stops only refresh and catalogue installs. E2 tests the installed-data part (advance UTC, reopen offline, same decision, grant and slot bytes); Kit checks that the activation path has no catalogue or expiring trust dependency; named-feature expiry is tested at E3 with an entitlement-reading guest only if the owner adopts O13. Licence policy itself is provisional under owner items O13 and O17; a free run continues across expiry, a dependent run's lease ends at the signed cutoff (R11, PR11). The clean kit at 7c9c70be34e1 already confines index expiry to `ext-core/src/index.rs:123` | source; public case in the failure check | [permissions](../permissions.md#licence-files), [roadmap E2](../roadmap.md), needs/checks/ecosystem-failures.md |
| X58 | Editable graph assets are tested at the MaterialCraft `material.node@1` gate (L1), not in EffectCraft's first kit, which has no saved editable graph (C4, second model). The test: save, reopen and rewire one graph asset. Nuke gizmos are 1,373 of 2,604 deduplicated listings; functional graphs are 73 of 100 in the graph-rich Designer sample; Photoshop's sampled catalogue is mostly recorded actions. The stored form stays with Q17 and S4 (X55) | public counts | [G2](work/G2-authoring-evidence.md), [C4](work/C4-graph-asset-cost.md) |
| X60 | Local withdrawal: a host-owned "Block this build" by digest survives remove and reinstall and is checked at bind, admission, cache fill and sink handoff (E2). Now carried by the Blocked state (permissions.md §10) | source | [N3](work/N3-needs-integration.md) |
| X61 | Every host decoder of package or plugin bytes (fonts, presets, images, model packs) is classified and tested against engine §3.4: `SafeRust` (no unsafe in the decoder or its non-stdlib dependencies; strict manifest and preset JSON may use a reviewed, pinned pure-Rust closure whose internal unsafe sits behind safe slice APIs) or `Confined` Wasm under the existing runtime; anything else is withheld (Kit, E1). R11 found the literal rule excluded the kit's own serde_json parsing; PR11 agreed and wrote the narrower rule. Measured: a 4K PNG decodes in Wasm at 1.39–2.14× native with identical pixels (M2) | source, measured | [N3](work/N3-needs-integration.md), [M2](work/M2-runtime.md), [R11](work/R11-decision-audit.md), [PR11](work/PR11-pair.md) |
| X62 | AniCraft adds host-owned `rig.bake`, `rig.restore` and `rig.capture-drawing` at L2 as single-host `app.anicraft` operations a plugin command may call (S6), not a new SDK kind; a plugin cannot read the evaluated rig. Evidence: two tools by two authors plus one stated workflow (S6). Sample every frame on one pinned revision, then write all keys in one publication | public, source | [AP7](work/AP7-design-anim/summary.md), [S6](work/S6-x62-check.md) |
| X64 | SoundCraft: a guest never starts, stops or moves the project transport (refusal test at a marker crossing; three later host-owned routes); recording state is offered read-only as `transport-recording@1` for parity with the native per-block flag | public, source | [AP13](work/AP13-reaper/summary.md), [PX64](work/PX64-transport-pair.md) |
| X65 | Each converted gating row adds a `held:` case whose input is drawn after freeze (recorded seed, or chosen by the reviewer), because a plugin keyed by the known inputs passes any fixed list; F4 and F5 also need an attempt receipt (cold dispatch). Enforced by `xtask joins` | two blind reviews | [RB1](work/RB1-p04-review.md), [RB2](work/RB2-p04-review.md) |
| X66 | A converted pixel row carries a held whole-plane comparison against a cited reference model over seeded plates whose constraints force every discriminator, and its receipts bind byte-exact SHA-256 hashes that the verifier recomputes. Held strengths are drawn on a 0.001 grid at least 0.002 from any multiple of 0.005, so rounding to 0.01 or 0.005 fails, and kernel plates put an impulse on each of the four borders. Each converted row's report carries one explicit seed meeting every held constraint jointly ([RV9](work/RV9-r3-check.md) found AE029's first count infeasible), and states its oracle, draw and receipts inline, because the manifest hash binds only the row ([RB12](work/RB12-p07-review.md)). Applied to FilmCraft PR071 (F2–F5 under FC-R1) and EffectCraft AE029 (E4, E6–E8 under EC-R1). Receipts prove custody only for planes the kit labels itself | ten reviews for PR071, six for AE029 (RB9, RB10, RV7, RV8 found the rounding, border and post-rewrite writer gaps) | [P04 report](work/P04-filmcraft-gates/report.md), [P06 report](work/P06-effectcraft-gates/report.md), [gates/](gates/) |
| X67 | Proposed. A converted row whose host caches or reuses results ends its held run with a seeded edit walk. On each sink independently, after a primed and receipted warm hit, the walk applies one edit at a time. It covers every input class in the row's closed list of cached inputs (the row states that list. inputs outside it are held at stated values and are uncredited), in a seeded random order, and each edit is kept. After every step the whole output is compared with the reference for the current inputs. Every walk edit is valid and in range, so a refusal or a missing output fails the step. Every reuse binds the SHA-256 of the full current input bytes, which the verifier recomputes. Reason: CV2 and CV4 each found a cache that omitted one input, and no enumerated edit exercised that input. The omissions were mask opacity, the upstream plane, the mask edge, and a reduced copy of the input. Enumerating omissions one review at a time does not converge. Amended after CV5 and CV6: (1) A draw is admitted only if every reachable one-edit transition changes the independent reference by more than twice the tolerance; otherwise it is redrawn. (2) Before each sink, the pre-walk inputs are restored. Receipts name their sink, and no other sink's hit counts. (3) The row states a closed list of cached input classes, which the walk covers. Every other input is held at a stated value and is uncredited for cache coverage. (4) The held draw is replayed from the runner's recorded values (every drawn value and input hash), not from a seed alone. The report's witness lists every drawn value (RB18, RB20). Amended after CV8 and RB15: (5) A geometric edit is admitted only if every band it crosses changes the reference. For example, an isolated 3 px edge step must change each crossed column. (6) The first delivery after each restore is compared. (7) After the last step, Undo once, then apply a different value of that class, because a revision counter restored by Undo can collide. (8) The runner executes eight independently admitted draws, and all must pass. A cache that is wrong only on some inputs is then caught with high probability, without listing each failure shape. Amended after CV10: (9) Draws cannot catch a fault whose trigger is never issued, so the walk also carries fixed witnesses. These are a dense lit row that every geometric edit crosses, isolated geometric steps of each small size in both directions, continuous levels not exact in reduced precision, and a reverse-order return pass. Amended after CV9, CV11 and MX2: (10) small steps also run from five covering-array states, so every pair of other classes takes all four value pairs, and faults that depend on three or more classes, or on edit adjacency, are uncredited. (11) Plates present out-of-range input, and the row states its credited range. (12) The order is redrawn until its last class has a third value, and the return pass skips classes already at baseline. Amended after CV12 and CV13: (13) out-of-range witnesses are admitted by their effect after storage, range endpoints are fixed samples, and a sink whose writer floors or clamps compares against the reference transformed the same way. Amended after CV14 and CV15: (14) every credited range endpoint is a fixed sample in each channel, any output tolerance has one fixed witness whose correct output lands just inside the band a flush or rounding guest would alter, errors that never exceed the tolerance are declared uncredited, and the row names the compositor of every plane it compares. Amended after CV16 and CV17: (15) a draw is admitted only if each frame side's padding is distinguishable from edge repeat and from reflection, every near-tolerance witness also runs across a tile boundary, and the runner itself observes which compositor produced each compared plane and the stored format of the delivered frame, binding both to the same sink, frame and attempt. Amended after RN1: (16) every field of a written file that the app's own reader consumes on reimport is bound by a clause, checked by the runner on the closed file (`obs.file_fields`). Amended after CV18 and CV19: (17) every delivered frame is compared at two named points, a pre-conversion capture against the reference and the delivered bytes against that capture's pinned conversion (rounding mode stated), cache hits included and across reopen; tile witnesses sit one sample before an interior tile corner; border checks also run on an input whose leading column is transparent. Amended after CV20 and CV21: (18) a byte comparison names the pinned conversion function and its settings, never "its conversion"; every one-sided witness (padding strip, tile seam) runs on both sides and at every width the credited range allows; and every rounding rule a row states has a fixed sample that forces its tie. On trial in round 14 of PR071 and AE029 | CV2, CV4 found three omissions in three rounds; CV5 and CV6 found blind draws and unwalked inputs; CV8 partial invalidation; RB15 Undo-restored revisions; CV10 one-direction steps and never-issued triggers | [CV4](work/CV4-gates-confirm.md), [ledger](LEDGER.md) |
| X68 | Proposed, amended after MX2. Build the gate runner rather than adding more row text. Build now: the admission check against the independent reference (every reachable transition, plus every isolated, Undo and return step, changes the reference by more than 2ε and every crossed band changes), validator witness binding with exact replay, and typed comparators with decoded artifacts. Build once app adapters run: the per-sink and reversible-branch driver, and read capture with per-handoff substitution. The kit entry cache that binds request and return digests is an acceptance requirement of W8 package 31, not a runner step. Once a mechanism runs, rows may drop the clause it automates and cite a versioned rule. Until then they keep inline obligations and two reviews. Freeze the mechanism specs by hash and score later rejections blind before quoting a block rate | MX1 sorted 127 findings from 36 reports into 19 classes. In-sample, 9 of 10 rejections are blocked and 2 of 10 fully covered (MX2). One later rejection, RB24, is also blocked. Faults in host-owned caches still need adapter-named geometry, and only people can judge which result is correct | [MX1](work/MX1-finding-classes.md), [MX2](work/MX2-mx1-challenge.md) |
| X69 | Proposed after RN1, RN1r, RN2 and RN2r (both reviews: adopt with changes; supersedes the RN1 wording, see git history before this commit). Require runner-owned mediation of the actual operand through its consumer. Freeze and verify recorder, call sites, read paths and tested build. Refuse recorder dependencies and unaudited unsafe changes in the candidate. Host labels are diagnostic. GPU claims require the runner's device and queue through completion and use. Reopen only the frozen artifact in an empty profile. Use the eight versioned predicates in RN2. Add `obs.guest_work@1` only for scoped Wasm work. Build admission, replay and typed files first (RIFF first), then consumer custody with CPU/Wasm dispatch, native guards and publication, the AniCraft presentation barrier, then GPU binding. Keep inline obligations and two reviews until the actual mechanism passes the control and rejects the historical fault. RN2r (second model) adds destination custody: bind each claimed sink to a runner-owned destination and observation interval (for a viewport the window, surface and acquired frame), record every presentation in it, and refuse a second path to that destination even when the first path's record is correct; for `obs.guest_work@1` declare the target and metering profile, disable copy-on-write initialisation, canonicalise NaNs and treat epoch cancellation as outside any exact-consumption comparison. | Of 27 RN1 claims, 11 have a deciding operand as written, 2 need a new anchor and 14 need a missing seam (RN2's 11/3/13, corrected by RN2r after checking 14 against pinned source: #1 holds, #6 is blocked). No live passes. Fresh instances exclude private carry-over under isolation. Fuel alone proves neither private reuse nor stopping at finding 129 | [RN2](work/RN2-runner-contract.md), [RN1r](work/RN1r-review.md), [RN1](work/RN1-runner-observables.md), [RN2r](work/RN2r-review.md) |
| X70 | Proposed after CV23; amended after X70r (adopt with changes; supersedes the 19:49 wording, whose catalogue-as-admission-filter rule is withdrawn because filtering biases the held draw). A converted row closes each fault axis by enumeration or declares it uncredited; it does not add witnesses one review at a time. (1) Geometry: every geometric witness runs under the frame's four symmetries (identity, x-flip, y-flip, half-turn) and an explicitly constructed transposed witness (a lit column beside the lit row); every translation in the full credited set (PR071: all 288 nonzero (dx,dy) in [−8,8]²), every credited tile grid (AE029: all 25 odd u,v in [23,31]) with both corner placements; each witness is admitted on each input after crop and never pooled across plates. (2) Values: monotone faults are closed by fixed endpoint witnesses; interior faults by a fixed δ-net (isolated impulses at pitch 3 spanning each credited channel range, one plate per legal strength), and a fault confined to an input band narrower than the row's stated δ is uncredited. (3) Conversions: every value conversion the comparison crosses gets bypassed plates holding, per channel, every representable value in the credited range with the value one f32 ulp below its upper tie, the tie and one ulp above (binary16: 143,198 samples, 12 plates; FilmCraft LUT: 4,095 boundaries, 1 plate), plus one plate of uniformly random f32 samples; delivered bits are compared with the pinned conversion of the plate's input bits, never of the host's capture, and wherever the reference is exact the comparison is bit-exact. (4) Cache tiers: the row lists the tiers found in the pinned host source; each is forced deterministically and confirmed by a runner observation outside the host; a tier not listed, or a host path conditioned on wall-clock time that the runner cannot force, is uncredited. (5) Provenance clauses (compositor, capture, first delivery, handoff) stay uncredited or under two reviews until the X69 mechanism passes its control. (6) Positive control: the pinned host with the reference guest must pass the row (a paper model of each pinned conversion until the runner runs). (7) The cumulative catalogue is typed: every plate mutant must be killed by the fixed witnesses alone (or be killed in eight unconditioned draws with probability at least 0.95); host mutants become runner historical-fault controls; admission never conditions the draw on the catalogue. Stop condition: a confirmation review rejects only for a wrong implementation that escapes an enumerated closure, or whose eight-draw pass probability under the unconditioned draw exceeds 0.05 outside the declared residuals; its other new mutants are added to the catalogue without a new round. | X70r classified 31 findings (27 distinct) from CV12–CV23: spatial 9, value 7, a correct host failing the row 5, conversion 3, cache tier 1, provenance 1, cache key 1; 12 of 27 are mirror or next-step images of earlier fixes (4 of 5 in round 14); new kinds per round 3, 3, 4, 2, 2, 1; value range found nothing after round 10 once endpoints were fixed and a residual declared. Probe: twelve binary16 plates (143,198 samples) kill all nine structural packer mutants; CV22's host is caught at 10,112 of 20,224 ties only against the plate's input; filtering on four CV23 mutants needs about 1,470 draws per admitted draw. RB74 shows a forced tie is feasible only when the conversion is pinned bit for bit | [X70r](work/X70r-convergence.md), [CV23](work/CV23-gates-confirm.md), [CV20](work/CV20-gates-confirm.md)–[CV22](work/CV22-gates-confirm.md), [MX3](work/MX3-x67-checklist.md), [RB74](work/RB74-tc-review.md); trial PX15 (dispatched on the 19:49 wording) |
| X13 | Sample breadth: out of 10 public cases from other ecosystems, NoteCraft maps 6–7 and StencilCraft 6, so both keep their samples and add rows for the missing operations; Craft Anything maps 5, so it needs replacement rows for its own job (visual evidence, accessibility checks, caret edits). Network and process-launch cases are refused rows. Per-case maps agree on only 18 of 30, so treat them as leads. Installed: 3 NoteCraft, 4 StencilCraft and 11 Craft Anything rows added; all 18 displaced cases stay in reserves ([J13](work/J13-rows/rebalance.md)) | public, excerpt; two models | [S13](work/S13-samples.md), [S13V](work/S13V-blind-map.md) |
| X26 | EffectCraft Jobs: tag undo entries by run and fold only the run's contiguous entries; a user edit during a run closes the group and stops the run; a trimmed baseline is an error. No rebase across user edits | source, paper (pair-checked) | [D26](work/D26-ec-negatives.md), [D26V](work/D26V-ec-check.md) |
| X31 | EffectCraft queue rows pin snapshot and presets at enqueue; viewer and queue share one Source/Masked resolver with stage in cache identity; live sampled lights stay withheld until both routes carry every light | source, paper (pair-checked) | [D26](work/D26-ec-negatives.md), [D26V](work/D26V-ec-check.md) |
| X18 | FilmCraft `layers@1` reads only a host-picked clip (occurrence, track ID, `ClipId` at a pinned revision) at the current sequence tick; no track-position selector and no guest-chosen time, enforced at plan admission; withheld until the F3 peer cases pass; native Track Matte Key keeps following the track | source, paper (pair-checked) | [D18](work/D18-layers-scope.md), [D18V](work/D18V-layers-check.md) |
| X63 | A converted gating row states two or more `case: input => output` clauses with distinct inputs and outputs and a `null:` outcome; `xtask joins` enforces the structure on rows whose status ends in `+converted`; reviewers still judge meaning | measured (validator tests) | [PX63](work/PX63-varied-inputs.md) |
| Q16 | Unknown plugin data survives as a bounded versioned value in the native slot with a persistent placement ID; codec and checks in craft-libs | measured probe | [Q1A](work/Q1A-preservation.md) |

## Blocked capabilities

| Capability | Why | Owner |
|---|---|---|
| Guest network, local services, devices | RULES and goals: plugins get no network. Existing EffectCraft and FigCraft systems already reach the network (X36), so removing them loses a capability | Owner decision |
| Hard real-time live audio | Guarded Wasm with epochs reached a 2.870 ms maximum against a 100 µs block limit on this desktop (X41) | Measure on a real-time host |
| 3D scene reads (camera, lights) | `scene@1` withheld (`sdk.md:421`); 12 EffectCraft rows ([F1](work/F1-acceptance.md), [RV2](work/RV2-app-plans.md)) and Element-class products need it (X39) | Package C |
| EffectCraft capability backlog | F1 counts 74 missing operations in 50 of 100 rows: live camera or light (12), sampled masks and glyphs (11), bounded user programs (7), generated media as assets (3), larger output extent (3), click order (2), timed peers (2). [F1](work/F1-acceptance.md#recurring-missing-operations) | Package C |
| Hosts without a local checkout | LoopCraft joins are paper only | Clone, then seams |
| Direct key, text and IME input in plugin panels (proposed); unregistered decoders | Rule K would withhold direct input only if the owner adopts it (question 5; current panel input stays until then). X61 (engine §3.4) already withholds unqualified decoders; a host Filter cannot express guest-computed search (S3). BM1 says a lost capability blocks retirement: count the affected rows in each host's join before its retirement, as for X36 | Owner (question 5) and each host package |

Two technical objections stay open. **X24:** EffectCraft drops an enabled effect whose definition is missing and
returns the input on a failed slot (`pipeline.rs:906–916,725–732` at `c365cc90aa69`). At E6, with two enabled
placements, remove the first definition and let the second succeed; require refusal, with failure recorded before
the fix and success after it ([N2](work/N2-writer-path.md)). **X41:** live audio needs a real-time host measurement.

## Per-host changes, order and parallel work

- Per-host removal, data to keep, adapter size and first falsifiable test: [M1](work/M1-adoption.md). Sizes come
  from [joins/seams.tsv](joins/seams.tsv).
- Order: the EffectCraft → FilmCraft writer proof comes first. Start with native controls in both hosts. Replace
  EffectCraft's loader and Library under the retirement gates, preserving ordered placements and unknown data. Keep
  EffectCraft retirement blocked until an independently authorized pre-install preview proves fresh output from two
  exact digests with the same label, with no package installation or registration
  ([delivery review](../research/delivery-review.md#which-old-behavior-needs-a-new-test)); until then, installed
  writer receipts qualify only the scope they exercise.
  Freeze one kit and guest at E8; FilmCraft binds that same guest independently to clips and adjustments. At F5 repeat
  E8 and F0–F4 on clean installed builds, decode both the baked and live segments at two strengths, and reject bypass
  of either segment, stale output and a wrong plane, with cold dispatch and authorized warm replay. That proves one
  L1 slice. Through F5 the checker gets typing tests only; the text pair (WordCraft, then DesignCraft after local
  drafts and DesignCraft L1) follows on a writable WordCraft fork. Its converted rows (WC002, DC063) are paper drafts
  under review, not started work. Later hosts are grouped by shared capability. DeckCraft and PdfCraft keep their checker subsets
  with the text pair but move later for full workflow delivery: at most 85 (possibly 82) of their 200 rows need local operations or
  output bindings the chapters lack (X53, [T3b](work/T3b-repair.md); R9 found 6 of T3b's 91 covered by existing chapter operations, 3 more likely; imposition is a PdfCraft writer binding owed, [R9](work/R9-light-review.md)). At most three agents per batch: two writers in
  separate worktrees and one independent reviewer.
- RV2 recount ([RV2](work/RV2-app-plans.md)): the first proof does not change, because the coverage glow is a `paper`
  join row in both hosts and the writer path uses rows that stay buildable. What it proves does: EffectCraft's 100-case
  claim fell from 89 attachable to 41 buildable with a null outcome, FilmCraft's from 85 to 42 and AniCraft's from 90
  to 35 (current paper totals per 100: 41, 42, 35; older attachment counts used different cases and criteria). Only the
  fixed-radius subsets of AE029 and PR071 are converted; neither host has passed a delivery gate. Cite join counts, not adapter levels, for coverage; these counts come from acceptance cells X54 calls drafts, so they are upper bounds until each host's tests are converted under review. EffectCraft no longer offers `scene@1` or `geometry@1`
  (X39); FilmCraft's adapter estimate is about 2,515 lines, 15 over the cap (X7).
- Decision record for the owner to approve before batch 1: [ADR 0003](../../decisions/0003-api4-first-kit.md) (where, what, order, invariants, exclusions, owner gates).
- Implementation order, 45 packages with writer, reviewer, files and exit test, critical path 30, parallel pairs: [W8](work/W8-implementation-order.md) (reviewed by [RW8](work/RW8-review.md): no cycle, no shared kit manifest in any batch; amended for six findings. Before batch 1 the owner grants standing push authorization for the project forks and a targeted CI gate; before batch 5, names the writable craft-libs fork).
- First proof fixture and the first failing command at each gate E0–F5: [N2](work/N2-writer-path.md). Dependency
  half of Base resolved: [LEAD-base-resolution](work/LEAD-base-resolution.md).
- Reuse beyond parity and the three host capabilities that unlock it: [O1](work/O1-originals.md). Reuse exact writer
  bindings first, then scoped native edits, then typed handoffs with independent destination approval.
- Work split: start from the clean kit `7c9c70be34e1`, EffectCraft `c365cc90aa69` and FilmCraft `05825bc05f5a` at
  reviewed full revisions, and follow W8's 30 batches. Writer A owns kit manifests and locks, generated files, the
  EffectCraft pin and integration; writer B takes disjoint work including craft-libs. Resolve file paths for packages
  15+16 and 43+44 before they overlap ([RW8](work/RW8-review.md)). Review independently and rerun both checks on the
  merged tree. M1's per-host sizes mix canonical, worker and nine provisional estimates.

## Before batch 1 (owner)

ADR 0003 and W8 make these preconditions; none is granted here ([RW1](work/RW1-readme-review.md) finding 1).

1. Approve ADR 0003: exact interfaces, file owners, tests, worktrees and destinations, format breaks, the File cap in
   bytes, consent wording and exceptions.
2. Reconcile API 4 with [goals](../../goals.md) steps 0–9, which bar new capability before 13 in-app proofs and a second
   adapter before step 5. Keep three consecutive green Tier 2 runs at exact revisions unless expressly changed. The
   [3 December 2026 owner decision](../../../STATUS.md) holds catalogue re-signing and publication (goals steps 0 and
   6); record separately if the owner reopens either step or changes its date. Authorize changes to steps 2–5, early
   capability work and a second adapter, or wait.
3. Decide questions 2, 5 and 10 below now; record X42 at interface review.
4. Question 9: scoped push authority for the kit and both app forks and a named targeted CI gate. Ask separately
   about craft-libs push scope: package 10 already writes craft-libs. Confirm its writable fork and base before
   batch 5, and land it before packages 13 and 14 pin the same revision.
5. UI runs and publication need separate permission. Settle contract changes before freeze.

## Benchmarks and rejection criteria

[BM1](work/BM1-benchmarks.md) is the benchmark and rejection set. Order of verdicts: correct and installed first (every
positive must fail on a no-op; K1's 22 permission tests), then complete and simple (no lost capability, no surviving
old dispatch, adapter ≤ 2,500 lines), then fast enough against the same host's native control. No host qualifies
for cutover today. Measurements: [W09](work/W09-runtime.md), [B2](work/B2-runtime.md). Three older thresholds in
`research/engine-perf.md` are contradicted by the chapters ([BM1](work/BM1-benchmarks.md#which-written-claims-break)).

## Open questions for the owner

Each question carries the lead's recommendation, amended where [FR1](work/FR1-handover-review.md) (Astra High) found the evidence or reasoning short (15:12 UTC) and the evidence it rests on. None is decided here.

1. X36: keep the no-network rule and accept losing the network-enabled behaviour of existing EffectCraft scripts
   and FigCraft plugins, or define a brokered exception?
   **Recommend (amended by FR1):** keep guest networking closed and preserve ordinary automation. Block affected retirements until equivalent workflows pass, or until the owner explicitly changes the parity rule and goals for named losses. A broker could preserve gated TCP and HTTP (EffectCraft `crates/script/src/socket.rs`, FigCraft `crates/plugin/src/sandbox.rs`); decide any broker separately under O12.
2. X1 with D1: ship a narrow first SDK while keeping every replacement gate, or hold the SDK until full capability?
   **Recommend (amended by FR1):** approve the three profiles as a private proof candidate, subject to the milestone decision. Keep every replacement gate. F5 proves the video pair; the checker is qualified at Text afterwards.
3. X22: browser listings show JSPI in all three engines; reopen web session entries (D48)?
   **Recommend:** keep D48 through F5. Reconsider only after deployed Chromium, Firefox and WebKit pass session wait
   and suspension tests; listed support is not a deployed session test (H1). No milestone step before 8 needs the web.
4. BM1: trial ≤1.10× of matched native time per case as the cutover ceiling, while keeping separate startup,
   regression and retirement gates (N3)?
   **Recommend (amended by FR1):** trial ≤1.10× matched native elapsed time per cold, warm-miss, hit and edit case, including interactive p95. Keep separate previous-build noise checks, startup budgets and the required win over the retired path. Measure both qualified decoder classes (`SafeRust`, `Confined`) end to end; M2's 1.39–2.14× includes copies outside the apps and keeps Wasm eligible. Withhold unqualified readers.
5. X43, before the first kit: adopt Rule K as narrowed by S3 (no direct key, text or IME input for plugin panels;
   typed text only through bound property rows, command text questions and a host Filter)? This also decides the
   first-view input policy.
   **Recommend (amended by FR1):** adopt Rule K for panels: no direct key, text or IME events or shortcuts; bound rows, one-shot command questions and host Filters, with filter queries kept local. The history-clearing behaviour is in craft-libs `823197fcff9e` `crates/ui-contract/src/contract/text.rs:212–225,1077–1082`; the plugin undo trace is a hypothesis (S3). Gate direct input on each host's undo test, decide canvas and tool scope explicitly, and count lost search workflows before retirement.
6. X60 and N3: the chapters give this rollout no unblock. May a later release add one (the entry returns to Off and
   needs fresh consent; a reinstall of a blocked digest stays Blocked), and may an app build ship a deny list of digests?
   **Recommend (amended by FR1):** keep local "Block this build" now and leave shipped deny lists out of F5. A warned user selects the exact digest in Versions; after durable closure, new work and warm delivery are rejected across this OS user's shared store, even after offline restart and reinstall, with prior receipts and other digests preserved. There is no automatic fleet protection; decide app and catalogue distribution of withdrawals separately. A later durable unblock returns only to Off, with data intact, old authority invalidated and fresh Enable and consent where required.
7. N3: what support clock do plugins get (the 24-month window for old plugins is backed by public cases; the SDK window
   of two minor versions and 12 months rests only on O2), and does a platform's end date shorten it?
   **Recommend (amended by FR1):** propose 24 months per kind major and target, counted from a working successor. Show any earlier unavoidable platform cutoff for an affected route, Wasm included (a lost browser worker can remove the only qualified route). Preserve saved placements. Keep two SDK minors and 12 months, with removal only in a major, provisional under O2.
8. Q16 and RULES 3: generic opaque frames and ownership checks stay in craft-libs with no kit dependency, typed
   payloads stay in the kit, and the native key and namespace are supplied at the format boundary. If craft-libs must
   own shared plugin grammar, approve that exact exception to RULES 3, or put the grammar in the kit (R11, PR11).
   **Recommend:** the split as written, which needs no exception: craft-libs carries opaque bytes, the kit owns
   plugin grammar.
9. W8 owner gates before implementation: a standing authorization to push this unit's project branches of the kit,
   EffectCraft and FilmCraft forks, and separately the craft-libs fork (ADR 0003 names only the three; package 10
   writes craft-libs); a targeted CI gate on the forks (none of the three clean pins has `run-gate.yml`, RW8); and
   which writable craft-libs fork and base revision packages 10 and 13 use.
   **Recommend (amended by FR1, RW1):** approve scoped pushes for the three forks and name the targeted CI before
   batch 1. Grant craft-libs scope explicitly. Confirm its writable fork and base before batch 5 (package 10), and pin
   both consumers to the same landed revision in packages 13 and 14.
10. O13 (provisional): adopt offline licence files now, or leave licensing out of the first kit?
    **Recommend (amended by FR1):** ask the owner to defer O13 for F5. Keep X57 at Kit and E2, and digest blocking unconditional. Condition every licensed fixture, including block versus expiry in both orders, on adoption; if adopted, test named features, free runs and dependent handoff at E3. Revisit O13 independently of store publication.

11. X26 (added 16:18 UTC): when a user edits during an EffectCraft Job, the run stops and its folded units stay one undo step. Should a stopped Job instead continue in a new undo group?
    **Recommend:** stop, as decided. Continuing adds a second group per interruption and a resume rule. Revisit only if a tracking workflow shows that stopping loses work the user expects to keep.
12. VC010 (added 18:18 UTC): VectorCraft's Scale Strokes & Effects scales native Offset Path, but today it skips plug-in effects (plugins-vectorcraft 98524ed58d7e, params.rs:344-347). Should a plug-in's offset scale with it?
   **Recommend:** yes, scale it the same way as native Offset Path, so a plug-in effect behaves like the built-in one. VC010 round 2 carries this as case 6, and that case earns no gate credit until you decide ([P10 report](work/P10-vectorcraft-gates/report.md)).
13. FG062 (added 19:20 UTC): may a FigCraft instance override a plugin placement's parameters, as it can override native properties? FigCraft rebuilds instances from the main and re-applies overrides (plugins-figcraft 3edf3755897f, components.rs:1–34), but plugin parameters have no override group today. FG062 assumes yes.
   **Recommend:** yes, with the override stored in the instance's override set so a main-component edit still reaches every parameter the instance did not override.
14. AC116 (added 19:42 UTC): how is a placement's random seed derived when the user does not set one? compute.md bans wall-clock seeds but gives no formula, and a relation test cannot reject a coarse clock (two runs in the same second agree). AC116 round 3 pins the low u64 of SHA-256 over `anicraft.placement.v1`, the element ID and the placement ordinal.
   **Recommend:** adopt that formula as a kit rule for every host (with the host's own namespace and stable placement ID in place of the ordinal), so seeds repeat across processes and survive reorder; AC116's ordinary-placement case earns no gate credit until you decide ([P13 report](work/P13-anicraft-gates/report.md)).

## Code, chains and graphs (P4)

No shared author IR: each way keeps its host's stored form and only the requested evaluation is lowered to `Plan`
(X9, held by S4). Rust code and value recipes in the first kit; native graph assets at the MaterialCraft gate;
macros before the PhotoCraft and GridCraft cutovers; the script author loop in the Kit. Table, change conditions and
rejection criteria: [LEAD-p4-authoring](work/LEAD-p4-authoring.md).

## Second track: authoring ways, more apps, more things

Added by owner steering at 13:52 UTC. Each package traces source evidence to workflow, SDK operation, app seam,
permission and a test with a null outcome.

| Area | Package | Output |
|---|---|---|
| How people make plugins | G1 shared representation across six authoring ways; G2 public evidence of methods; G3 author loop | `work/G1-*`, `work/G2-*`, `work/G3-*` |
| More apps | AP1 ArtCraft study (research and seams, adapter deferred); AP2 host verdicts and second sources; then one second source per host, 20 cases each, all 22 hosts covered: AP3 NoteCraft (Obsidian, Logseq), AP4 EffectCraft (node compositor) and FilmCraft (OpenFX), W4 SoundCraft (Pro Tools), AP5 PhotoCraft (GIMP) and VectorCraft (Inkscape), AP6 LoopCraft (Ableton) and LightCraft (Capture One), AP7 FigCraft (Penpot) and AniCraft (Moho: reopened for rig baking, X62), AP8 MaterialCraft and TextureCraft (Blender), AP9 MailCraft, GridCraft, WordCraft (Thunderbird, LibreOffice), AP10 CADCraft (FreeCAD) and SolidCraft (Onshape), AP11 DesignCraft (Scribus), DeckCraft (Slides add-ons), PdfCraft (PDF-XChange), AP12 Craft Anything and StencilCraft, AP13 SoundCraft third source (REAPER: X64, paired by PX64: transport stays guest-refused, recording state added for parity). Two app plans changed: AniCraft adds host rig operations at L2 (X62), and SoundCraft refuses guest transport control and needs read-only `missing:transport-recording@1` for parity, refusing entries that require it until implemented (X64); most samples are purposive, AP11 seeded | `work/AP1-artcraft/`, `work/AP2-*`, `work/AP3-notes-files/` … `work/AP13-reaper/` |
| More things | CP1 UI and app features; CP3 plugin services, hand-offs, importers, collaboration, diagnostics; CP2 content packs; N3 failure and API-evolution lessons | `work/CP1-*`, `work/CP2-*`, `work/CP3-*` |
| Hand-over | Revision 2 alignment (RV1) and app plans (RV2); recounts of self-graded results (H4, Q21–Q23); D111–D114 carried by D123–D125 | [LEDGER](LEDGER.md#priority-queue-lead-backlog) |

## Evidence quality

Tags: `paper`, `source`, `probe-old`, `measured`, `public`, `excerpt`, `hypothesis` ([LEDGER](LEDGER.md#evidence-tags)).
Independent meaning reviews of the joins found 20–37% of sampled rows wrong before rewrites, and R5 found
62.5–70% of sampled text rows still wrong after the first rewrite (X45). The validator now reports
`distinct_shapes` and `repeated_nulls`: a study filled from a template scores few shapes and many repeated null
outcomes. All 24 studies now carry a case-specific null outcome on every unblocked row, and `xtask joins` rejects a
missing null or more than 10 repeated nulls (c93d956). Treat a join that passes the validator as well-formed, not true. After the second rewrites, reviews still found
58 of 100 (R6), 6 of 30 (R7), 8 of 44 (R8a), 13 of 40 (R8b) and 6 of 30 (R9) sampled cells wrong; only VectorCraft
and DeckCraft passed, and MailCraft after its rewrite (RA). So acceptance cells are drafts (X54): reviewers' corrected cells are applied (K2), FilmCraft
gets a full row-by-row pass (W6), and R10 measured how far two blind reviewers agree: 14 of 20 rows, kappa 0.45, with 35% and 65% wrong on the same
rows. These rates are one reviewer's judgment; class b (a passing check that relies on a missing feature) is stable
across reviewers. Reviews now name the cheapest wrong plugin and use two blind reviewers on 10 rows ([joins/README.md](joins/README.md)). Product name, kind and source fixes are applied through the checked
[corrections overlay](../products/corrections.tsv).

Converted gating rows (X66–X69) are a second, stricter evidence tier. At commit 2d5ac0d (13 December, committed 19:30 UTC)
the 18 pixel confirmation files (`CV*-gates-confirm.md`) and 53 row review files (`RB*-review.md`) in
[work/](work/) held 87 verdict lines in 59 files: 13 accept and 74 reject. Reviews still running will add more. One row gates: SoundCraft SC038,
accepted by RB48 and RB49 after six rounds. FilmCraft PR071 and EffectCraft AE029 are at round 14 (rejected; round 15 under X70 in progress). Every pixel
review pair since round 9 found one to five new one-sentence faults, so row prose is not converging. X68 therefore
moves the remaining checks to a gate runner, and X69 names its observables. RN1r then found that 7 of those 8
observables rest on in-host hooks that do not exist at any pin, and the RN2 recheck, corrected by RN2r, found only 11 of
the 27 runner closures hold even on paper (2 need new anchors, 14 are blocked), so the runner is a design, not evidence. Four
proposals drew split verdicts (AC116 and PC035 round 2, MN112 round 2, the text pair round 6): the recomputation
review accepted and the correctness review rejected. That is why a gate needs both. Every converted row is paper
backed by dependency-free probes; no app, guest, codec or runner ran.

## Add another host or another 100 products

The steps are in [M1 §Repeat](work/M1-adoption.md#repeat-for-another-host-or-another-100-products) and
[joins/README.md](joins/README.md). A dry run on ArtCraft ([RC1](work/RC1-recipe-dryrun/report.md)) showed what they
leave out:

1. Register the study once: add `("<study>", "<CODE>")` to `STUDIES` in `tools/xtask/src/lib.rs` (the joins
   validator now derives host codes from it), and add the host's code to every row of the kinds.md §3.2 extension
   table that the host offers. Until then the validator reports `unknown study`, and every extension is unoffered.
2. Supply a nonempty report and 100 sequential workflow IDs in `docs/redesign/apps/<study>.{md,tsv}`, and cover each
   ID once in the matching `docs/redesign/pair/{studio,documents}.md` plan table; a second study of an existing host
   maps to it in `joins.rs::host`. Rebuild, then `xtask plan docs/redesign` must pass. Use
   `docs/system/products/additions.tsv` and `reserves.tsv` to reach 100 selected products with zero shortfall
   (`xtask products docs`). Registration alone fails: RW1 measured `products` exit 1 without the inventory files,
   `plan` exit 1 without a plan group, and a 50-row shortfall when only half the fixtures had eligible kinds.
   The join must match the exact exported sample even on a scratch copy.
3. Run `xtask seams` with a root that holds checkouts under the exact repo names in `seams.tsv` (ArtCraft's live in
   `~/Projects/artCraft/work/main`).
4. The native control goes in the join's `comparison` column.
5. A withheld or unoffered extension is written `missing:`; a native product feature is not evidence of plugin
   support.
6. Review with two blind reviewers on the same 10 hashed rows (joins/README.md), and check that each reviewer's
   sample reproduces from its hash inputs (RG1's did not).
7. Converting a gating row follows X66: oracle, draw and receipts inline in the row, one explicit feasibility seed in
   the report, a manifest in `gates/<study>.tsv` naming two accepting reviews of the current hash, and
   `xtask joins docs --gates <study>`. Then run `cargo nextest` in `tools/xtask`.
8. Before converting a caching row on a new app, apply the [X67 checklist](work/MX3-x67-checklist.md#the-checklist).
   Its first step is a trace. With a file:line at the app pin, list every route that can change each cached input,
   every cache and its key, the producer and pinned conversion of every compared plane, every history and reopen
   path, and every field each written file carries. Items 2–11 restate X67 (1)–(18) without loss. On the newest
   apps' first-round reviews they would have pre-empted 24 of 45 findings (17 from the row alone, 7 only with a
   source read; 20 of 45 if four borderline marks are excluded). The trace adds 8 more that depend on app code the
   row never named (MX3, paper, one reader's marks). The other 13 were new classes, so a checklist does not replace
   two blind reviews.
