# PK-KIT-SDK-PRELUDE-DESIGN-r2 · Bucket A convergence

15 December 2026 · PK-KIT-SDK-PRELUDE-DESIGN-r2 · GPT-6.3 Astra Medium · Mac · design.
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · kit 7c9c70be34e13d9c14508b7bc746feee00eecd9f.
Recomputed SHA-256 below. source reading and arithmetic only; nothing built or run.

## Authority and observed inputs

Design references resolve under plugins-home/docs/system/plan/design. Packet IDs resolve to w5/ID/ID-final.md.
V09-first-path-vote.md:67–81 signs FP1 and CP1 r3. V10-base-contract-vote.md:36–43 signs D04 r5c for A only.
SDK r1 and RV mean the original SDK packet and its review. CLI and CLI RV mean the two CLI finals.
Dispatch prefixes match. Both review hashes identify observed copies. CLI RV:11 confirms the SDK RV prefix.
The rolling manifest changed since RV. Its cases.tsv entry still matches. A set gives 300 unique IDs,
100 each AE, PR and PC (counts). No case grade changes. Shared instructions use plugins-home@1ee6f19.

| Input | SHA-256 |
|---|---|
| design-worker-1215.md | 335546c4730634d9ef5570a7f9945d772928069b627fc29673681c2f59e0b3d0 |
| PACKETS.md | 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445 |
| cur.MANIFEST.sha256 at m1 | f7b5de0df34c88b538f6d45af9f42ff47e831e5d9ba3c3c5babc4d8893811489 |
| cur.MANIFEST.sha256 at final recheck (cases entry unchanged) | b9b15f3bc8b5b3c5ef4794e0e9b3292fbbb8f2e4346fb0d29952f63de9648bb0 |
| cases.tsv | 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23 |
| V09-first-path-vote.md | ebb9bb3a8b18cafc70f9fe181a61983590ad6ae38abb244865a5203b6d74a71a |
| V10-base-contract-vote.md | c8f8989032b019f6014f249327dc46ae46dcd3518574f481dd4ca247ac03cfb2 |
| D04-contract-r5c-candidate.md | e461c227e64b79f4b0228fbd3ee6253e984f3f212b08ff64746e656f57be5e77 |
| FP1-first-working-path-r3.md | c6513e29f6748a27cf38ebf62f45cdc5a3d972c52d899cad3324b64dc48058d0 |
| CP1-copy-map-and-gate-r3.md | 2b9a58b8384f88396ece9d4c1cb5167a7f09c709db61e53553eececbf9b1b7ba |
| PK-KIT-SDK-PRELUDE-DESIGN-final.md | b8abeec96ce9ebc31bf31cd16301980187a5926f1643e689f1412b962ac6e6d7 |
| PK-KIT-CLI-DESIGN-final.md | 2a10d60ec47ba0bc697d59b8d643e9142a973b4f82fda7e746cc70a4a2ecc494 |
| RV-PK-KIT-SDK-PRELUDE-DESIGN-final.md | 05c65387e435f9cdb03f79a91eb2ffadb9806a2bcf62e725fd8bcbf3a05cd94e |
| RV-PK-KIT-CLI-DESIGN-final.md | a58db1c20d08eeb5a99c07713403b78d68c0436161306b213a9aaf560dcc8f89 |
| PK-SDK-NAMES-CHECK-final.md | 0cb30b0eac55963a23f2b0bc270b955a8e908e3089ddc61dbfd050b808a85849 |
| RULES.md | 24bdede6a85469f76a1749141ecca3945f212f2f7e26ad844e15f18b416b14a9 |
| STATUS.md | 43adac9aab5519378dd43336bc29f4645240a1378602803e31f97d693407c55a |
| docs/NEXT-WORK.md | 534be560210efe7cb2f138cddf7a5732855c59fc7f29c9cf17d7f7649cba3e89 |
| AGENTS.md | 9444bf7374cbe9387a8c9d95ccb4885c61e634f6c6ffa8c2165953fcace9de87 |
| docs/system/plan/design/PARALLEL.md | ff5f8b42c5dd1293d9ca1e8d73a769f42cb730c9814053bdbc1bf20e6c4bf754 |
| docs/system/plan/design/QUALITY.md | 3ae52c303bfe625596635437e6753488ebfaf1b1c18ce639114b8b564995a6de |

