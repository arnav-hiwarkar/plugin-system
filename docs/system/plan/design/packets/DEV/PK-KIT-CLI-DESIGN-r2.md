# PK-KIT-CLI-DESIGN-r2 · Pack and review the exact tested Glow

15 December 2026 · PK-KIT-CLI-DESIGN-r2 · GPT-6.2 Sol Medium · Mac · design.
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · kit 7c9c70be34e1.
r5c e461c227e64b79f4 · E01 daa9f3c162b51ecb · VB2 8d24bfd31c0f6735 · r1 2a10d60ec47ba0bc.
RV a58db1c20d08eeb5 · Open Tested ab77456482e9d4c6 · SDK r2 83185e00b9582534.
Source reading and arithmetic only. Nothing built or run. Full input digests below.

Bucket A's first private picture. Build seals A. Test commits A and prints its whole-package digest and
exact schema. **D1 pending countersign.** Pack re-lowers the frozen source, checks exact equality and
publishes a verified copy of committed A. **D4 pending countersign.** The author pastes the retained line
manually into the editor's Off review. The owner can still choose a different design default.
V10 signs r5c and V11 signs E01. E01 requires Match before every local Enable, including development,
direct and queued activation. The signature covers the walkthrough and guard.
**D4 pending countersign** for VB2's exclusive policy for obtaining the expectation.
VB1 is signed at plugins-home f14a336.

## Change table against r1

| r1 lines | r2 | Authority and effect |
|---|---|---|
| 7–18, 65–77, 248–256 | Use the signed E01 Off walkthrough and exact Inspect copy. Match is mandatory on each local Enable path. | V11 signs E01 for A. |
| 30, 53–55, 96–131, 133–154 | Build captures inputs; Test freezes the verified capture with the tested object; Pack rechecks and re-lowers that capture and compares exact sealed bytes. | D1 pending countersign. Single Pack duty. The retained test object is the only publication source. |
| 121–131, 190 | Repack requires original independent pair, intact eligible snapshot, frozen capture and exact replay. Use a verified copy or start a new intended build if replay evidence is lost. | D1 pending countersign for the Pack-specific guard. Signed E01 governs exact recovery and independent proof. |
| 65–67, 96–104, 166–186 | CLI prints the independent passing line for manual paste only. No automated match, editor launch or “Open this tested build” handoff. | D4 pending countersign. Preserves the deliberately chosen A after a later A2 pass and refuses swapped Y even if Y passed earlier. |
| 53, 60–63 | Preserve the exact source fixture and whole-source grammar. Spell out the SDK names and the Image interpretation. | D3 pending countersign for the 11 names. D2 pending countersign for compile-only Image. |
| 20–40, 42–92, 156–196 | Keep the five verbs, byte-level output contract, closed operations, sealed checks, single-slot custody and refusal fixtures. Add RV's staged swap, EOF and edit-generation controls. | Design only. Five verbs remain a base gap. |

## Base gap and implementation home

Observed at plugins-craft-extensions commit 7c9c70be34e13d9c14508b7bc746feee00eecd9f. The workspace
glob at Cargo.toml:1–3 yields ext-core and ext-store (two libraries, count). The pinned tree contains
no craft-ext command target. **Base gaps (five verbs, count)** `craft-ext new`, `craft-ext build`,
`craft-ext test`, `craft-ext pack`, `craft-ext inspect`. Closed Glow1 lowering, the harness entry,
tested custody and exact output contract also need implementation.

