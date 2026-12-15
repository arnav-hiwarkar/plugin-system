# PK-HANDOFF-KIT-CLI · First private Glow implementation handoff

15 December 2026 · PK-HANDOFF-KIT-CLI · GPT-6.3 Astra Medium · Mac · design only.
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb
plugins-craft-extensions 7c9c70be34e13d9c14508b7bc746feee00eecd9f.
Verified SHA-256 prefixes for CLI r2 73191a88be67c013, RV2 c3270a203810cfd7, signed VB2 a908d0dcc1f6d2d8,
worker 335546c4730634d9 and PACKETS 0407f4e1315b6408. source reading and arithmetic only; nothing built or run.

## Authority and patch order

VB2 = plugins-home/docs/system/plan/design/VB2-vote-batch-2.md:4,13–18,24 at f383f19.
VB3 V3-1 adopts CLI r2 as the sole implementation reference under VB2 rows 1–3 and D1–D4.
This supersedes r1 and the pending labels in CLI r2.
D4 is the signed default, subject to owner choice. No installed credit. L-003, L-046 and L-049 remain open.
References below use these w5 files and line numbers.

- CLI = PK-KIT-CLI-DESIGN-r2/PK-KIT-CLI-DESIGN-r2-final.md
- RV2 = RV2-PK-KIT-CLI-DESIGN/RV2-PK-KIT-CLI-DESIGN-final.md:12–16,52–63

Observed at the kit pin, 2 libraries and 0 command targets (counts). All 5 verbs (count) are additions.
The file split below is proposed. All paths are relative to plugins-craft-extensions.
The kit owner implements in this order. Editor owners take the final Match fixtures.

