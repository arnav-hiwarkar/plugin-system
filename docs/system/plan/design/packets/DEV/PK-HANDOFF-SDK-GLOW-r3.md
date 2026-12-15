# PK-HANDOFF-SDK-GLOW · SDK prelude and Glow host implementation handoff

15 December 2026 · PK-HANDOFF-SDK-GLOW · GPT-6.2 Sol Medium · Mac · first private picture, bucket A.
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · kit 7c9c70be34e13d9c14508b7bc746feee00eecd9f.
source reading and arithmetic only; nothing built or run. Digests below identify the inputs. Counts and byte
arithmetic are labeled. Operation versions, bit words, dimensions and dispatch limits are contract values.

| Input | SHA-256 (prefix where abbreviated) |
|---|---|
| Worker brief and PACKETS | `335546c4730634d9`, `0407f4e1315b6408` |
| VB2 at f383f19, signed row 2 and D2–D3, plus D1 for Pack | `a908d0dcc1f6d2d8` |
| VB2 at observed plugins-home HEAD aae216a, D3 correction | `d491510046a5bee04` |
| r5c, including S:32 | `e461c227e64b79f4` |
| PK-KIT-SDK-PRELUDE-DESIGN-r2 and RV2 | `83185e00b9582534`, `bbb4504c4387691f` |
| PK-KIT-RECIPE and PK-KIT-RECIPE-r2, both w5 finals | `4beb2f9fc2deae167`, `707165d68e72a840` |
| CLI implementation reference under V3-1 | cur/PK-KIT-CLI-DESIGN-r2-final.md `73191a88be67c013` |
| RV2-PK-GLOW-ORACLE-SPEC and the r2 spec it reviews | `86108455edb5adf6`, `872fe083b02ed275` |
| Operating context at aae216a (RULES, STATUS, NEXT-WORK) | `24bdede6a85469f7`, `9e22593e1d34fb63`, `534be560210efe7c` |
| Operating context at 1ee6f19 (PARALLEL, QUALITY) and pinned kit AGENTS | `ff5f8b42c5dd1293`, `3ae52c303bfe6255`, `d0d23f5c966aba14` |

## Observed and signed

Only `ext-core` and `ext-store` exist under the pinned workspace's `crates/` (count two).
The workspace glob covers the proposed siblings. Core is pure validation. Its generic manifest accepts
unknown fields and requires `plugin.wasm` for plugins. Store handles archives and state, and its enabled
reader filters by app, kind and ID. It supplies neither exact-build Glow admission nor execution.
Use a strict Glow declaration boundary and reserve carrier integration for the format decision
(VB2 row 6). Sources: plugins-craft-extensions/Cargo.toml:1–15,
plugins-craft-extensions/crates/ext-core/src/lib.rs:1–21,
plugins-craft-extensions/crates/ext-core/src/manifest.rs:1–20,227–234,
plugins-craft-extensions/crates/ext-store/src/reader.rs:47–66.

D2 interprets Image expressions as node references in fixed lowering. D3 ratifies the names. The correction
records paper type-checking and still requires a real separate-crate build. Signed r5c governs A where the
recipe drafts differ. Use only threshold `0x3f4ccccd`, in-memory strength, the signed reservation charge
for the denominator, and first accepted present as success. Sources:
plugins-home/docs/system/plan/design/VB2-vote-batch-2.md:13–27,
plugins-home/docs/system/plan/design/D04-contract-r5c-candidate.md:26–31,68–78,87–91.

## SDK patch · kit SDK owner

The layout and internal Rust names below are implementation proposals. The following 11 author names (count)
are already signed. Put one manifest in each proposed sibling crate. The library `craft-plugin` is imported as
`craft_plugin` and depends on `craft-plugin-derive`. The proc macro has no reverse dependency.

| Names | Proposed file and exact interface |
|---|---|
| `Inputs`, `param` | `crates/craft-plugin-derive/src/lib.rs`: `#[proc_macro_derive(Inputs, attributes(param))]`, `pub fn derive_inputs(TokenStream) -> TokenStream`. Check the shown named Glow struct, helper and field. Emit the private local `Glow::__STRENGTH: (&'static str, f32, f32, f32)` with `("strength", 1.0, 0.0, 1.0)`. |
| `Image`, `Result`, `Px`, `white`, `Halo` | `crates/craft-plugin/src/recipe.rs`: `pub struct Image(core::convert::Infallible)`; `pub type Result<T> = core::result::Result<T, core::convert::Infallible>`; `pub struct Px(pub f32)`; `pub struct White(f32)`; `pub fn white(f32) -> White`; `pub enum Extent { Halo }`. Keep the defining module private. White and Extent are inferred types. |
| `bright`, `blur`, `light` | Inherent methods in `recipe.rs`: `bright(&self, White) -> Image`, `blur(&self, Px) -> Image`, `light(&self, Image, f32, Extent) -> Image`. An empty match on the private uninhabited field supplies each body. The host owns pixels and these method calls are never evaluated. |
| `plugin!` | `crates/craft-plugin/src/lib.rs`: `#[macro_export]` root macro for `(effect "glow" => $entry:ident;)`. Expand to anonymous constants checking local `Glow::__STRENGTH` and `fn($crate::prelude::Image, &Glow) -> $crate::prelude::Result<$crate::prelude::Image>` against local `$entry`. All SDK references in the expansion are public paths. CLI requires the literal entry `glow`. |