| Place | Observed at pin | Proposed boundary |
|---|---|---|
| Kit workspace | No command target in the pinned crates tree. | Add craft-ext with scaffold, bounded lowering, harness invocation, private project custody and local export. |
| ext-core | plugins-craft-extensions/crates/ext-core/src/id.rs:31–36,44–75 covers syntax and reserved prefixes. manifest.rs:16–20,153–165,205–236 requires plugin.wasm for existing Plugin manifests. | Reuse ID checks. Define and validate the Glow1 declaration and schema for the CLI and host. Distinguish the closed recipe format. The existing manifest version has a different meaning from the Strength schema. |
| ext-store | plugins-craft-extensions/crates/ext-store/src/unpack.rs:86–95,115–173 validates bounded archive members, including inflation hashes from the archive's own manifest. store.rs:141–162,176–202 stages installs and tracks enablement. | Reuse bounded reading where applicable for Inspect and immutable Off import. Keep author custody project-local and approval in the editor. A member hash proves integrity against the manifest, while whole-byte identity comes from Test. |

## Author CLI and output

Build, Test and Pack run at the generated project root. New creates a root at the caller's directory.
Inspect needs only an artifact path. Success exits zero. Each printed line ends in LF (one byte).
Placeholders are shown in angle brackets. Success path lines are bare absolute native paths, each
round-trippable as one line. Refuse an unrepresentable path before publication. Build is silent.
The kit owns the exact schema ID value and its wire encoding. Use the generated ID without embedded whitespace.

| Invocation | Operation and exact successful stdout | Refuse |
|---|---|---|
| `craft-ext new glow --id <owned-id>` | Generate Craft.toml with ID, initial version and SDK pin and no colour key, src/lib.rs and pinned reference harness. Require an owned namespace as the author's local precondition. Publish complete root; print `<project root>`. | Missing, invalid or reserved ID, unavailable or occupied destination, missing template or pin, path or write failure. Leave existing projects in place. |
| `craft-ext build` | Consistently capture Craft.toml, src/lib.rs and required generated inputs against the pin. Check the entire source without evaluation. Lower the fixed recipe and seal a new untested candidate. Zero stdout lines (count). **D1 pending countersign** retain the exact capture and tool pin with those sealed bytes for Test. | Missing or inconsistent input/pin, unknown registration, schema, finish, operation or grammar, dynamic code, wrong wiring or literal, bound, seal or commit failure. |
| `craft-ext test --expect glow-a` | Hold staged bytes and check against the Build identity. Hash the whole package, validate its actual declaration/schema and compare pinned independent pre-finish words. Commit that object and pair before printing `<digest> <schema-id>`. **D1 pending countersign** bind the same verified Build capture and pin into the tested snapshot at commit. **D4 pending countersign** output the line for the author to retain and paste manually. | Missing, replaced, invalid or ambiguous staged object, unsupported expectation, wrong pin/schema/recipe, missing independent golden or harness, comparison or commit failure. |
| `craft-ext pack` | Verify committed A, its digest and schema. **D1 pending countersign** recheck and re-lower its frozen capture, require exact replay equality, copy A into a private destination temp file, verify and publish atomically. Print `<artifact>` after publication. | Missing, untested, ambiguous or damaged snapshot, pair mismatch, bad destination or failed copy/publication. **D1 pending countersign** unavailable/invalid frozen input or pin, failed replay or any byte difference. |
| `craft-ext inspect <artifact>` | Read one bounded immutable byte sequence. Validate and hash those bytes. Print the actual declaration and generated finish subset in four lines (count). | Missing, unreadable, ambiguous or malformed input, cap or integrity failure, unsupported schema, pin, recipe, operation or finish. |

Test stdout is 64 lowercase hex digits of SHA-256 over the packaged bytes (count), one ASCII space,
the exact schema ID and LF. Length is 66 + encoded schema length bytes (arithmetic). Test compares the
inclusive cutoff, fixed full and half cases and zero strength against the independent fixed-partition
golden owed under FP1. CP1's reference uses 145 full and 73 half terms per axis (arithmetic per RV).
Progress and diagnostics go to stderr. A partial committed line after an output interruption is lost
output. Match accepts one complete pair, with its single output LF treated as framing.

Exact Inspect stdout for the reference package follows E01:100–127 and retains r5c:246.