## Changes against SDK r1

| r1 lines | r2 decision | Reason |
|---|---|---|
| 40–57,66–73 | Six public prelude exports. Declarative registration reaches only those public SDK paths. | A dependent crate cannot reach a private recipe module through $crate. |
| 47,75–78 | Compile-only Image with an impossible private field. CLI owns graph meaning. | No borrowed context, pointer, allocator or second graph builder. Both leads must clarify D04:27. |
| 81–95 | Unchanged signed text. Keep five derived count members pending. | No author edits or added permissions. |
| 108–118,154 | Whole source through EOF, eight RV cases plus CLI RV control. Use CLI final and option 2 now. | Option 1 needs separate approval. Sealed bytes cannot diagnose omitted source. |

## Signed positive fixture

D04:214–226 and r1:83–95. Count 13 LF lines, 343 bytes including final LF.
SHA-256 b54007423f80b67c81af820ddcd66c54400ce2bffa7a587f71a0a178bd32ca24.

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

## Proposed type surface

At the kit pin plugins-craft-extensions/Cargo.toml:1–9 admits sibling crates. Only ext-core and ext-store
exist under crates (count two). plugins-craft-extensions/crates/ext-core/src/manifest.rs:20,227–234
requires plugin.wasm for Plugin. Give sealed recipes their own format. Keep existing checks intact.

Generate a library using the pinned craft-plugin facade as craft_plugin. Its only SDK dependency here is
craft-plugin-derive, a proc-macro crate. No reverse dependency or store. The following is a design sketch.

```rust
mod recipe {
    pub struct Image(::core::convert::Infallible);
    pub type Result<T> = ::core::result::Result<T, ::core::convert::Infallible>;
    pub struct Px(pub f32);
    pub struct White(f32);
    pub fn white(value: f32) -> White { White(value) }
    pub enum Extent { Halo }
    impl Image {
        pub fn bright(&self, _: White) -> Image { match self.0 {} }
        pub fn blur(&self, _: Px) -> Image { match self.0 {} }
        pub fn light(&self, _: Image, _: f32, _: Extent) -> Image { match self.0 {} }
    }
}
pub mod prelude {
    pub use craft_plugin_derive::Inputs;
    pub use crate::recipe::{Image, Result, Px, white, Extent::Halo};
}
#[macro_export]
macro_rules! plugin {
    (effect "glow" => $entry:ident;) => {
        const _: (&'static str, f32, f32, f32) = Glow::__STRENGTH;
        const _: fn($crate::prelude::Image, &Glow) -> $crate::prelude::Result<$crate::prelude::Image> = $entry;
    };
}
```

White and Extent are public types inferred through values. Their defining module stays private.
All SDK references in the expansion use public prelude paths. Glow is an invocation-module item.
The captured entry names the local function. Both anonymous constants check types without calling it.
Use literal glow in the CLI grammar even though the macro accepts an identifier.

Define the derive via `#[proc_macro_derive(Inputs, attributes(param))]` on
`pub fn derive_inputs(input: proc_macro::TokenStream) -> proc_macro::TokenStream`.
Check exactly the shown named struct, helper and field. Emit this local item.

```rust
impl Glow {
    const __STRENGTH: (&'static str, f32, f32, f32) = ("strength", 1.0, 0.0, 1.0);
}
```

Compare key, default, inclusive min and max with CLI metadata in a separate conformance fixture.
The recipe alias shadows implicit Result. Qualify two-argument core results elsewhere.
D04:228–231,260–261 and PK-SDK-NAMES-CHECK:32–49 give six exports (count) and five **derived**
members pending lead ratification: **param**, **bright**, **light**, **blur**, **plugin!**.
Arithmetic 6 + 1 helper + 3 inherent methods + 1 root macro = 11. Rust supplies Ok. effect is syntax.
13 − 9 supplied = 4 editable lines. FP1:38–40 counts 3 + 11 + 2 + 1 + 2 = 19 concepts, 17 bundled.

## Clarification required from both leads before adopting the facade