| Order | Exact files | Work |
|---|---|---|
| Foundation | Change crates/ext-core/src/lib.rs:14–21 to expose new crates/ext-core/src/glow.rs | Pure Glow1 declaration, schema and sealed validation. Keep the existing plugin.wasm contract in crates/ext-core/src/manifest.rs:153–165,205–236 separate. |
| Package I/O | Change crates/ext-store/src/lib.rs:10–16 to expose new crates/ext-store/src/glow.rs | Seal packages separately. Inspect and Off import share only bounded read, validation and whole-byte identity. Reuse applicable checks from crates/ext-store/src/unpack.rs:86–173. Its unpack_into writes files and member hashes alone cannot establish Test identity. Leave install and enablement in crates/ext-store/src/store.rs:141–202 untouched. |
| Command | Add crates/craft-ext/Cargo.toml, crates/craft-ext/src/main.rs and crates/craft-ext/tests/it/main.rs. Update Cargo.lock when implemented. | Cargo.toml:1–3 already includes crates/*. Wire arguments, streams and exits once. Put CLI fixtures below in the single integration target per AGENTS.md:51. |
| New | Add crates/craft-ext/src/new.rs and crates/craft-ext/templates/glow/lib.rs | Emit the scaffold with the pinned harness. Reuse ExtensionId::new and in_first_party_namespace in crates/ext-core/src/id.rs:44–75. |
| Build | Add crates/craft-ext/src/build.rs, crates/craft-ext/src/lower.rs and crates/craft-ext/src/project.rs | Capture inputs, check and lower the closed grammar, seal. Share lower.rs with Pack and project.rs with Test and Pack. |
| Test | Add crates/craft-ext/src/test.rs and crates/craft-ext/src/harness.rs | Verify Build identity and independent reference words. Commit the frozen pass before output. |
| Pack | Add crates/craft-ext/src/pack.rs | Replay under exclusion and publish from the tested object. |
| Inspect | Add crates/craft-ext/src/inspect.rs | Use shared immutable package validation and format actual fields. Can be tested once package I/O exists. |
| Editor boundary | No additional kit verb | Exercise manual paste in each editor after the CLI produces real artifacts and independent lines. |

The trusted local kit keeps private immutable staged objects and one atomic current record per canonical project.
Serialize across processes and aliases. Keep this state separate from live inputs, exports and the editor store.
Recover only durable committed state. Refuse ambiguous transitions. Argument rejection or interruption before
durable acceptance leaves prior state alone. A coherent rollback of trusted state is outside this assumption.
See CLI:29–41,142–169 and RV2:30–36.

## Public contract and state by verb

CLI:43–88. Success exits 0. Stdout line counts in command order are 1, 0, 1, 1, 4.
End each printed line with LF. Path lines are bare absolute native paths that round-trip on one line.
Refuse unrepresentable paths before publication. Progress and diagnostics go to stderr.
Every pre-output refusal below exits nonzero with empty stdout. Start stderr with the following template.
Grammar errors add the source location on a subsequent line.

~~~text
BLOCKED — <reason>. <repair>.
~~~

These are all the supplied literal first lines (CLI:81–88). Use the first for missing artifacts,
the second for invalid artifacts. Use the third line for a wrong threshold once preceding checks pass.
The design assigns no individual nonzero numbers or further literal messages.

~~~text
BLOCKED — Artifact is missing. Check the printed path and inspect the existing file.
BLOCKED — Artifact is invalid. Choose an intact package and inspect it again.
BLOCKED — Expected bright threshold 0.8. Build and test the intended recipe.
~~~

### `craft-ext new glow --id <owned-id>`

From the caller's directory, read the ID, destination availability, template and pin. Namespace ownership
is an author precondition. Publish a complete project root with Craft.toml (ID, initial version, SDK pin,
no colour key), src/lib.rs and pinned reference harness. Print `<project root>`.
Refuse missing, invalid or reserved ID, unavailable or occupied destination, missing template or pin,
path or write failure. Preserve existing projects. The template is CLI:105–117 verbatim (13 LF lines,
343 bytes, counts, RV2:39–41).

~~~rust
use craft_plugin::prelude::*;
#[derive(Inputs)]
struct Glow {
    #[param(default = 1.0, range = 0.0..=1.0)]
    strength: f32,
}
fn glow(source: Image, p: &Glow) -> Result<Image> {
    let bright = source.bright(white(0.8));
    Ok(source.light(bright.blur(Px(24.0)), p.strength, Halo))
}
craft_plugin::plugin! {
    effect "glow" => glow;
}
~~~

### `craft-ext build`

At generated project root, durably retire the prior candidate and eligibility on acceptance.
Capture Craft.toml, src/lib.rs, generated lowering inputs and tool/SDK pin consistently.
Seal a new untested candidate bound to the capture, digest and schema. Silent success.
Refuse missing or inconsistent inputs or pin, grammar, registration, schema, finish, operation,
wiring, literal or bounds errors, dynamic code, seal or commit failure. No prior pass revives.

Shared Build and Pack rules (CLI:90–138). Check bounded raw tokens through EOF before cfg or expansion.
Allow ordinary whitespace and non-doc comments between tokens. Preserve boundaries and require the exact
items, attribute, statements, wiring, literals, Ok wrapper and registration above. Image names recipe nodes.
Never evaluate the body. Lower one current source and one output through bright@1, blur@1 and light@1.
Require threshold f32 0x3f4ccccd, sigma 24 px, cropped Halo and finite f32 Strength in [0,1], default 1.
The reference declares exact, EC255, PC255. Accept only nonempty unique ordered subsets of this list.
Reject extra ports, assets, callbacks, aliases, fallbacks and operations. Check sealed bounds and framing,
shape and identity, ordered operation headers, then operand structure and exact values.

### `craft-ext test --expect glow-a`

At project root, durably retire eligibility on acceptance while keeping Build identity.
Hold the staged bytes, hash the entire package, compare with Build, validate actual declaration and schema,
and verify the associated capture and pin. Compare independent pinned fixed-partition pre-finish words for
inclusive cutoff, full, half and zero strength cases. Reference terms per axis are 145 full and 73 half
(counts, CLI:59–64). Atomically bind that object, pair, frozen Build capture and pin with eligibility.
Only then print `<digest> <schema-id>`. Use 64 lowercase SHA-256 hex digits, one ASCII space, the exact
whitespace-free generated schema ID and LF (66 + encoded schema length bytes, arithmetic).
Refuse missing, substituted, invalid or ambiguous staging, unsupported expectation, wrong pin, schema
or recipe, missing independent golden or harness, failed comparison or commit. A torn print after commit
leaves a pass but supplies no independent proof. Retain the complete line separately before Pack.

### `craft-ext pack`

At project root, hold exclusion through output. Read current eligible A, verify digest, schema, declaration,
frozen capture and recorded pin. Recheck and re-lower that capture privately. Compare the full declaration
and all encoded bytes with A. Copy committed A into a private temporary file in the destination directory,
verify the copy, publish atomically, then print `<artifact>`. Never read live source or publish replay bytes.
Refuse missing, untested, ambiguous or damaged state, pair mismatch, unavailable or invalid frozen input
or pin, failed replay, any byte difference, bad destination, copy or publication failure. Preserve an intact
passing record on failure. Interruption after publication can leave a whole artifact without output.

Ordinary Pack uses whichever pass is current under exclusion. For exact recovery require the original
independent pair selecting that eligible A plus successful replay. There is no historical selector.
If replay evidence vanished or ordinary Pack cannot keep the original pair selected through publication,
use a separately verified intact copy with the original pair or rebuild and test anew from intended source
and pins under exclusive control. Stop if neither repair is possible. For a new candidate follow these steps.
Repeat Pack, Inspect and Off review with the new line. Only comparison to both original fields proves
exact recovery. Never complete lost proof from Inspect or retest a retained slot for it (CLI:171–182).

### `craft-ext inspect <artifact>`

Read only the path's bounded immutable bytes. Validate and hash that same sequence independently of
project state. No state write. Refuse missing, unreadable, ambiguous or malformed input, cap or integrity
failure, unsupported schema, pin, recipe, operation or finish. Reference stdout follows CLI:69–72.

~~~text
UNBOUND — Open this package Off in Plug-ins for review. Use your successful test line.
ID <id> · version <version> · entry glow · digest <digest> · SDK pin <sdk-pin>
Schema <schema-id> · Strength f32 = 1 [0,1] · threshold 0.8 white · fixed sigma 24 px · cropped Halo
Recipe finish: exact, EC255, PC255 · Current source only · no extra grants · no guest calls
~~~

Use actual values and join the actual ordered finish subset with comma and space. Keep target, bound finish
and bound cost pending. Operation versions, signal, gain, crop, border, access and cost belong in Details.
An exact-only artifact can pass Inspect. Stop the reference walk Off if any required finish is missing.
The printed actual pair cannot supply the independent expectation.

## Tests to write

CLI:134–138,210–216,218–231 and RV2:22–49. For CLI r2:217 the pack_frozen_loss row below controls.
Restore valid byte-identical live inputs before any isolated frozen loss. Fail on any attempted live
fallback, even if Pack ultimately refuses. Each row fails on any deviation from its expected result.
Assert the exit, exact streams and state above in every CLI case. “Refuse” includes no success output.
Use isolated projects. A means the reference package. Y means a valid earlier-tested twin as defined below.

| Test | Setup and action | Required result |
|---|---|---|
| new_reference | Supply an owned valid ID in a free destination. Run New. | Printed path opens the complete scaffold. Compare source bytes to the fixture, manifest fields and pinned harness. |
| new_preserves_existing | Repeat New over a marked project. Separately omit ID, use invalid or reserved ID, remove pin or template, inject write failure or use an unprintable path. | Refuse each. Marker unchanged, no partial project published. |
| build_closed | Build the fixture, then repeat with whitespace and non-doc comments between tokens. | Silent success, exact reference declaration and untested capture each time. Pack refuses before Test. |
| build_eof | Append a cfg-disabled item after valid registration. Also feed this mutation directly to the replay parser. | Both reject through EOF with location before staging or publication. |
| build_mutations | Starting from a pass, separately try Err(loop {}), a branch, Ok(source), constant or multiplied strength, .9, shadowed or qualified white, disabled registration, bad wiring, changed pin and missing source. | Accepted Build refuses each, leaves no eligible predecessor. No body runs. |
| test_reference | Build A, edit live source, Test A with independent goldens. | Compare all reference cases. Committed capture belongs to Build. Verify exact output against independently hashed package and actual schema, after commit only. |
| test_stage_swap | Replace staged A with valid Y before Test. | Refuse against Build identity despite Y being valid. Pack refuses. |
| test_no_pass | On accepted Test remove harness or golden, change one golden word, damage staging or fail commit separately. Also reject unsupported expectation as an argument before acceptance. | Accepted failures leave no eligibility. Pre-acceptance rejection preserves previous state. |
| test_torn_line | Interrupt successful Test output just after the digest. | Committed pass survives. Partial text cannot Match or be completed from Inspect. |
| pack_frozen_loss **D1** | Keep eligible A and its line. Damage export and add a forbidden live branch. Pack. Restore byte-identical live inputs first. Delete only frozen source and Pack again. From intact baselines repeat with only frozen generated input lost, then only recorded pin unavailable. Keep A, line, live inputs and destination intact. | First publish original A. Trace frozen replay and committed copy origin separately. Each isolated loss requires nonzero exit, empty stdout, unchanged export and no publication. No live fallback or sealed-only copy. |
| pack_exact_bytes | Inject equal declaration but different replay container bytes. Separately fail copy verification or publication. | Refuse each, preserve intact pass, publish nothing new. Successful control copies committed A even when replay bytes equal it. |
| pack_alias_crash | Race alias Pack with canonical Build. Interrupt Build before acceptance or after acceptance before seal, and Test after acceptance before commit. Leave old files present. | Whole A if Pack wins or acceptance never occurred. After retirement refuse despite leftovers. Ambiguous state refuses. Crash after publication before print leaves only a whole export if published. |
| inspect_actual | Inspect exported A away from project after another pass. Repeat with valid exact-only package. | Exact reference lines for A. Actual subset for second package, reference walk stops Off. |
| inspect_precedence | Inspect absent file, invalid archive, then truncated package with blur@0 and threshold .9 at zero strength. Repair framing then header separately. | Missing and invalid literals above. Framing wins first, then blur@0, finally the exact threshold diagnostic. |
| inspect_bounds | Present over-cap, bad integrity, unknown pin or schema, repeated or unordered finishes separately. | Each refuses. No project or editor mutation. |

### Installed acceptance owned by EC, FC and PC

CLI:184–208,220–231. Each editor holds its own immutable review object Off with empty **Successful test result**.
Never call the pinned install or enable entry points for Off import. The installer auto-enables listed apps
(crates/ext-store/src/store.rs:141–162,176–202,235–252, per review).
Paste one complete retained line manually, treating its single LF as framing. Compare both fields
against that import. Never consult past passes, project recency, Inspect output or automatic delivery.
Bind Match to editor, import instance, actual pair and current input generation. Serialize changes and
recheck at grant. Require current exact Match before accepting or queuing any local Enable, including direct
and development entry. Confirm every reference finish while Off before target selection and the Enable offer.
Approval remains local to that digest. Match alone grants nothing. Separately bind Enable to the original
native selection revision through atomic grant (VB3 B1). A committed change even if reversed interrupts it.

Only for an otherwise eligible, explicitly named request whose source generation cannot be verified,
use “Cannot verify requested source generation. Request fresh work.” (VB3 V3-5, installed response only).

For each swap below, witness Y in the actual review copy, identical logical members and schema, distinct
whole digest, genuine prior pass and positive Match with its own line in an isolated control. With A’s line
require zero admissions, including queued requests. Exercise unchanged A positively at every claimed entry
or mark the entry unproved.

| Test | Setup and action | Required result |
|---|---|---|
| match_earlier_swap **D4** | First pass Y and retain its export and line. Use a legal alternative representation with identical logical members and metadata but different whole digest. Confirm Y validates and matches its own line. Build, Test and Pack A. Swap Y into A’s path before EC Inspect, after FC Inspect and before PC picker copy in separate trials. Paste only A’s retained line. Try normal, direct, queued and development Enable. | **Mismatch. Check the tested package and test result.** Stay Off. Zero grants, target work, handoffs and Undo (counts). No EC pre-padding raster read, FC original lookup or decode on either arm, or PC target, profile or pixel read. Any earlier-pass lookup would wrongly admit Y. |
| match_chosen_old | Retain A and its line, pass A2, deliberately import A and paste A’s line. Replace external file after copy. | **Match. Still Off.** Copy remains A. Fresh import opens Off with empty input. |
| match_generation | Queue Enable after Match. Reimport identical A, commit a selection change or change and return under B1 or edit then restore input separately. Also try empty, partial, concatenated lines and correct digest with wrong well-formed schema. | Old grant blocked. Require fresh review and Enable. Missing or malformed input withholds Enable. Wrong schema produces mismatch. |
| match_try | With all reference finishes, Match A, select qualified native target, explicitly Enable here and Try with registered policy-approved return and native checks. In separate trials cancel pending or revoke before presentation. | One presentation on success (count). Losing Try has no handoff, preview, Undo or history. Dismissal after acceptance clears view and preserves settled outcome. |

Strict swap credit stays held pending legal twins. Limited cross-version refusal and exact R0 recovery
require ordinary admission, unchanged schema, exact rebuild and verified custody (VB3 V3-3/4).
Comparator injection is separate evidence.
A threshold mutation fails grammar and cannot replace Y. No new permissions, guest calls or author steps
beyond the signed manual flow.

## Vote sheet and remaining work

| Decision | Adopted | Alternative excluded | Evidence still owed |
|---|---|---|---|
| VB2 row 1 | Five verbs, one tested slot (counts) | Historical selection | Kit stream and crash tests, then installed review and recovery. |
| D1 | Replay frozen inputs and publish verified committed bytes | Sealed-only copy | Kit traces for lost capture and publication origin. Installed review cannot establish provenance alone. |
| D4 | Manual paste only, owner may change default | Per-digest lookup, latest pass or explicit handoff | Installed real twin, older intended A and queued Enable in each editor. |

Under VB3 V3-3 draft only option 3, a private qualification annex. Ordinary acceptance stays unchanged.
Strict twin qualification remains held. Do not start options 1 or 2 without a normative vote.
Leads settle the Glow1 carrier and schema ID encoding with kit. Kit supplies concrete pins and consumes
independent QA roots. Under VB3 V3-2 independent QA owns the D28-O1 generator and data, freezes the roots
and arranges independent recomputation. Kit witnesses sealed execution. Adapter owners separately witness
native storage and actual first readers and qualify transfer and display. L-049 owner clearance precedes
implementation and installed trials.
The assigned design leaves destination naming, remaining diagnostic literals and specific nonzero codes open.
Editor owners need a genuine valid twin. Implementation and installed checks await owner clearance.

---
r2 · PK-HANDOFF-EDITS-APPLY · 15 December 2026 · GPT-6.3 Astra Medium.
Original attribution above. Inputs and exact change locations are in the sibling packet final.
Base and review under w5/<packet>/<packet>-final.md, SHA-256 prefixes below.
PK-HANDOFF-KIT-CLI 762542f1b978311a · RV-PK-HANDOFF-KIT-CLI a33d2f13b06163a1.
cur/VB2-a908d0dcc1f6d2d8.md a908d0dcc1f6d2d8 · cur/VB3-vote-batch-3.md a6e8f7376e9f3558.

r3 · PK-HANDOFF-EDITS-APPLY-r2 · 15 December 2026 · GPT-6.3 Astra Medium.
See the sibling r3 packet final for inputs and changes. The r2 footer refers to the original packet.