```text
UNBOUND — Open this package Off in Plug-ins for review. Use your successful test line.
ID <id> · version <version> · entry glow · digest <digest> · SDK pin <sdk-pin>
Schema <schema-id> · Strength f32 = 1 [0,1] · threshold 0.8 white · fixed sigma 24 px · cropped Halo
Recipe finish: exact, EC255, PC255 · Current source only · no extra grants · no guest calls
```

Use the actual ordered finish subset joined with comma and space. Target, bound finish and bound cost
remain pending at Inspect. Keep operation versions, signal, gain, crop, border, access and cost in Details.
An exact-only package may validate statically. Stop the three-editor reference walk while Off if any
of the three required finishes is absent. Inspect reads independently of the project slot. Its actual pair
provides no independent expectation.

Refusal before output exits nonzero with empty stdout. Begin stderr with `BLOCKED — <reason>. <repair>.`
and add source location on a subsequent line for grammar errors. Reference failures:

```text
BLOCKED — Artifact is missing. Check the printed path and inspect the existing file.
BLOCKED — Artifact is invalid. Choose an intact package and inspect it again.
BLOCKED — Expected bright threshold 0.8. Build and test the intended recipe.
```

## Closed Glow1 grammar

Read the bounded raw library in its required item order through EOF, before cfg selection, expansion or
execution. Accept ordinary whitespace and ordinary non-doc comments between tokens and preserve token
boundaries. Require the exact declaration, field, attribute, ordered statements, wiring, registration,
literal spellings and Ok wrapper. The positive fixture comes from
plugins-home/docs/system/plan/design/D04-contract-r5c-candidate.md:214–226.
**D3 pending countersign** for these names and the fixture's named SDK surface.

- Six prelude exports (count) `Inputs`, `Image`, `Result`, `Px`, `white`, `Halo`.
- Five derived names (count) `param`, `bright`, `blur`, `light`, `plugin!`.
  `Inputs` is the derive with helper `param`. The macro uses the public crate-root spelling `craft_plugin::plugin!`.
  The SDK count is 6 + 5 = 11 (arithmetic). Rust supplies `Ok` and the registration grammar supplies `effect`.

```rust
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
```

**D2 pending countersign.** Image is a compile-only witness of the graph meaning in r5c G1 (S:32).
The CLI maps Image expressions to recipe nodes. The facade holds no pixels and the body never runs.
The positive source is 13 LF lines and 343 bytes (counts). SDK r2 gives 9 supplied lines and 4 editable
lines (count and subtraction). All source closure checks stay independent of Rust type checking.

Generate a single current source and output, `bright@1`, `blur@1`, `light@1` in fixed wiring,
crop `Halo`, strength finite binary32 in [0,1] default 1, stored sigma 24 px and threshold binary32
0x3f4ccccd. The reference declares exact, EC255, PC255. A legal subset is nonempty, unique and in that
order. Sealed validation checks bounds and framing first, then shape and identity, every present
operation header in order, operand structure and exact values. No aliases, fallbacks, additional
ports, operations, assets or callbacks. The editor validates independently before access.
Truncation fails before a present blur@0. With framing sound, blur@0 fails before threshold .9,
even at zero strength. Only after fixing preceding errors can the .8 diagnostic be reached.

Grammar negatives from SDK r2 and RV exercise Err(loop {}), a branch, Ok(source), constant strength
or multiplied strength, .9, shadowed/qualified white, cfg-disabled registration and extra items.
Append a cfg-disabled extra item after valid registration as the EOF control. Rust could erase it.
Require a source diagnostic before staging. **D1 pending countersign** require the same grammar
refusal in replay if the input reaches the parser, even when custody would ordinarily refuse first.

## Custody and frozen-source Pack

Serialize accepted operations across processes on the canonical project. Keep private kit state
separate from live source, export and the editor store. Keep one current sealed package and one
atomically committed state record that binds its identity and eligibility. Write immutable objects
through private staging. Consume the same bounded bytes used for verification. The design assumes
a trusted local kit and record. A read-only file bit cannot establish that custody.