plugins-home/docs/system/plan/design/D04-contract-r5c-candidate.md:27 says
“Image handles reference graph nodes.” The same line says
“`bright`, `blur` and `light` borrow their receivers, so `source` is reusable.”
Line 28 says “All image ports are same-grid associated Image.” and
“No node IDs, graph parser, extra ports, branches, assets or callbacks.”

Proposed clarification for A. Image expressions reference graph nodes in the CLI's fixed lowering.
Rust Image is solely a compile-time witness. It has no safe constructor or inhabited value.
The host implements the operations on associated images. No Rust recipe function runs.
If the first sentence requires actual Rust handles, this proposal needs amendment or an owned representation.

The private Infallible field makes every receiver impossible in safe Rust. Empty matches exhaust it.
Reachable white and Px just wrap f32. No panic, global context, allocation or host access is required.
In type checking, glow takes Image by value and borrows Glow. bright borrows source and returns Image by
value. blur borrows bright and returns a value consumed by light. light reborrows source, copies the f32
and takes Halo. Ok wraps the result. No receiver lifetime escapes. CLI maps source to the current port,
bright to its threshold branch, blur to that branch's spread and light to the original source plus spread.
No runtime construction, ID or float sentinel. Only syntax gives p.strength its symbolic meaning.

Future external library fixture with private recipe module must type-check. Substitute a private path in
the expansion to expose privacy failure. Remove Result to expose missing type arguments. Also try a
consuming bright and borrowed spread with an inhabited non-Copy test double to isolate move and argument
errors at D04:222 from unreachable-code diagnostics. Do not infer CLI closure from compiler success.

## Independent grammar replay on paper

CLI:50–63,83–92 and D04:27–31. In craft-ext consume the bounded raw library as the shown ordered
items through EOF before cfg processing, expansion or execution. Allow ordinary whitespace and ordinary
non-doc comments between tokens. Preserve token boundaries, punctuation, literal spellings and attributes.
Require the exact derive, helper, statements, expression tree and registration. No normalization of
expressions or ignored module items. Each row starts afresh. ORIGINAL means the signed tail expression.
Each refusal predicts nonzero exit, empty stdout, BLOCKED reason and repair on stderr then source location.
No candidate staged. Both Build options apply every check. Frozen Pack must also refuse any such input
if reached in replay, even if custody checks would normally fail first.

| RV:71–78 mutation | Why typing alone can miss it | First decisive source check |
|---|---|---|
| 1. Tail `Err(loop {})` | Divergence coerces to Infallible without producing it. | Reject Err instead of Ok. Never enter the loop. |
| 2. Tail `if p.strength == 0.0 { Ok(source) } else { ORIGINAL }` | Mutually exclusive arms can move or borrow source. | Reject if where Ok must start. |
| 3. Keep bright, return `Ok(source)` | Source is still available by value. | Reject absent light call inside Ok. |
| 4. Pass `p.strength * 1.0` | Product remains f32. | Reject star instead of comma after slot. |
| 5. Use `white(0.9)` | Both literals infer f32. | Reject literal. “Expected bright threshold 0.8.” |
| 6. Prepend `fn white(_: f32) -> craft_plugin::prelude::Image { loop {} }` and qualify original call as `craft_plugin::prelude::white(0.8)` | Local item shadows glob while qualified call retains correct type. | Reject fn before required use. Qualified call alone also fails bare white. |
| 7. Put `#[cfg(any())]` before plugin! | False cfg erases registration. | Reject attribute instead of required registration path before cfg runs. |
| 8. Append `const _: fn() -> Image = \|\| loop {};` | Noncapturing closure coerces to function pointer. | Reject const where EOF is required. |
| Extra control, CLI RV:72–74. Prefix row 8's appended item with `#[cfg(any())]`. | Enabled program is unchanged. | Reject # at EOF even when later processing would erase the entire item. |

Count eight RV refusals and one additional refusal predicted. Positive lowering produces glow with
unitless finite f32 strength [0,1] default 1, ordered reference finishes exact, EC255, PC255 and
`light@1(source,blur@1(bright@1(source,0x3f4ccccd),24),strength,Halo)` as wiring shorthand.
A constant 1.0 in place of the slot fails even at default. Core and host validate immutable declarations
independently. Check bounds and framing, shape and identity, all headers in order, structure then values
and ordered nonempty unique finish subset. Truncation wins over blur@0, which wins over .9 even at
zero strength. No access before success. An exact-only subset cannot finish the common walkthrough.