In `craft-plugin/src/lib.rs`, expose exactly six prelude exports (count) `Inputs`, `Image`, `Result`, `Px`,
`white` and `Halo` re-exported from `Extent::Halo`. The other five come through the derive helper, Image
methods and root macro. No public Image constructor. The signed fixture is r5c lines 214–226, including
the final LF. Verified 13 lines and 343 bytes (counts), SHA-256
`b54007423f80b67c81af820ddcd66c54400ce2bffa7a587f71a0a178bd32ca24`.
Definitions and macro rules follow SDK r2:49–125; signature checks are separate from CLI grammar checks.

## Validation and host patch · kit core, host and editor owners

Paths below are relative to plugins-craft-extensions. Rust signatures describe the proposed cross-crate
seams. Types that carry authority or checked state have private fields and no unchecked constructors.

| File | Public seam | Private implementation |
|---|---|---|
| `crates/ext-core/src/lib.rs`, `crates/ext-core/src/glow.rs` | Export `glow`. `validate_glow(declaration: &[u8], identity: &VerifiedBuildIdentity) -> Result<CheckedGlow, GlowValidationError>`. The caller verifies immutable whole artifact bytes against the expected digest where supplied, ties their bounded declaration to that read, and supplies the owned ID. Preserve framing-first refusal precedence when computing identity. Expose read-only access to checked identity, fixed entry and strength schema, and ordered finishes. | Reuse `ExtensionId::new` and namespace checks in `crates/ext-core/src/id.rs:31–75`. Check bounds/framing first, then shape/identity, then every operation header in order including extras, then closed structure/types, then values. Seal only `light@1(source, blur@1(bright@1(source,.8),24), strength,Halo)`. Verify literal names and versions before wiring or operand values. |
| New `crates/craft-glow-host/Cargo.toml` and `src/lib.rs` | `load_glow(input: VerifiedGlowBytes<'_>) -> Result<LoadedGlow, GlowValidationError>` reruns the core checks on the host's immutable input at load. `admit_glow(glow: &LoadedGlow, binding: FrozenGlowBinding, offers: &GlowOffers) -> Result<AdmittedGlow, GlowRefusal>` consumes the frozen binding, independently expected production and selected return. `AdmittedGlow::evaluate(self, source: ProducedGlowSource<'_>) -> Result<CheckedGlowPreview, GlowRefusal>` consumes the reservation and validates source evidence and pixels. | Construct admission only after target/recipient eligibility and reservation. Keep raw constructors, allocator, kernel dispatch and staging private. The editor supplies the live guards and obtains actual production under them only after admission. |
| `crates/craft-glow-host/src/admit.rs` | Expose the need/limit/unit through `GlowRefusal`. Admitted capability carries the full binding and held reservation. | Count peak and atomic bytes, taps, conversions, scans, transfers, recipient work and deadline. Use checked arithmetic, lowest applicable offers and no half retry. Reserve before fetch/decode. Carry actual pitches, scratch, pinned upstream and retiring work through last release. |
| `crates/craft-glow-host/src/kernels.rs` | The checked executor is the entry. The three operations are private host operations. | Full parent, fixed partition and canonical RGBA32F. Even half reduces complete aligned 2×2 cells in row order with a .25 multiply per term before bright. Bright divides by positive A and uses inclusive Rec.709 luminance. Blur uses fixed sigma 24 stored px, 12 at half, ordered normalized taps, clear exterior, full denominator, raw X into Y. Check H/V coverage against signed Hmax/Vmax. Clamp only completed blur coverage; preserve RGB. Positive light does RGB = source + gain × spread and A = source A + (1 − source A) × spread A. Crop on the frozen grid. Use separately rounded binary32 primitives including exp, canonical checks and signed zero rules. At zero gain validate and admit first, bypass all four kernels, return exact full-grid source or validated half reduction, then check the result. |
| `crates/craft-glow-host/src/finish.rs` | `CheckedGlowPreview` represents immutable checked storage, layout, view/binding, finish and the destination-bound private lease. The adapter consumes it under the live presentation guard. | Validate every interior exactly once. Bind one declared and policy-approved return. FC exact retains the checked float plane. EC255 finishes once in registered associated encoded storage. PC255 checks locked alpha before store and on reload, preserves hidden bytes on native zero→zero and stores straight U8 scratch. Check stored words and the registered reload. Keep mutable scratch and the integer routes' pre-finish plane private. |

`VerifiedBuildIdentity`, `VerifiedGlowBytes`, the schema ID and the adapter's call into the loader are handoff
seams. Implement them against the approved carrier. A declaration slice and an unverified caller-supplied
digest cannot mint a loaded build. The accepted package declaration is the only execution input used for
operations. The CLI conformance harness needs a narrow test entry in `craft-glow-host/src/lib.rs` into that
same fixed executor with read-only pre-finish observations. Make it available to the shipped CLI harness
during ordinary Test, never solely under cfg(test). Restrict it to pinned fixture inputs and the harness.
Expose no new author flag or editor preview capability.

Editor owners supply frozen Try, current exact-build authority, profile, finish, production evidence and recipient.
Guard lookup, host submission, transfers, upload, deferred flush, actual read and present against current authority
and binding. Serialize actual present with invalidation. Only private leases cross waits. While pending, fence on
loss and report Revoked before Cancelled before Stale. Clear views, stop dependents, and drain readers/device work
with clear acknowledgement or teardown before reuse. No A placement, durable write, shared Glow result, guest
execution or extra grant. Sources: r5c:35–54,58–91; PK-KIT-RECIPE-r2:76–86,188–207.

## Patch order and executable acceptance

1. **SDK and CLI scaffold.** Kit SDK owner creates the facade, derive and external fixture. CLI owner wires
   `new` to the pinned crate and unchanged recipe. CLI owns whole raw source parsing through EOF before
   cfg/expansion, literal checks and lowering into sealed form. The facade itself does not establish closure.
2. **Pure validation and host executor.** Kit core and host owners can develop fixed checks and arithmetic
   in parallel with the SDK. Build and Pack share private grammar and lowering in
   `crates/craft-ext/src/lower.rs`. Route verified package bytes through `crates/ext-store/src/glow.rs`
   and pure validation through `crates/ext-core/src/glow.rs`. Editor load independently validates the
   immutable artifact. Integration waits on carrier and schema identity.
3. **Actual Test and replay.** For `test --expect glow-a`, `crates/craft-ext/src/test.rs` holds staged
   sealed bytes and checks identity, schema and recipe. `crates/craft-ext/src/harness.rs` drives the
   fixed craft-glow-host executor and compares pre-finish planes to independent QA data.
   Only a durable pass prints the digest and
   schema line. VB2 D1 requires `pack` to replay whole grammar and lowering on frozen verified inputs with
   the pinned tool and require equality with tested bytes before copying those committed bytes. Missing
   source, pin or divergent replay blocks Pack. No dependence on the current live source.
4. **Private Try qualification.** Editor owners connect the qualified native cuts, guarded recipient and render
   evidence to the kit, after L-049 and editor prerequisites. QA compares storage, actual reader and display
   cuts separately. A source type check or CLI golden pass supplies no installed credit.

Use the kit repo's integration test layout (plugins-craft-extensions/AGENTS.md:51).
The SDK compiler fixture has its own manifest under `crates/craft-plugin/tests/fixtures/dependent/`.
Give that manifest an empty `[workspace]`. Probe metadata separately to preserve the fixture hash.
Use `tests/it/main.rs` for the kit integration runner in each touched crate.
Keep expected oracle files in the independently pinned QA bundle and let `craft-ext` consume them as data.

| Gate and proposed test home | Pass | Fail witness |
|---|---|---|
| External compile, craft-plugin | Compile the unchanged, hash-checked recipe from a separate dependent crate with only `craft-plugin` as its SDK dependency. Strength tuple equals CLI metadata. | Build the same fixture against an isolated test facade variant whose registration expands to `$crate::recipe::Image`. It must fail for private module access. A positive compile failure or private-path success fails the gate. |
| Source closure, craft-ext | Check the fixture hash separately. Build accepts the exact fixture and variants with ordinary whitespace and non-doc comments preserving token boundaries. `Err(loop {})`, branching, `Ok(source)`, arithmetic on the slot, .9, shadowed/qualified white, cfg-suppressed registration, appended closure and cfg-suppressed appended item all fail before any evaluation or staging. | Any listed forbidden mutation stages a candidate or lacks a source diagnostic. Test source replay applies the same closure in Pack after custody permits it. |
| Static closure, ext-core and craft-glow-host | Round-trip legal A. Rehash a framed mutation and verify truncation fails before `blur@0`; framed `blur@0` beats bad threshold even at zero gain. Unknown `smear@1` fails by name. Wrong wiring fails before values. Otherwise legal .9 fails with “Expected bright threshold 0.8.” Check finishes and exact input schema. | Any mutation reaches approval, target lookup, decode or dispatch. Trace zero calls to each on refusal. |
| Admission, craft-glow-host | FC UHD even half dense subtotal is 232,243,496 B (signed arithmetic before extras). With other offers ample and extras covered, 232,243,495 B refuses before fetch. A wrong producer or indexed occurrence fails even with the correct PTS and dimensions. Gain zero still refuses nonblack canonical clear. | Fetch on a short offer, substitute same-PTS pixels, or return zero-gain identity before source validation. |
| **Kit validates the recipe; independent Glow oracle agrees**, craft-ext plus QA | K10c validates the held sealed A and compares complete pre-finish planes for ZF/ZH/CH/T/IF/IF-R/IF-G/IH/W/S at 0 ULP. QA owns separate generator, roots and comparator checks. Distinguish inclusive cutoff, full/half, zero, chromatic luminance, raw-axis handling and Halo coverage. Opaque white interior gives blur RGB `3f800002`, final RGB `40000001`, alpha `3f800000` (oracle words). First-row-only white gives alpha `39421e96` at (80,72). | Missing oracle/observation, one-bit change, wrong grid, missing/duplicate/reordered record, mean/max luminance, premature H clamp (`39421e94`), or a different package denies eligibility and pass line. Expected data never comes from kit output. |
| Native finish and recipient, host plus editor owners | EC opaque encoded .4995 rounds to code 127, stored word `0x3efeff00`; next encoded .499 threshold rejects. Compare native bits first and compare registered decode at the actual first reader at 0 ULP. Exact FC uses checked float storage. PC hidden red `(200,0,0,0)` survives native zero→zero with canonical clear on actual read; locked 0→.001 refuses before store. | EC direct division yields `0x3efefeff` and fails despite passing the .499 threshold. PC lost hidden red or substituted pre-finish storage fails. Only qualified U8 display uses ≤1 code, with exact geometry. |
| Publication and custody, adapter and craft-ext | Pausing after checked read or enqueue then invalidating before present yields zero presents. Present first settles once; later loss clears. Combine revocation, cancellation and staleness to check precedence. Pack an eligible A after editing live source; replay frozen A and publish the tested bytes. | Any losing Try presents, or Pack succeeds after frozen inputs disappear or replay bytes differ. |

Oracle sources: PK-GLOW-ORACLE-SPEC-r2:113–194,196–209 and RV2-PK-GLOW-ORACLE-SPEC:12–19.
Reservation, white-strip and lifetime sources: r5c:68–100. K11 strict-twin credit remains subject to its
separate fixture admission and provenance holds. VB3 V3-4 permits limited cross-version refusal and exact R0
recovery only after ordinary admission, unchanged schema, exact rebuild and verified custody.
Neither gives strict credit.

## Decision record and remaining gates

| Decision | Selected | Alternative considered in source | Deciding evidence still owed |
|---|---|---|---|
| D2–D3 | Signed compile-only facade, six exports and five derived names | Runtime node handles | External compiler pass and private-path rejection, then installed slider and graph path |
| G1 and D1 | Whole raw grammar, sealed validation, frozen replay at Pack | Sealed-only Pack | Test and Pack byte observations with independent QA words and custody interruptions |
| A executor and return | Fixed versioned host CPU operations, immutable checked return, guarded private Try | Native effect substitution or guest execution | Independent roots, pinned route mappings, actual recipient, native authority and reservation checks |

Under VB3 V3-3 draft only option 3, a private qualification annex. Ordinary acceptance stays unchanged.
Strict twin qualification remains held. Do not start options 1 or 2 without a normative vote.
Leads settle the Glow1 carrier and schema ID encoding with kit. Kit supplies concrete pins and consumes
independent QA roots. Under VB3 V3-2 independent QA owns the D28-O1 generator and data, freezes the roots
and arranges independent recomputation. Kit witnesses sealed execution. Adapter owners separately witness
native storage and actual first readers and qualify transfer and display. L-049 owner clearance precedes
implementation and installed trials.
File and internal API names remain proposals. No installed credit.

---
r2 · PK-HANDOFF-EDITS-APPLY · 15 December 2026 · GPT-6.3 Astra Medium.
Original attribution above. Inputs and exact change locations are in the sibling packet final.
Base and review under w5/<packet>/<packet>-final.md, SHA-256 prefixes below.
PK-HANDOFF-SDK-GLOW b9da4a817674eee6 · RV-PK-HANDOFF-SDK-GLOW 65cb4db941e8bdac.
cur/VB2-a908d0dcc1f6d2d8.md a908d0dcc1f6d2d8 · cur/VB3-vote-batch-3.md a6e8f7376e9f3558.

r3 · PK-HANDOFF-EDITS-APPLY-r2 · 15 December 2026 · GPT-6.3 Astra Medium.
See the sibling r3 packet final for inputs and changes. The r2 footer refers to the original packet.