- Accepted Build durably retires the preceding candidate and eligibility before work. The newly
  sealed object starts untested. Accepted Test durably retires eligibility but preserves candidate
  digest and schema to compare with the exact bytes it holds. Test commits eligibility only after
  validation and harness success, then prints the pair. Swapping staged A for valid Y before Test
  fails against A's Build record. A Test that simply hashes its current input would bless Y.
- **D1 pending countersign.** Associate the exact bounded Build source, manifest, generated lowering
  inputs and tool/SDK pin with the sealed candidate. Test freezes the verified capture with A in the
  same commit as eligibility. Test takes its replay input identity from Build's capture. Later live
  edits made before or after Test cannot become A's input.
- **D1 pending countersign.** Each Pack holds the tested record and immutable object under project
  exclusion through output. Verify A's digest, exact schema, sealed declaration and capture integrity.
  Recheck the complete frozen source grammar under the recorded pin, without evaluation. Re-lower the
  fixed expression in private scratch. Compare the complete replayed declaration and require exact
  full-package byte equality with A under the same pinned encoding. A valid declaration with different
  container bytes refuses. Publish only a verified copy of committed A. Missing frozen inputs or a
  missing pin refuse even when A remains eligible and its line survives. Pack never consults live source.
- Argument rejection or interruption before durable acceptance leaves prior state alone. Interruption
  after acceptance of Build or before Test commits cannot revive a prior pass. If transition durability
  is uncertain, refuse until the record is unambiguous. Recover committed state only. Pack failure keeps
  an intact passing record. Stage the verified copy in the destination directory and hold exclusion
  through atomic publication and success output. A crash between publication and output can leave a
  whole artifact. A prior export can still be reviewed with its own independent line.

Recover historical A only with intact verified A bytes and the independent original full digest and
schema. An editor recovery route can supply its preserved separately entered line and immutable copy
if one exists. Never infer the expected pair from actual values or retest the retained slot. The minimal
CLI has no historical selector. An exact recovery claim needs both original fields.

**D1 pending countersign.** For a missing or damaged export, repack only if the known original pair
selects the exact currently eligible A under exclusion and the complete frozen replay succeeds. If the
capture or pin is lost, use an intact independently verified copy if available. Otherwise restore intended
source and pins and make a newly built and tested candidate under exclusive control. Keep its own line
and repeat pack, inspect and Off review. A fresh candidate only proves exact recovery if independently
compared to both original values. If intended source or pins are unavailable, stop the rebuild.
Carry the same recovery guard to the guide's Step 2 and SDK “Inspect and Try”.

## Off review, approval and Try

**D4 pending countersign.** Copy the complete intended passing line before Pack. Preserve it separately
from the artifact and paste it into **Successful test result** in each editor. The CLI's only transfer
of the expectation is terminal output for manual paste. The editor starts with empty input, uses no
project or receipt lookup and derives no expectation from recency. There is no automatic Match or
“Open this tested build” handoff. No additional author code, permission, guest call or CLI verb.
PK-OPEN-TESTED-COMPARE counts 27 tasks to preview and 30 through Cancel across all three for manual paste.
The evaluated handoff and lookup hits count 23 and 26. The difference is four tasks (arithmetic).
Earlier-pass lookup can admit Y, latest-pass lookup loses a deliberately chosen A, and the evaluated
handoff cannot report a swapped export. Its delivery is also unverified at the assigned pins.

Compare both fields against the same immutable Off import. Missing or malformed input and mismatch
withhold Enable, including direct and development activation. For mismatch show **Mismatch. Check the
tested package and test result.** Positive status is **Match. Still Off.** Require all three finishes,
native target selection, explicit Enable here and the registered, policy-approved return on the offer.
Preserve the editor's native prerequisites, G/P0, freeze, reservation, checks and guarded Try.
Match grants no access. Approval stays local to the verified digest in each editor.

