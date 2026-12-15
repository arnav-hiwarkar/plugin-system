# DEV-KIT-SLICE · 15 December 2026 · A, first private Glow
## Verdict
[I] Start with the external SDK consumer. Add pure Core rules independently. Neither needs a product decision.
[O] I:53, K:228–231 and S:144–145 put clearance first. D:36 and U:67–82 scope O2 to installed work.
[I] Treat technical readiness and authority separately. This design gives no permission or implementation credit.
[I] Stop before accepting serialized bytes. Ordinary carrier and schema approval first matter there.
[P] Kit SDK and Core owners write the failing controls below. Leads scope the handoff. QA owns expected words.

[O] observed with locators, [I] inferred, [P] proposed. Input key below. Design only.

## Q1 · Smallest slice
[O] I:53–61,97–105 and S:67,73–79,90–97 list SDK, Core, Read, pure arithmetic and integrated load.
[I] The smallest independent red test needs SDK alone. The smallest pair covering author and declaration is
SDK + the format-independent part of Core. G03 is separate. No installed editor, strict twin, #75 or oracle
is a technical prerequisite (I:58–61,66–68,97,108,208–218). No guest or craft-ext is needed.
[P] End SDK at external type checking, privacy and a separate strength probe. End Core at pure validation of
bounded, untrusted records. Use an internal test frame with declared spans and actual lengths, never a public
wire format. Keep unknown names, versions, extra records and raw operand tags representable until checked.
[P] In crates/ext-core/src/glow.rs, truncate the last operand while retaining blur@0 and .9. Repair only
the span, then only the version, then the threshold. Expect framing → unsupported blur@0 →
“Expected bright threshold 0.8.” → success. Insert wrong wiring before repairing .9 and require structure
to win. Repeat with gain zero, with no lookup, grant, decode or dispatch. A value-first validator loses.
[O] D:26–31, S:67,119 and C:125–132 require bounds before allocation, complete framing, shape/identity,
all headers in order, structure/types, then values. A has one current input/output, glow, bright@1 at
0x3f4ccccd, blur@1 at 24 px, light@1 on source and spread with strength and Halo. Finishes form a
nonempty ordered unique subset of exact, EC255, PC255. Reference A includes all three.
[I] A typed happy-path struct alone cannot test truncation. Real byte truncation, rehash and checked identity
remain owed at Read. S:67,73–76 needs a verified whole object. Never mint that authority from mock data.
[P] Next, New and raw grammar need template, pin and lowering. Pure Host needs Core. Read needs an approved
carrier, bounded declaration encoding and schema ID. Do not choose those by accident in a fixture.

