# PK-FC · FilmCraft adapter closing set

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-FC, file written 08:54 UTC, sha256 of the
> original `7877e82312a55bc1…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:03 RV-PK-FC · w5/RV-PK-FC/RV-PK-FC-final.md · d45e45747f241331 · READY FOR VOTE on
> restricted scope with three text amendments (no r2): (1) X5 poisoned plane is fault-injection only (pass 2 new
> encoder, encoders.rs:555, job.rs:613); run plugin check before planes are prepared, drop FC-N6 fence and "X5 red
> reproduced" from P0 exit; (2) rule for when the session lock clears (undo-only placement locks forever); CLI/MCP
> file.exportMedia unavailable in release 1; (3) .pcraft: refuse only files recording a plugin placement without a
> qualified rendition. 16/16 citations exact; R47's 11 callers are **Delivered, not accepted.** Votes are in the V
> records; findings in the [register](../../LIMITS.md).

15 December 2026 · PK-FC · Sol Medium · EC 212e73e0a0af, FC 9a5b06ca4b9f, PC f488dbacd4bb.
Committed design context: plugins-home 1ac31f9486b7508d796a6f59115deaa0ffadc486.
Input SHA-256 follows. Source reading and arithmetic only; nothing built or run.

17d3f4b42a5cd7e4af88d57ab48aba522c8381fdaaa4f214fe3c28887b6b407d  D07-filmcraft-r3.md
d5cf1d9bdda158334d12705b22eb39024b423a58d3eb0e49b03fdc4af8be1d1a  R07c-d07r3-recheck.md
4bf5f597a4805f18578f25526f1ed3fe05dacf170c7df3362024c6249e5c3ed1  R07b-d07r2-recheck.md
7d325845572fcbc86fc7b8772185df459703d6630b06b0d8b65120c177e8643e  D07-filmcraft-r2.md
0beb0cc3c2e1fa00bdd3597d6c6e073e3394f276780e0f30027e08a8a2bbce23  SINK1.tsv
a597d5d082a778992228acc46ad7a7dbbe66cf4a533a61d4656829305a41a080  D47-output-routes.md
d620a85654610ed55db652fe91963fda2052d5b5e863aedc9a628d0a64712ce8  R47-output-routes-review.md
bcbf82a0d6d887902f5c77c48f8089871183d17c19dcf70f4af39097a27c353f  R11-release-review.md
b5cd78a9e84be6a9dbbe511cdb0d46257c37c7590c1fa8e010816fcd85029110  D11-release-plan.md
2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23  cases.tsv

Packet SHA-256: 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445.

### Decision

FilmCraft P5 should qualify live current-picture CPU delivery, initially single-file software H.264
SDR 8-bit without required audio or companion output. P6 should publish one desktop unary raster offer
through the same SDK profile and package as EffectCraft. Author declares the current working picture,
its output and parameters. FilmCraft owns clock, colour/alpha, mask, blend, placement, cache and sink
policy. Require original-rendition evidence, forbid prepared plane reuse until separately proved, and
qualify each output branch. The effect receives no filesystem, network, device or command permission.
Native audio mux, saved-result delivery, browser delivery, transitions, adjustment backdrop, linked
sound, temporal and GPU picture offers each owe separate proof.

### Output and failure evidence

The milestone route map covers 82 D07 W groups (count) with all 74 FilmCraft SINK1 ordinals assigned
once (count). R07c found 15 upstream or wrong-owner citations, six partial and six terminal in a
27-group sample (counts). Group membership gives no execution credit. Distinguish a checked picture
sent to an encoder, a packet entering a mux, and authority to publish its final destination.
Some routes hand results to a shared widget or callback. The map names that actual boundary; installed
continuation, nested-driver and backend behavior remain open. R47 also found the exclusive host
publication lane. The pin shows three production command consumers (count) for exclusive host creation,
including the in-folder variant, independent of abstract and concrete declarations.

- W45 can take an old same-shape plane at the same frame index after the CPU path qualifies another
  frame. W36 can already write a sidecar before the job fails. App capture can already write a PNG
  before MCP returns. Qualify and commit at the real boundaries.
  Sources: plugins-filmcraft/crates/export/src/encoders.rs:438,
  plugins-filmcraft/crates/engine/src/export_tools.rs:539 and
  plugins-filmcraft/crates/ui-egui/src/app/control.rs:205.
- Use a single writer-owned private stage and current authority for publication. A successful control
  publishes once and the decoded output contains the tested change. Inject the same-index foreign plane
  across rewind and check that it cannot reach the sink. Cancel or revoke between private stage and
  final hand-off and leave public bytes and prior result untouched. Long jobs can retain private staging
  only if its exact inputs, permissions and destination requalify. First release can simply discard it.
- R47's proposed synchronously scoped Checked cannot travel through a job or async callback. Keep
  owned private data plus identity across the boundary and reissue at sink use. Serialize the
  irreversible step with the current sink epoch or check inside the actual recipient. A prior check
  followed by an observable race is insufficient. An affected route that cannot implement this stays
  closed. During P2, preserve originals and prior recovery by suspending affected save/autosave. After
  the P3 carrier proof, write editable state and pins without an unqualified rendition. Keep native
  unknown behavior distinct from guest failure, as R47 requires.

### Placement switches

Gate placement and resurrection from undo, load and paste before incompatible work can start or cross a
sink. Include outstanding jobs, history and cached pixels. Clean projects retain native dispatch and
export. If an outstanding action cannot stop safely, refuse admission until it settles. Cost **not measured**.

- Force the accepted affected export plan to GPU Rendering Off before renderer acquisition at
  plugins-filmcraft/crates/export/src/pipeline.rs:234. Reflect the disabled switch at
  plugins-filmcraft/crates/ui-egui/src/panels/export_mode/settings.rs:804.
  “GPU picture rendering is unavailable while this project contains a plugin placement.”
- Refuse affected web export before sidecar, job creation or stepped advance. Fence both virtual
  write variants and embedded callback. “Browser export is unavailable for projects with plugin
  placements.” Sources: plugins-filmcraft/crates/engine/src/export_tools.rs:545,
  plugins-filmcraft/crates/engine/src/lib.rs:908, plugins-filmcraft/apps/filmcraft-web/src/fs.rs:365
  and :382, and plugins-filmcraft/apps/filmcraft-web/src/host.rs:202.
- Generic dispatch checks the actual destination before invoking CLI, MCP or direct app handlers.
  Block intercepted long commands and batches. N1 admits before pre-dispatch background adoption,
  and direct picture routes have separate render and output gates.
  “General automation commands are unavailable while this project contains a plugin placement.”
  Sources: plugins-filmcraft/apps/filmcraft-cli/src/main.rs:211,
  plugins-filmcraft/crates/automation/src/server.rs:270 and :709,
  plugins-filmcraft/crates/ui-egui/src/control.rs:659 and
  plugins-filmcraft/crates/engine/src/lib.rs:1098–1123.
- Independent sibling fence precedes any PhotoCraft plugin-bearing composite export to FilmCraft.
  Challenge cold decode, warm pool, proxy, thumbnail and detached rendition in a clean FilmCraft
  project. For detached copies that lost provenance, withhold production on controlled paths until
  the receiving reader can prove the source. Positive FR waits for F1–F3, shared pin and archived
  resave. Source: plugins-filmcraft/crates/media/src/still/pcraft.rs:17.

### Release edges and exits

P0 lands N1/P1n/N2/N3/N4/G (six patches, count). X7 on the 82 groups has healthy, failing, missing and
revoked arms plus a native control. That is 410 lower-bound group/arm obligations (arithmetic).
Repeat them at every independent hand-off named in the map. Require the five switch IDs (count) to
have zero unsafe first entries and five sibling branches (count) to refuse uncertain provenance.
Record three PS1 synthetic checks, one independent X5 native red result and X2a/X3 measurement records
(counts). X7 manifests and controls are also owed in EC and PC. R11's historical FC reach is 14 reached,
24 bypassed and three unknown (counts). It is not the current exit matrix.

P1 adds SL-3 → SL-2 → K-08, with the kit and EC reference consumer. P2 orders P2a before FC-P1g
and takes K-19 wire, CPU X14 and guest X7. P3 takes the K-19 carrier vectors and archived X8 before
durable writes. P4 brings full PC-N5 ahead of PC-P7 and runs disposable X6 semantics with private
FC and PC fixtures. P5 splits K-11 centre identity from temporal reads, bringing the centre portion
and its EC control into P5 ahead of FC-P4/P8. K-13 and OD10 stay in P7 and relinquish the P5 edge.
N7 expected/emitted evidence, N6 prepared-plane fence, K-10/K-10j, X5 private falsifiers and the
carrier must precede P8. Remove the GPU-float requirement from P2 and P5. K-19 release qualification
follows P8 and gates P6 cutover. In P7 or later K-16 consumes the disposable X6 evidence plus temporal
support, then installed production X6 tests actual capture and writer hooks. Only that arm can qualify
missing-guest delivery. No early phase waits on production X6 and no GPU budget decision gates P5.

### Profile and residuals

Bind refusal names the unmet requirement. Temporal: “This effect needs other frames. FilmCraft
plugins currently receive only the current picture.” Sound: “This effect needs linked sound.
FilmCraft does not yet support audio for plugin placements.” Unverified sample: “The requested picture
could not be verified for this effect.” Show reason in UI, CLI and MCP. An older picture must not stand
in for a current result when the candidate decoder never emitted the demanded picture. The centre
test needs same-size substitution and warm hits through the encoder; a timestamp receipt for the
request alone is insufficient. Strict centre leaves D24/N5b activation and linked PCM out of P6.

Load case IDs as a set: 300 overall and 100 PR (counts). PR071 is a converted paper writer case and
prioritizes two strengths and a poisoned plane in the installed EC/FC comparison. PR036 remains paper.
No case grades move. L-001/L-005/L-054 still owe terminal substitution and writer evidence. L-003/L-022/L-025
owe named failure, full route negatives and caller admission. L-008 owes D24 activation. L-031/L-035
owe saved-result replay and destination settlement. L-044/L-045/L-047 owe sibling provenance,
archived recovery and shared carrier evidence. The R07c A02 hold, D46 chronological-plus-direction
choice pending approval, and J1 private validated edit and generated-asset adoption remain carried.
Kit owners decide exact-digest admission. FilmCraft codec/cache owners and D13a decide emitted identity.
D04/D47 output owners decide destination and brand enforcement. PhotoCraft/craft-doc own the F3 floor.
The leads can vote on this restricted scope now. Chapter acceptance and release credit need an independent
review of the changed design and installed editor evidence. Zero installed checks ran (count).

### Vote sheet

| Decision | Chosen | Alternative | Installed evidence that decides credit |
|---|---|---|---|
| P5 dependency | Advance K-11 centre with EC control; keep K-13 in P7 | Delay FilmCraft delivery and supported cutover until full temporal/GPU stack | Same digest CPU controls and decoded H.264 under valid and same-size wrong sample, including warm cache |
| P6 offer | Current-picture clip/nest with native parameters, software H.264 first | Broader palette with GPU, temporal or linked sound also claimed | PR071 at two strengths, end-to-end output, clear bind reason for each unsupported variant |
| Route authority | Gate real consumers and terminal publication, private staging with current owner | Guard ordinary CPU renderer and trust later substitutions | W45 poisoned plane, W36 early sidecar, late revoke, app capture before reply, unrelated destination sentinel |
| Unsupported entry paths | Session-scoped GPU/web/generic dispatch holds with destination check | Per-visible-sequence or UI-only switch | Inactive-sequence placement and warm/job/bridge cases have zero unsafe entries, clean controls still reach native behavior |
| Saved results | Disposable X6 before release; production X6 after K-16 | Use a fixture receipt to authorize old rendered bytes | Installed accept/accept/refuse replay with changed implicit input and same-stamp substitution |
| Sibling composites | Producer fence ahead of rollout, then positive FR after shared floor | Accept existing saved composite on clean FC project | Archived resave, warm derived invalidation, held detached original and qualified fresh composite |
| P0 first exit | Count route/arm obligations and independent native red evidence | Credit seam reach from the historical family counts | X7 actual owners on all three editors, PS1 archive/overwrite controls, and X5 red reproduced |