Serialize authority with input edit, import replacement and selection changes. Bind the successful
comparison to the editor, immutable import instance, actual pair and current input generation. Recheck
at the grant point. Identical reimport or an edit followed by restoring the original text retires queued
Enable. The already copied A is unaffected by replacement of its external path. A new import opens
Off with empty input. Revocation before presentation retires Try. Pending Cancel leaves no preview or
history. After acceptance, dismissal clears the view and preserves the settled outcome.

## Deciding fixtures and open issues

Inferred tests for bucket A. L-003, L-046 and owner gate L-049 remain open
(plugins-home/docs/system/plan/design/LIMITS.md at 62a1238:57,113,116). No case grade changes.

| Fixture | Required observation | Fault it exposes |
|---|---|---|
| D1 pending countersign. Damage the export, add a forbidden branch to live source and retain intact eligible A. Then remove its frozen source or invalidate the tool pin. | First replay frozen A and publish original bytes. On loss or divergence refuse with no path. Separately inject a replay with matching declaration and different package bytes. Refuse it too. | Live-source rebuild, sealed-only copy or comparison of normalized settings. |
| Start Pack using a project alias while Build uses the canonical path. Kill Build after acceptance but before sealing, and kill Test after acceptance but before commit. Include a kill before acceptance. | Pack publishes whole A before the competing operation or refuses from the new state. After a retired state no pack through leftover files. Before acceptance prior A remains eligible. | Alias-dependent locking, stale eligibility or newest-filename recovery. |
| Replace staged A with valid Y before Test. Interrupt a successful Test print after the last digest digit. | Staged substitution refuses. The interrupted output is never proof. Only the original independent pair can recover historical A. | Test blesses replacement bytes or fills in missing schema from Inspect. |
| D4 pending countersign. First give valid Y its own passing result, then build, test and pack intended A. Use A's line through a swap to Y before EC Inspect, after FC Inspect and before PC picker copy. | Y has same logical fields and valid entries but a different full hash. All negative paths remain Off before Enable with zero grants, target work, handoffs or Undo (counts). The comparison receives A's complete pair only. | Any-pass lookup, equality by metadata or reading both fields from Y. |
| D4 pending countersign. Hold an older exported A and its line, then successfully test A2. Deliberately choose the older A. | A matches while Off. A2 doesn't overwrite the independently supplied choice. | Latest-pass lookup or an implicit canonical project slot. |
| Queue Enable after Match, then reimport identical A or edit and restore the line. Also paste correct digest/wrong well-formed schema and try concatenated lines. | Old Enable grants nothing. Wrong schema mismatches and multiple lines are malformed. Review the current import and issue a fresh Enable. | Comparison keyed only by ID, version, digest or text at enqueue. |
| Positive A with complete finish list. Select a qualified native target, explicitly Enable and Try. Cancel or revoke paused before presentation. | Qualified A presents once (count). Losing Try gives zero handoffs and no Undo or history effects. | Identity output substitutes for failure, or a late result settles after cancellation or revoke. |

For the same-summary swap, use a real permitted alternative representation with equal logical member
bytes and metadata, a different full digest and its own static validation and successful control.
Try direct activation, normal review and development. No EC pre-padding raster read, FC original
lookup/decode on either arm or PC target/profile/pixel read on refusal. If the format yields no valid
twin, leave installed twin credit blocked. Comparator injection supplies separate evidence.
A .9 build tests G1 separately. With opaque neutral .85 at gain 1, the .8 recipe blooms to about 1.70
versus .85 per RGB channel in the interior (arithmetic). It cannot substitute for the same-summary swap.

## Input verification

Recomputed using the exact local inputs. Cache and Git copies of r5c, E01 and VB2 agree at 62a1238.
V11's current signed vote record and its earlier Astra packet are separate files. The cases.tsv
manifest digest agrees. IDs loaded as a set, 300 unique, AE/PR/PC 100 each (counts).
Packet references resolve to their named w5 finals. Case and vote evidence earns no runtime credit.