## Handoff and G1 decision

CLI:50–67,96–154,182–195 and CLI RV:58–75,85–90. Assume a trusted local kit record. Serialize by
canonical project through publication. Accepted Build retires prior eligibility and candidate, captures
consistent inputs, lowers and seals one untested object (count). Accepted Test clears eligibility while
preserving candidate digest and schema for comparison. Test --expect glow-a holds those bytes and checks
identity, schema, actual recipe and independent pre-finish words including cutoff, full, half and zero.
Commit only success. Print whole-package SHA-256 as 64 lowercase hex digits, space, schema ID and LF
(count). Keep that line independently. Interrupted work before commit cannot revive old eligibility.

D04:27 says “Build and pack check the whole grammar without evaluating the body.”
D04:30 says “The packer lowers only the fixed expression and rejects dynamic code.”

| G1 vote | Pack duty | Discriminator |
|---|---|---|
| 2 · current literal duty | Bind exact frozen Craft.toml, src/lib.rs, required generated inputs and tool pin to A at Build. Recheck captured integrity, repeat whole grammar and lowering privately. Require complete declaration equality and byte equality if replay emits a package. Refuse missing or damaged capture, unavailable pin or any disagreement. Validate sealed A too. | Costs retained inputs and one extra lowering per Pack (count). Even equal declarations with reordered replay package bytes fail. |
| 1 · CLI preference only after both leads interpret or amend D04:27,30 | Keep Build intact. Pack checks sealed grammar in full including operation versions, bounds, framing, structure, values and finishes plus custody. No source diagnosis or lowering at Pack. Digest-only copy fails this duty. | Removes replay. Cannot establish that discarded source obeyed the grammar. |

Damage the export and edit live source to add a branch. Both options can restore eligible A unchanged.
Delete frozen inputs only. Option 2 now refuses. Option 1 can still publish intact verified A.
Neither reads edited source. Verify current tested digest and schema, copy held committed bytes to private
temporary output, verify copy and publish atomically. Never publish replay bytes. Uncertain custody or
lost independent proof requires a fresh intended build and test walk. Inspect cannot reconstruct proof.

## Editor consequence and vote sheet

CLI:156–186 and CLI RV:13–15 propose independent Match. Vote separately on this Off walkthrough.
Import valid same-summary Y with a different whole digest and present A's line. Expect Off and zero
target work. Recheck import instance and comparison edit generation at Enable even after text restoration.
FP1:23–30, D04:228–238,258 and CP1:25–28. Enable matching A separately per editor then explicitly Try.
No extra grants, guest calls or placement. At half, 24/2 = 12 evaluation px, 2×36+1 = 73 taps per axis.
Full gives 2×72+1 = 145 (arithmetic). On clear with spread (.4,.4,.4,.5), gain .5 gives RGB .5×.4=.2,
alpha 0+(1−0)×.5=.5 before finish. Reject .25 alpha. Target switch before dispatch gives Stale without
replacement fetch. Cancel pending before presentation gives no picture or Undo. Dismissal after success
leaves the Try settled. L-003 and L-046 remain open. V09:79–81 holds owner clearance L-049, G/P0,
kit checks and D28-O1 golden open. No implementation, installed result or speed credit.

| Both leads · A | Choose | Alternative | Future decisive check |
|---|---|---|---|
| SDK count | Ratify five derived members | Leave count unresolved | Fresh author follows unchanged scaffold in editor |
| SDK representation | Clarify symbolic handles and use public expansion | Owned node implementation | External compile separately, then verify actual slider and graph output |
| Grammar | Require complete raw input | Type-only admits divergence | Refusal before editor access |
| G1 | Keep 2 pending explicit vote | Approve 1 separately | Trace Pack reads separately, verify identical tested import in each editor |
| Identity | Independent Match before Enable | Keep walkthrough amendment pending | Same-summary Y stays Off |
