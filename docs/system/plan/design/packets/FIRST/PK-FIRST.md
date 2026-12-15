# PK-FIRST · First picture in every editor’s default document

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-FIRST, file written 08:54 UTC, sha256 of the
> original `e3880673b484dd48…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:10 RV2-PK-FIRST · w5/RV2-PK-FIRST/RV2-PK-FIRST-final.md · e65b9d0d0c3c75e8 · THREAD STOPPED:
> READY FOR VOTE. 0 wrong in 6 walks; integrator walks (a)(b)(c) all pass (PC Color Settings change does not move
> document revision, color_cmds.rs:2052–2058, so only the profile-digest binding makes Apply stale; alpha 255, 1
> layer). Wording fixes only: W1 BLOCKED panel goes stale on profile change; W2 state the digest rule alone; W3
> tagged-doc confirmation + repair texts for unparsable tag and non-builtin sRGB .icc; W4 print generated Craft.toml.
> A13-m2b-pc-default.md was absent. **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · PK-FIRST · Sol Medium · Archbox · design · E 212e73e0a0af · F 9a5b06ca4b9f · P f488dbacd4bb.
Home context 1ac31f9. Source reading and arithmetic only; nothing built or run. Input SHA-256 digests below.

- `pk/PACKETS.md 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445`
- `cur/cases.tsv 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23`
- `cur/D28-authoring-ladder-r2.md cf077bad231b47c2e857280c0fe5a1efb365563ce6a8c8c8098da1f23c4a1e8c`
- `cur/D28-ladder-r2.tsv 59413abb347f8dde415a12e30be361c02405eec3384f0428d596c5e0b5b59756`
- `cur/R28b-ladder-r2-recount.md 602c30c05b36c5ecb4ba2aaa647f6ede65b6dc89368dc2629d69e59c1ec6f59f`
- `cur/D41-host-operations.md f77654499519b2d4dec40f027150e41efff8107d6b5213f47940991b88017b04`
- `cur/R41-host-operations-review.md 97b9ec999aea53b21ccd8d471f72dc9bfae72277fffe8e247f2b33365a3c9236`
- `cur/D42-signal-identity.md 386ec78bb6bb669995de92dcddb051167f52c55aa0901d8ba5288bff149dcc23`
- `cur/R42-signal-identity-review.md 13cc16ef80f4468eb3ec866dde37400b148adf316845ff8ccb6aa07f0da73777`
- `cur/R08c-d08r3-recheck.md 6dc28da17f5e287cfc708d2bdac199853caaa1545132785852bb729ae652e3bc`
- `cur/AU1-author-walk.md 671def25fc20359af01c59c4b038310a709504b183099b3b21bf5d251a2b920c`
- `cur/D08-photocraft-r3.md 6d5c00e90fc853542dfaefb6095253504b4d468d789524350ff3fcc1fb25c281`
- `cur/D07-filmcraft-r3.md 17d3f4b42a5cd7e4af88d57ab48aba522c8381fdaaa4f214fe3c28887b6b407d`
- `cur/D06-effectcraft-r2.md d62e37cf24359239d2127c07906d35018cbcf23e6c348e53e16ba8f4e715725c`
- `cur/AM1-operations-signal-amendment.md 3eba734758ddb9442b6657c2edcde7b1a8de9087640e3d1b395d1bdea2b9478a`

**Decision.** Ship the same Glow recipe through a qualified default desktop CPU route in each editor. The
host supplies the interpretation, preview and finish. The artist confirms a named integer finish in EffectCraft
and PhotoCraft. FilmCraft returns directly to its default float clip surface. Keep the application's factory
settings and require a visible native result before awarding release credit.

Dates, pins, IDs, locators and format names are identifiers. Cardinalities are counts. Coordinates, settings,
sample values and equations are arithmetic inputs or results. Costs below are logical counts or arithmetic.

## Pinned facts and the decision they force

| Editor | Observed factory setting and alpha | Observed legacy return | First route proposed |
|---|---|---|---|
| EffectCraft | Bpc8 unmanaged, linearize and linear blend off, Working Gamma 2.2, associated f32 effect buffer. Default comp has no layers. plugins-effectcraft/crates/project/src/settings.rs:254–269, plugins-effectcraft/crates/project/src/comp.rs:181–191, plugins-effectcraft/crates/effects/src/plugin.rs:14–16 | CPU quantizes every legacy effect, with alpha rounded first and encoded RGB capped. The GPU success branch skips this quantizer. plugins-effectcraft/crates/render/src/pipeline.rs:948–966, plugins-effectcraft/crates/raster/src/lib.rs:38–53 | One explicit sRGB D65 interpretation of the bound layer-stage numbers and one qualified associated 255-level return. Bypass the legacy post-effect rewrite. |
| FilmCraft | Default new sequence uses SDR Rec.709, wide gamut off, associated linear f32 compositor. plugins-filmcraft/crates/engine/src/commands.rs:1869, plugins-filmcraft/crates/project/src/sequence.rs:40–56, plugins-filmcraft/crates/color/src/spaces.rs:415–423, plugins-filmcraft/crates/render/src/image.rs:1 | CPU clip FX and mask operate on that image before Motion. Reduced source decode is available on other routes. Display/export encoding is later. plugins-filmcraft/crates/render/src/lib.rs:615–681, plugins-filmcraft/crates/render/src/mask.rs:189–201, plugins-filmcraft/crates/color/src/transform.rs:15–19 | Full CPU source before Motion with exact float return. HDR and SDR wide-gamut both use 2020 and need registered rounded matrix return and independent proof. |
| PhotoCraft | New command defaults to U8 RGB, untagged under the working choice, with a white, locked Background. RGB raster and legacy filter bands have straight alpha. plugins-photocraft/crates/engine-core/src/cmd/table/store/file_menu.rs:13–68, plugins-photocraft/crates/doc/src/lib.rs:1200–1227, plugins-photocraft/crates/plugins/src/apply.rs:12–16 | Legacy output takes original on nonfinite, clamps, mixes in stored channels and writes integer codes. Integer compositor convention uses sRGB without establishing provenance. plugins-photocraft/crates/plugins/src/apply.rs:194–235, plugins-photocraft/crates/raster/src/lib.rs:492, plugins-photocraft/crates/compose/src/adjust.rs:59–66 | One explicit sRGB D65 interpretation and straight 255-level finish on supported untagged RGB. First exercise is an unlocked raster Filter Apply. Qualify smart filters separately. |

Arithmetic illustrates the missing conversion. Writing opaque linear .5 straight into either integer seam gives
code 128. sRGB encode(.5) ≈ .735357 gives code 188. FilmCraft keeps .5 at the matching float clip seam. Neither
integer seam can preserve arbitrary linear float words. PhotoCraft’s strongest counterexample also rules out
using next-read equality to protect native words. With straight R=3.77342677116394 and α=.6489745378494263,
binary32 association gives P=2.44885778427124, and dividing back gives R=3.77342653274536. Conversely a valid
changed P=f(.03) at α=f(.07) reloads as .0299999974668 after rounded divide/store, versus .0299999993294 requested.
Both results were recomputed with binary32 rounding at each primitive. Copy unchanged native words and validate
changed words against a registered finish and reload.

Verified a unique set of 300 case IDs with 100 per editor and no missing matches in D28r2. The plugin/suite
surface proxy counts 51+8 EffectCraft, 46+17 FilmCraft and 91+1 PhotoCraft, or 214 of 300. Under exact-only
defaults without author finish opt-in, 151 of 300 (151 of 214 writers) refuse for colour admission alone.
Under the proposed qualified recipes, valid RGB input and acceptance, the corresponding surface-only refusal
count is 0 of 214. The other 86 cases are outside this count. Before confirmation the same 151 remain
uncommittable. These counts establish no importer, hardware, plugin functionality or terminal writer coverage.

## Placement and publication

In an open factory-default document with the file in hand, count four actions per host. Drop the local file on
Plug-ins, Enable Glow, Try Glow with sample, then Apply. The last button on EffectCraft and PhotoCraft reads
“Use sRGB D65 + 8-bit finish & Apply”. FilmCraft reads “Apply Glow”. On a selected compatible target, use that
target instead of staging the sample. With several plausible targets, an explicit choice takes one further
action. Record actual picker, keyboard and consent actions when the UI exists.

The demo button explicitly stages native sample content. EffectCraft makes a comp if needed and adds an editable
layer. FilmCraft places a native sample clip. PhotoCraft creates an unlocked raster layer on a default canvas with
its opaque Background intact. The sample is a dark opaque matte with a bright patch and a soft edge. It makes the
difference visible even after clipping bright centres. Preview is private. Commit sample and effect together in
one native undoable transaction after successful Apply. Cancellation or stale revision leaves no demo content.
The first PhotoCraft Filter result is a raster transaction. A live smart filter needs a separate custody gate.

Use AM1 C1–C7, B1–B5 and the affected S/O rules. Register the canonical signal and exact recipe digests.
Default Image is linear Rec.709 D65 associated f32, SDR relative white 1, HDR 203 cd/m² per unit. Zero-alpha
input is canonical black. Host privately preserves hidden native straight paint on unchanged pixels. Reject
nonfinite/invalid inputs and results before finish. For tied input/result or zero outer mask, preserve the
native representation, including signed zero. Apply outer Mask once in linear associated RGBA. On changed
pixels use exact direct, registered rounded float or the agreed clipped/rounded integer recipe. Do not apply
transfer to alpha. EC uses encoded associated integer return with rounded alpha as RGB ceiling. PC uses
straight return and integer channel rounding. No dither in the registered integer finish. Changed pixels whose
alpha stores as zero get black. Validate against the actual sink and reload and recheck authority and revision
at commitment. Refuse an Exact-only output where its contract cannot be honored.

Apply colour assignment to the bound stage only. A supported tagged PC profile matches by exact offer and
needs only finish confirmation. Unknown tags, unsupported mode, locked target, denied authority or missing
qualified route require the specific diagnostic before work. Choose a valid target, resolve intended source
meaning, or try the sample where appropriate. No colour inference from depth or Working Gamma. No fallback
from a stale preview to delivery. Saved placements keep exact semantics across open/upgrade per AM1 V1–V3,
including withdrawn-digest refusal and explicit migration. Save the raster transaction itself for baked Apply.
Each downstream handoff still needs its own guard.

**PK-FIRST delta from AM1.** Keep host-offered integer finishes and rounded changed-pixel returns. Lead with
an actionable verdict, stage a sample in a genuine default document, use raster Apply for the first PhotoCraft
exercise, and require publication/undo proof separately from preview. Make the binding acceptance button countable.
Defer wider route qualification. No new signal alias, recipe operator, author permission, precision switch or
generic renderer fallback is needed.

## Selected placement inspect

Literal proposed short views for the same full CPU demand, 640×480, origin zero, square grid, no feather mask.
Binding details expands exact provenance/assignment, graph and return digests, grid, producer, cost and actual
downstream sink. Short views stay within eight lines (count). Use BLOCKED and name the failed fact and repair
if qualification fails. Use STALE and request a fresh preview after binding changes.

```text
CONFIRM — Glow needs a colour assignment and an 8-bit finish.
Use sRGB D65 + 8-bit finish & Apply. Cancel keeps the project as it is.
Unmanaged 8 bpc, linearize off → assigned sRGB D65, SDR white 1.
Layer before Glow [0,640)×[0,480), PAR 1:1. Halo cropped, clear outside.
Full CPU source 1×1, Normal blend. Blur σ 24 px, reach 72 px.
Associated input → linear Image → associated 255-level finish. Clips RGB and rounds coverage.
1 in + 4 graph + 1 check + 1 out = 7 sweeps. No guest copies or extra grants.
Binding details
```

```text
READY — Glow can use this clip's linear Rec.709 surface.
Apply Glow. The effect keeps float values at the clip output.
SDR Rec.709, wide gamut off, SDR white 1. Exact associated float return.
Clip before Motion [0,640)×[0,480), PAR 1:1. Halo cropped, clear outside.
Full CPU source 1×1, Normal blend. Blur σ 24 px, reach 72 px.
Same linear Image at input and return. Display and export encoding follow later.
4 graph + 1 check = 5 sweeps. No guest copies or extra grants.
Binding details
```

```text
CONFIRM — Glow needs a colour assignment and an 8-bit finish.
Use sRGB D65 + 8-bit finish & Apply. Cancel keeps the layer as it is.
Untagged RGB 8-bit, straight alpha → assigned sRGB D65, SDR white 1.
Raster canvas [0,640)×[0,480), PAR 1:1. Halo cropped, clear outside.
Full CPU source 1×1, Normal blend. Blur σ 24 px, reach 72 px.
Linear Image → straight 255-level finish. Clips RGB and rounds coverage.
1 in + 4 graph + 1 check + 1 out = 7 sweeps. No guest copies or extra grants.
Binding details
```

A half-demand preview uses the same full canonical parent and pinned area reduction before the threshold.
Count one extra sweep, σ 12 and reach 36 raster px under this example. Print producer, scale, crop and
actual charges. A white/black average .5 falls below threshold .8. This legitimate preview difference must
be visible. Alternate native proxies, half-float parents and half preview reused as full fail admission.

## Authoring ladder and scaffold

| Entry | Template boundary and decisive check |
|---|---|
| Stateless snapshot-to-marks | Expose a single granted stamped projection and return bounded Findings. AE100 expects separate misspelling, solo and mute marks; drop every result if projection goes stale. It cannot issue an edit. |
| One-shot edit | Scoped ordered targets to a typed EditProposal. Verify reverse selection versus stack order, then invalidate one target between preview and acceptance. The whole proposal either adopts once with undo or refuses. |
| Job | Bounded pages and private chunks, host-owned cursor, cancel and guarded final adoption. Cancel after a chunk and verify zero external edits and later delivery refused. |
| Session | Host events and scoped snapshot with bounded state; marks or proposal on a turn. Disable between turns, retire state and discard pending proposals. |

These templates share the same permissions, projections and adoption plumbing. Snapshot joins Node as an
authoring shape; job and session remain templates on the reducer runtime. Reclassify AE100 from the 145
Reducer basic rows to Snapshot (count 1 change). Other assignments need a named offer and bounded witness.
R28b found 39/60 agreements (count). AE075 local subtitle and PR020 pinned metadata slices are narrower
than the full tasks. Preserve PC012's named Clear, PC030's custom kernel and PR063's third-track offer gap.

Generate Craft.toml with the required owned ID and metadata; Cargo.toml, Cargo.lock and rust-toolchain.toml
with pins; src/lib.rs with entry/recipe; tests/reference.rs with independent expectations. The author edits
src/lib.rs only on this walk. Glow's authored lines are control attribute, sigma field, threshold call and
output expression. It uses typed pixel σ 24 in [0,200], straight luminance ≥ .8, canonical associated sampled
Gaussian XY with clear exterior in the denominator, then gain 1 with Halo cropped to the saved rectangle.
Invert starts as grade with negative unit diagonal and unit-white offset, preserving alpha. The point lesson
maps straight RGB to 1−RGB through a checked view. Exact snippets and counts sit below.

```rust
use craft_plugin::prelude::*;
#[derive(Params)]
struct Glow {
    #[param(default = 24.0, range = 0.0..=200.0)]
    sigma: Px,
}
fn glow(source: Image, p: &Glow) -> Result<Image> {
    let bright = source.bright(white(0.8));
    Ok(source.light(bright.blur(p.sigma), 1.0, Halo))
}
craft_plugin::plugin! {
    effect "glow" => glow;
}
```

| Exercise | Nonblank/authored lines | Needed day one/deferred concepts | Author choices | Full logical sweeps direct/converted |
|---|---:|---:|---:|---:|
| Glow recipe | 13/4 | 9/10 | 6 | 5/7 |
| Invert recipe | 7/1 | 7/10 | 2 | 2/4 |
| Optional point invert | 7/1 | 7/13 | 2 | Route-dependent, include 2 guest copies per tile |

Day one for Glow: ID, control, units, Image signal, graph, Halo, Enable, inspect and placement. Invert replaces
graph with the straight computation and drops control and independent Halo. Deferred: package layout, entry
identity, Result, purity/dependencies, dev pin, fixtures, tiling, version, alternate PhotoCraft filter and
validation internals. Optional point adds entry shape, checked view and copies. Glow is 19 total at this
granularity, including output validity as separate from D28's 18. Signal implementation and user-facing
interpretation can be split more finely per AM1. The package trace on one configured editor is count 7 actions
through development picture including tool setup, then count 2 test/pack actions, then count 4 from installed
file to picture (count 13 overall). Independent reference results gate pack. Recipes need zero guest copies.

## Mistakes and release tests

| Mistake | First catch or limit |
|---|---|
| Placeholder ID | Build rejects placeholder. |
| Display-code .8 | Valid wrong intent; arithmetic example distinguishes display from linear. |
| Bless cropped halo | Inspect prints actual bounds and crop; independent edge fixture gates pack. |
| Oldest by positional access | Build lacks ordinal access to temporal samples. |
| Source clock on holds | Valid wrong intent; trace the repeated source sample. |
| Too much memory | Inspect proves concurrent budget or refuses before work. |
| Selection versus stack order | Valid wrong intent even with required explicit order. |
| Layer edit on FilmCraft clips | Install reports the unsupported entry offer. |
| Empty/duplicate names | First proposal checks all names; host-allowed duplicates remain valid. |
| Colour threshold drifts | Inspect binds the actual signal or refuses unsupported/mismatched mapping. |
| Implicit track clock/space | Build requires producer basis and space plus consumer mapping. |

Counts: 7 pre-run with a real budget check (3 build, 1 install, 3 inspect), 1 first invocation, 3 uncaught
intent errors. For the UHD example, 3 packed f32 RGBA inputs alone require 398,131,200 B ≈ 379.69 MiB
(arithmetic). A zero-guest recipe still needs an all-live-plane budget.

One installed fixture per owner: compare a fresh default document with and without the same pinned Glow.
Use a linear .1 matte with an opaque white patch [288,352)×[208,272) and a separate soft-edge probe. Sample
(287,240) for the halo and (128,240) for unchanged words. Move the patch to the edge of a smaller layer
in a separate crop check. Encode inputs in each native format and compare with the matching native control.
Require a visibly brighter adjacent probe after actual application, unmodified native words at the far probe
and no growth beyond the saved halo crop. At σ=0 a white opaque input yields canonical 2; EC and PC finish
at 255 and FC preserves 2 before display. Test PC red code 200 at alpha code 0 and 1 under identity; both
keep original native codes, with hidden colour absent from Image. Test a masked P edge using opaque red and
blue α=.2 with mask .5. Expected (.5,0,.1,.6) before finish. Legacy stored-domain mix gives (.3,0,.3,.6) after
association and fails. Compare fractional straight round-trip and clipping at the real reload, exercise undo
and save/reopen appropriate to each placement, and cancel or invalidate just before adoption. Refusal leaves
the previous document valid and blocks dependent output. A plausible wrong implementation shows the right
preview and passes it to Apply or export after the binding changes. The stale negative must reject it.

Owners: kit lead for tree/format semantics, templates and receipt; editors for real stage, current authority,
return and publication; leads for version policy and release acceptance. Track L-046, L-053, L-057, O-001,
O-012 and P-016 as proposal changes before first freeze. Registered colour approximations, sink coverage,
no-plugin regression, performance, revision continuity and fresh author testing are outstanding. All three
editors remain unqualified.

## Vote sheet

| Decision | Choose | Alternative | Only an installed editor can settle |
|---|---|---|---|
| Default return | Host offers visible AM1 integer finish, unchanged native words bypass, rounded changed float returns | Exact-only defaults or author opt-in | Fractional mask, signed zero, hidden paint, clipping and actual native reload/undo |
| First route | Local Try Glow on genuine factory settings; PhotoCraft first uses raster Apply | A special float document or gating first use on smart-filter custody | Four actions, actual native supports, cancellation with no partial edits, full Apply and visible halo |
| Signal and graph | Pin AM1 Image, Halo, saved extent, clear border, full-source area preview and exact revisions | Native operation substitution or approximate/outdated routes | Canonical equality at identical demand, rejection of alternate producer or withdrawn graph, routine reopen |
| Authoring entry shapes | Stateless marks and one-shot edit templates, with separate job/session author shapes | One generic Reducer author API | Stale marks disappear, invalid or revoked proposals never adopt, native order and undo |
| Diagnostics | Verdict and repair first; detailed binding receipt by expansion | Long generic requirements listing | Accurate profile, route and budget under live changes, accessible recovery |
| Scaffold | One edited source file; recipe invert first and optional point lesson | Guest-first invert and manually edited metadata | Fresh author reaches correct picture and packs with independent reference tests |
| Readiness | Accept the design for implementation planning after both votes; keep runtime claims withheld | Credit preview or paper counts as delivery | Real qualified results through the actual editor and dependent sink, including negative controls |