| Input | SHA-256 |
|---|---|
| .projectash/design-worker-1215.md | 335546c4730634d9ef5570a7f9945d772928069b627fc29673681c2f59e0b3d0 |
| pk/PACKETS.md | 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445 |
| cur/cases.tsv | 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23 |
| cur/D04-contract-r5c-candidate.md | e461c227e64b79f4b0228fbd3ee6253e984f3f212b08ff64746e656f57be5e77 |
| cur/E01-r5c-walkthrough-erratum.md | daa9f3c162b51ecb3f872c51e17b44657142f4383c9088f769e6542ae41d00cd |
| cur/VB2-vote-batch-2.md | 8d24bfd31c0f6735a5503ce1d6664771f270a8fe0dc41d41cfcdd5b6dad3d124 |
| PK-KIT-CLI-DESIGN final | 2a10d60ec47ba0bc697d59b8d643e9142a973b4f82fda7e746cc70a4a2ecc494 |
| RV-PK-KIT-CLI-DESIGN final | a58db1c20d08eeb5a99c07713403b78d68c0436161306b213a9aaf560dcc8f89 |
| PK-OPEN-TESTED-COMPARE final | ab77456482e9d4c657d5c8aad037bc415ecd71ace2ca3dbdde2dd2eb76dbdb93 |
| PK-KIT-SDK-PRELUDE-DESIGN-r2 final | 83185e00b958253480b24419f4304caef09d56245556a1723e0cd8e1489f47fc |
| V10-base-contract-vote.md at 62a1238 | c8f8989032b019f6014f249327dc46ae46dcd3518574f481dd4ca247ac03cfb2 |
| V11-e01-erratum-vote.md at 62a1238 | 836adb80e2398b016c9fe7adeb598e17139c45132661c4cefadd1fb80a734629 |
| V11-ASTRA final | 5ddbea55b4e449399e3e4cbd48c0172967fb2c9007f93416570f8349743442f5 |
| VB1 vote batch at f14a336 | 4c2790d6d32f8426ea32e6002cfb3f5a0ae77447eeb485824d32160d437c26e6 |
| VB1 Astra vote at f14a336 | ebb78c5eb5dcfe18952d818e3c06921935e0886c2f39199e4d19df1bb305dba7 |
| FP1-first-working-path-r3.md | c6513e29f6748a27cf38ebf62f45cdc5a3d972c52d899cad3324b64dc48058d0 |
| CP1-copy-map-and-gate-r3.md | 2b9a58b8384f88396ece9d4c1cb5167a7f09c709db61e53553eececbf9b1b7ba |

## Vote and verification sheet

| Owner and scope | Decision in r2 | Deciding evidence still owed |
|---|---|---|
| Leads and kit · D1 pending countersign | Frozen replay, exact byte equality, verified copy of tested A. The sealed-only option is removed. | Instrument Pack, alter only live source, remove frozen input and inject different replay bytes. Check refusal precedes publication and verify durable recovery at each state boundary. |
| Leads and SDK · D2 pending countersign | Compile-only Image expresses the graph reading of r5c. | Check an external dependent against public SDK paths. Run the same source through closed lowering and installed host declaration validation. |
| Leads and SDK · D3 pending countersign | Ratify the 11 names (count) and preserve the literal source. | Positive scaffolding and grammar negatives through the built CLI, including trailing cfg-disabled item. |
| Leads, owner and editor adapters · D4 pending countersign | Manual paste only as a design default. Automated lookup and explicit handoff are excluded. | Owner decision remains available. Check real valid Y versus intended A and older chosen A after A2 across all three pinned routes. |
| Kit and editor/guide owners · signed E01 | Keep one tested project slot, independent pair and Off Match plus separate local Enable. | Installed recovery and direct/queued guard trials, then a qualified private picture and native refusal trials after owner clearance. Integrator carries VB2-dependent guide changes to GUIDE-r8 after AU8. |