## Q2 · Independent dependent-crate test
[P] Under crates/ add craft-plugin/{Cargo.toml,src/lib.rs,src/recipe.rs,tests/it/main.rs} and
craft-plugin-derive/{Cargo.toml,src/lib.rs}. In the latter set [lib] proc-macro = true. In the former use
`craft-plugin-derive = { path = "../craft-plugin-derive" }` under [dependencies]. No reverse edge.
[P] In craft-plugin/tests/fixtures/dependent/Cargo.toml use this standalone library manifest (S:109–117).
```toml
[package]
name = "glow-dependent"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
craft-plugin = { path = "../../.." }

[workspace]
```
[O] D:214–226 directly extracted, LF preserved. Recount 13 lines, 343 bytes, SHA-256
`b54007423f80b67c81af820ddcd66c54400ce2bffa7a587f71a0a178bd32ca24`.
[P] Save exactly this in craft-plugin/tests/fixtures/dependent/src/lib.rs with one final LF, no fences or BOM.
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
[P] First add empty library targets and a runner. Assert raw size, LF count and full SHA before either check.
Reuse sha2 0.11.1 for the runner only (crates/ext-store/Cargo.toml:18). No extra fixture dependency.
[P] From tests/it/main.rs use std::process::Command with env!("CARGO"), check --offline --lib --color never
--manifest-path <dependent/Cargo.toml> and a fresh target directory per case. Use isolated copies preserving
the root workspace metadata, both crate paths and fixture layout. No compile-fail dependency or guest call.
[P] Positive requires exit 0 on the unmodified SDK. Missing prelude Result exposes Rust's two-argument
Result. An SDK-local invocation can also conceal a private path unusable by this consumer.
[O] P:80–125,141–152 and S:48–58 specify private mod recipe, public prelude {Inputs, Image, Result, Px,
white, Halo}, inferred White and Extent, Image(Infallible) with private field, Result<T> over Infallible,
and borrowed bright(White), blur(Px), light(Image, f32, Extent), each returning Image. Px wraps public f32.
[P] Derive Inputs with attributes(param) on the exact Glow. Emit local Glow::__STRENGTH with type
(&'static str, f32, f32, f32). Root plugin! matches (effect "glow" => $entry:ident;) and checks two
anonymous const assignments, that tuple and $entry as fn($crate::prelude::Image, &Glow) ->
$crate::prelude::Result<$crate::prelude::Image>. Keep the value probe in a separate copy in the same
module as Glow. Expect ("strength", 1.0, 0.0, 1.0), inclusive and unitless. Compare CLI metadata later.
[P] Negative changes only the first parameter path in that expansion to $crate::recipe::Image in a fresh
facade copy. Assert one substitution, identical consumer bytes, nonzero exit and compiler E0603 naming
private module recipe at the registration. Fail on unrelated errors or success. A public recipe module
would let this mutant through. An unresolved dependency is never a privacy pass (S:117).
[I] Neither arm proves grammar closure. Err(loop {}) can type-check by divergence (P:167, C:134–138).

## Q3 · Kit reality at 7c9c70be34e1
[O] Paths below start at plugins-craft-extensions. Crate paths omit crates/. Absence uses recursive ls-tree
at the pin plus Cargo.toml:1–15, AGENTS.md:68–71 and Cargo.lock:54–70. Absent files have no source line.
|Kind|Path and finding|
|---|---|
|[O] Present|ext-core/src/id.rs:31–36,44–75 bounds and parses ExtensionId and checks reserved prefixes. Ownership remains the author's precondition (C:53).|
|[O] Semantic collision|ext-core/src/manifest.rs:20,43,227–234 requires plugin.wasm for Kind::Plugin. A sealed declaration cannot reuse it unchanged.|
|[O] Semantic collision|ext-store/src/unpack.rs:88–134,164 checks ZIP bounds, parses the legacy manifest and writes files. It cannot be the immutable Inspect reader.|
|[O] Semantic collision|ext-store/src/store.rs:141–163,176–202,236 installs by ID/version, rejects same version, enables listed apps and has a separate enable switch. Off import must bypass installation.|
|[O] Existing wiring|ext-core/src/lib.rs:3–21 and ext-store/src/lib.rs:8–16 exist. Neither declares glow. Both src/glow.rs files are absent.|
|[O] No path collision|Only ext-core and ext-store under crates/. No craft-ext binary or crate, craft-plugin, craft-plugin-derive, craft-glow-host or dependent fixture. Package names craft-ext-core and craft-ext-store are distinct (both Cargo.toml:1–3).|

[O] Cargo.toml:1–22 has resolver "3", members ["crates/*"], version 0.1.0, edition 2024, rust-version 1.90,
MIT OR Apache-2.0 and repository metadata. Rust unsafe_code forbid, Clippy dbg_macro and todo warn.
[P] Add sibling manifests without editing members. Inherit version, edition, license, rust-version and
repository with .workspace = true and [lints] workspace = true as in ext-core/Cargo.toml:4–11. Update
Cargo.lock with member additions. Keep one tests/it/main.rs per crate (AGENTS.md:51,71–77). The nested
consumer has its own empty workspace and explicit edition. Keep Core pure and wasm-safe (ext-core/src/lib.rs:3–12).

## Q4 · Kit order through Pack
[I] Status describes dependencies once development is authorized. [P] Write the indicated failure first.
|Unit|[I] Technical status and prerequisite|[P] First acceptance test with [O] basis|
|---|---|---|
|SDK|startable now|External intact consumer succeeds, private expansion alone fails E0603 (Q2, I:98, S:117).|
|Core rules|startable now|Q1 precedence ladder rejects before access even at zero. Legal A passes (I:99, D:30–31).|
|Read and seal|blocked on ordinary Glow1 carrier and schema approval after Core|Round-trip A unchanged, reject corrupt frame and separate valid object under expected A identity. Hash the held whole file (I:100, K:27, S:73–76).|
|New and Build grammar|startable after SDK + Core, with concrete SDK/template pin|New emits the exact scaffold once and preserves existing marker on retry. Allow token-preserving comments and whitespace. Append a cfg-disabled item and reject through EOF in both parsers before staging (I:101, K:165–169).|
|Artifact Build|startable after New/grammar + Read/seal|Accepted failing Build retires old eligibility. Good Build silently seals untested A with consistent inputs and tool/SDK pin. Pack still refuses (C:53–56,148–156).|
|Inspect|startable after Read|Outside the project after another pass, print A's four actual UNBOUND lines. Exact-only lists only exact and stops this walk Off. No mutation (C:66–79, K:177–179).|
|Host arithmetic|startable after Core, integrated load after Read|FC half needs 16×3840×2160 + 3×16×1920×1080 + 4×74 = 232,243,496 B. Offer 232,243,495 B plus ample extras and refuse before fetch. Reject nonblack clear at gain zero (D:69,74–75, CP:43–47, S:120).|
|Test|blocked on independent D28-O1 roots and recomputation after Build + Read + integrated Host|Swap a valid object before Test or flip one expected bit. No eligibility or line. Check every pre-finish word at 0 ULP. Only durable commit emits 64 lowercase package hash digits, space, schema ID, LF (I:104,205–211, O:163–179,207, K:108–117).|
|Pack|startable after Test|Damage export and branch live source. Replay frozen Build inputs and publish committed A only. Equal declaration but different bytes fails. Restore identical live inputs before each isolated frozen source/generated input/pin loss. Require no live read attempt, nonzero, empty stdout and unchanged export (I:105, R:13, K:157–161,174–176).|

[O] C:142–169, K:121–127 require canonical exclusion through output, verified atomic copy and no revival
after accepted Build/Test failure. Torn Test stdout supplies no Match. S:77–79,121 and O:70–71,207 require
the shipped executor for ZF/ZH/CH/T/IF/IF-R/IF-G/IH/W/S.
First-row white on clear 161² at (80,72) expects alpha 39421e96.
Early horizontal clamping gives 39421e94 (D:78). Native first-reader proof stays separate (B3:14).

## Q5 · Discrepancies and controlling readings
|[O] Compared evidence|[I] Effect or [P] resolution|
|---|---|
|I:53, K:228–231, S:144–145 say clearance precedes implementation. D:36, E:241, B3:27,49–50 and U:67–82 describe installed checks and measurement builds.|[I] Scope mismatch affects coding authority. [P] Leads explicitly separate ordinary kit development from O2 in the implementation brief. Preserve the installed hold.|
|I:99, S:67,119 describe byte validation, while S:73–76,97,141 and K:225 defer verified inputs and schema.|[I] Core semantics can start. A full sealed validator cannot be claimed from the model alone.|
|K:161,171,197–204 calls Y an earlier-tested twin even for staged swap. I:104,213–218 separates reserved and tested objects. O:209,223–240 forbids any Test attempt on reserved Y.|[P] Use a distinct ordinary admitted substitute for staged mismatch. Keep reserved Y out of Test. Label earlier-tested strict control Y′ and hold that claim. Version-only refusal and exact R0 need ordinary admission, unchanged schema, exact rebuild and custody (B3:15–16, H:22,43–56).|
|C:9–26, P:123–139,198–204,227–228 still discuss pending votes or options. B2:13–20, B3:13–17, K:11–14 resolve them.|[I] CLI r2 controls. Frozen Build capture committed at Test, full replay equality and committed copy only. Image is symbolic, eleven names ratified, manual paste default. K:157–161,174 strengthens C:217 against a fallback that tries invalid live source then refuses (R:11–13).|
|D:240–242,245,247–248,253 differ from E:50–141. All seven quoted originals match D. E:103,115,127 plus D:246 reproduce C:69–72 and K:144–147, SHA-256 prefix 8fc092c962507f4f.|[I] Apply E:24–46,154–157 before Pack and Enable, including development. Preserve D bytes. E:187–210 option 2 governs recovery under D1. Current-slot Pack alone cannot identify historical A (C:171–182, K:129–135).|
|P:200 and H:54–56 allow conditional byte comparison in earlier options. C:157–163, B3:13, I:205–207 require exact replay.|[I] Declaration-only replay is excluded. A replay copy with identical bytes still fails provenance.|
|Some I locators stop short. I:101 points at K:153–165 for New/Build but EOF is K:168. I:102 and I:104 cite K:33 and K:168–171 for Inspect and Test, with assertions elsewhere.|[P] Use K:165–169 for New/Build, K:170–173 for Test including torn output and K:177–179 for Inspect.|

[O] D:214–226, F:43–55, C:105–117, P:55–67 and K:74–86 hash identically. E:24–28 supplies walkthrough
changes only. B3:17, I:219–220 and K:194–195 agree on the generation refusal for otherwise eligible,
explicitly named installed requests only. [I] No other kit conflict found. No signed-text change needed.

## Q6 · Author burden
[I] No additional author name, edit, command, file to maintain or permission. One retained line is reused
once per editor. [O] D:208–231,260–261, F:21–30,57, C:53–57,99–102,186–201, E:24–46, K:212–213 specify
nine generated and four editable lines, six prelude exports plus param, bright, blur, light and plugin!,
generated Craft.toml and harness, new/build/test/pack/inspect. The author supplies an owned ID. Inspect,
import Off, paste, Match, verify finishes, select, Enable and Try remain explicit. Match grants nothing.

## Open before coding
[I] No missing technical decision for SDK or Core rules. Q5 row one is the only scope issue.
This assignment is design only. [P] Confirm the kit-only remit in the development dispatch.
Keep real bytes and QA gates at Q4.

## Inputs · [O] shasum -a 256 prefixes
[O] Supplied prefixes match. Cache paths use CACHE/w5/ID/ID-final.md unless specified.
|Key|ID or path|SHA-256 prefix|
|---|---|---|
|I / R|PK-IMPL-ORDER-r3 / RV3-PK-IMPL-ORDER (ready, R:6–14)|e0c4d407335a4e9f / 0e53cb94ff931adc|
|C / P|PK-KIT-CLI-DESIGN-r2 / PK-KIT-SDK-PRELUDE-DESIGN-r2|73191a88be67c013 / 83185e00b9582534|
|K / S|PK-HANDOFF-EDITS-APPLY-r2/PK-HANDOFF-{KIT-CLI,SDK-GLOW}-r3.md|540663296e082aa9 / a9a3585e73bbb984|
|O / H / U|PK-GLOW-ORACLE-SPEC-r2 / PK-GLOW1-FORMAT-OPTIONS-r2 / PK-OWNER-SHEET-CONSOLIDATED (B3:49)|872fe083b02ed275 / b66c662663cb16f5 / 660d72bcdff566c4|
|D / E|plugins-home@a11a5ee docs/system/plan/design/D04-contract-r5c-candidate.md / E01-r5c-walkthrough-erratum.md|e461c227e64b79f4 / daa9f3c162b51ecb|
|B2 / B3|same directory, VB2-vote-batch-2.md / VB3-vote-batch-3.md|d491510046a5bee0 / a6e8f7376e9f3558|
|F / CP|same directory, FP1-first-working-path-r3.md / CP1-copy-map-and-gate-r3.md|c6513e29f6748a27 / 2b9a58b8384f8839|
|B2 history|same path at 62a1238 (C:235,247), f383f19 (K:6,11, I:12). Only B2:20 correction added since f383f19.|8d24bfd31c0f6735 / a908d0dcc1f6d2d8|
