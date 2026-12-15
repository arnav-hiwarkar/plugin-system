# PK-FIRST-r2 · First picture in every editor’s default document

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-FIRST-r2, file written 09:06 UTC, sha256 of
> the original `5d79e3abf108d32c…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:02 PENDING for RV2-PK-FIRST (integrator): bind to full sha256 of PK-FIRST-r2-final.md
> as the only reviewed file; required breaks (a) factory PC doc, working RGB not sRGB, preview Glow on Background,
> change working space, Apply (expect stale binding shown, alpha 255, layer count unchanged;
> replace_color_range.rs:111-114, doc/lib.rs:1203-1205 at f488dbacd4bb); (b) same walk with tagged doc; (c) all
> profile detail host-owned, cost and permissions visible in inspect, no profile word in author file; extra input
> w5/A13/A13-m2b-pc-default.md if present. **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · PK-FIRST-r2 · gpt-6.2-sol Medium · Archbox · design. Editor pins EffectCraft 212e73e0a0af,
FilmCraft 9a5b06ca4b9f, PhotoCraft f488dbacd4bb. Plugins-home context 1ac31f9. Input SHA-256 digests below.
Source reading and arithmetic only; nothing built or run.

- `pk/PACKETS.md 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445`
- `w5/PK-FIRST/PK-FIRST-final.md e3880673b484dd4882b8b0cee7c5ba93e5b929311949d0eaedcc405c94da2f6f`
- `w5/RV-PK-FIRST/RV-PK-FIRST-final.md 27a663fc9f73281b2adadc439a4a35d88559daa67e4c609bfeb5bdde6b7dfad1`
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

Recommend the same Glow recipe through one qualified default desktop CPU route per editor. The host supplies
interpretation, preview and finish. EffectCraft confirms the sRGB interpretation and integer finish.
PhotoCraft derives the colour interpretation from the editor, confirms the integer finish and can use the
factory Background directly. FilmCraft keeps the default linear float clip return. Both leads still vote,
and installed proof is required before release credit.

Dates, pins, IDs, locators and format names are identifiers. Cardinalities and traversals are counts.
Coordinates, settings, sample values, byte payloads and equations are arithmetic inputs or results.

## Pinned facts and the decision they force

| Editor | Observed factory setting and alpha | Observed legacy return | First route proposed |
|---|---|---|---|
| EffectCraft | Bpc8 unmanaged, linearize and linear blend off, Working Gamma 2.2, associated f32 effect buffer. Default comp has no layers. plugins-effectcraft/crates/project/src/settings.rs:254–269, plugins-effectcraft/crates/project/src/comp.rs:181–191, plugins-effectcraft/crates/effects/src/plugin.rs:14–16 | CPU quantizes every legacy effect, with alpha rounded first and encoded RGB capped. The GPU success branch skips this quantizer. plugins-effectcraft/crates/render/src/pipeline.rs:948–966, plugins-effectcraft/crates/raster/src/lib.rs:38–53 | One explicit sRGB D65 interpretation of the bound layer-stage numbers and one qualified associated 255-level return. Bypass the legacy post-effect rewrite. |
| FilmCraft | Default new sequence uses SDR Rec.709, wide gamut off, associated linear f32 compositor. plugins-filmcraft/crates/engine/src/commands.rs:1869, plugins-filmcraft/crates/project/src/sequence.rs:40–56, plugins-filmcraft/crates/color/src/spaces.rs:415–423, plugins-filmcraft/crates/render/src/image.rs:1 | CPU clip FX and mask operate on that image before Motion. The native clip effect itself sees imagery prepared at reduced demand when available (:617, :648–677). Display/export encoding is later. plugins-filmcraft/crates/render/src/lib.rs:615–681, plugins-filmcraft/crates/render/src/mask.rs:189–201, plugins-filmcraft/crates/color/src/transform.rs:15–19 | Full CPU source before Motion with exact float return. HDR and SDR wide-gamut both use 2020 and need registered rounded matrix return and independent proof. |
| PhotoCraft | New command defaults to U8 RGB, untagged under the working choice, with a white Background whose transparency and position are locked. Untagged RGB uses the session working profile, factory sRGB (plugins-photocraft/crates/engine-core/src/cmd/color_cmds.rs:159–162, :508–523). RGB raster and legacy filter bands have straight alpha. plugins-photocraft/crates/engine-core/src/cmd/table/store/file_menu.rs:13–68, plugins-photocraft/crates/doc/src/lib.rs:1200–1227, plugins-photocraft/crates/plugins/src/apply.rs:12–16 | Legacy output takes original on nonfinite, clamps, mixes in stored channels and writes integer codes. Integer compositor convention uses sRGB without establishing provenance. plugins-photocraft/crates/plugins/src/apply.rs:194–235, plugins-photocraft/crates/raster/src/lib.rs:492, plugins-photocraft/crates/compose/src/adjust.rs:59–66 | Use the resolved document profile with an exact registered straight 255-level finish. First exercise is raster Filter Apply on the Background, with alpha equality. Qualify smart filters separately. |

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
Under the proposed qualified recipes, valid RGB input, registered factory profiles and acceptance, the
corresponding surface-only refusal count is 0 of 214 by construction. The count excludes nonfactory
profiles and the other 86 case labels. Before confirmation the same 151 remain uncommittable. This proxy
measures colour admission under those assumptions.

## Placement and publication

From a local file and an open factory-settings document, drop it on Plug-ins, Enable Glow, Try Glow and
Apply (four actions, including the binding confirmation where required). Use the current eligible target.
When a choice between eligible targets is needed, selecting one is an additional action. The effect can
apply to the factory PhotoCraft Background as it is. To see the halo on a plain white Background, use one
broad dark stroke with the native brush prepared before Try (five actions total under that assumption).
Inspect shows the colour interpretation and storage limit. A first-author walk must count tool selection,
colour setup and any consent that the real editor adds. Ordinary brush work has its own native undo.

For an empty EffectCraft comp or FilmCraft sequence, the third action is Try Glow with sample. The
sample is a dark opaque matte with a bright patch and soft edge. The host stages an editable layer or
clip in private, along with its effect placement. In PhotoCraft the sample can stage a raster layer only
when the document contains no raster target and the artist explicitly chooses Try Glow with sample.
With existing raster content, ask the artist to select an eligible target or repair the selected one.
Apply with sample adopts both in one undoable transaction. Cancel, stale revision or blocked authority
leaves no demo content. Baked PhotoCraft Apply is its own native undoable raster edit. Keep live smart
filters behind their separate custody gate.

## Signal and return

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

EffectCraft explicitly assigns sRGB D65 to the bound unmanaged stage only. Do not infer it from Working
Gamma or bit depth. A declined interpretation leaves the project as it is. The proposed Glow route bypasses
the legacy post-effect rewrite. FilmCraft’s proposed route has an exact default SDR float return. Keep its
charge for the full canonical parent. Use the same saved extent, crop, support, and grids for preview and
final. Saved placements keep exact semantics across upgrade per AM1 V1–V3, including withdrawn-digest
refusal and explicit undoable migration. Each downstream handoff rechecks its own guard.

## PhotoCraft profile and locked Background

Replace AM1 B2’s untagged PhotoCraft assignment with the rule below. Keep AM1 B2’s EffectCraft placement
interpretation.

- For untagged RGB use the session’s ColorState::document_profile(doc), resolve the exact profile digest, and
  require a registered entry/return pair for that digest and pixel format. At this cut the only proposed U8
  offer is the built-in sRGB pair. An unqualified working space, an unavailable configured profile, or
  an invalid/mismatched embedded tag blocks admission. Require valid embedded tag resolution when a tag is
  present. Use strict resolution of the configured working space on this route. The editor’s default fallback
  at color_cmds.rs:442–453 is insufficient evidence for admission. Reuse the editor’s profile validation.
- Bind the resolved profile digest and its source (embedded or working) with the recipe and revision. At
  Apply re-resolve within guarded adoption and reject mismatches before any write. Compare the real profile
  content. For an untagged document, a relevant working-space change invalidates the preview; never reuse
  it after settings change to an unqualified profile. For a tagged document the embedded profile controls.
  Do not write a tag or change Color Settings as a side effect.
- The factory Background is the target, with position and transparency locked. Position and extent stay
  fixed. A pixels/all lock blocks; a transparency lock requires final post-mask alpha to equal the original
  per pixel before serialization and the stored alpha word to equal the original on reload. Changed alpha
  fails the whole transaction. At opaque input, Halo coverage is 1+(1−1)·a_spread=1 (arithmetic).
- Stage a sample only on express Try Glow with sample and only when no raster target exists. An existing
  ineligible target receives a repair; an eligible Background receives ordinary Try Glow. White on white
  at the 8-bit ceiling remains white. For a visible result on the blank factory Background, draw a broad
  dark native mark first with the brush ready, then run Glow on that same Background. Count that stroke
  separately. An installed author walk must count any brush setup.
- PC fixture: factory Background selected, no sample, one Apply, count one layer before and after, alpha code
  255 everywhere, same position and locks. Run a separate target with content and a halo probe; an all-white
  assertion alone could let a no-op implementation pass.
- PC Adobe RGB fixture: set working RGB to Adobe RGB before New; current proposed registry must refuse with
  that name. Change sRGB to Adobe RGB after Try in a second fixture; old Apply must be STALE without writes
  and fresh Try must be BLOCKED. An sRGB label/finish on either path fails. Change a tagged control’s
  unrelated working space; its profile still resolves from the tag.

Observed sources: plugins-photocraft/crates/engine-core/src/cmd/color_cmds.rs:159–162, :508–523, :539–552,
:976–988; plugins-photocraft/crates/engine-core/src/cmd/adjust_cmds/replace_color_range.rs:111–114;
plugins-photocraft/crates/engine-core/src/cmd/table/store/file_menu.rs:13–68;
plugins-photocraft/crates/doc/src/lib.rs:1200–1212; plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:98–114.
Inferred: Halo preserves opaque alpha by D41’s light rule. Proposed: the profile registry admission, guarded
publication and lock checks. Owner: PhotoCraft adapter, first freeze. Authors and permissions are unchanged by
these revisions. Installed application and colour/lock fixtures remain open.

## Selected placement inspect

Literal proposed text for full CPU demand, 640×480 full-pixel rectangle, no mask, square pixels. Short views
have at most four lines (count), with a separate expandable Binding details control. Bracketed ranges are
half-open. The successful examples assume qualification. The blocked/stale examples identify the exact failed
fact. Other failures substitute the failed fact and supported repair. BLOCKED gives no Apply; STALE invalidates
the private preview and confirmation and requires another Try, even when the new binding would be BLOCKED.
Apply buttons for confirmations name the irreversible effect on the result before the native undo checkpoint.

### EffectCraft

```text
CONFIRM — Glow needs an sRGB interpretation and an 8-bit finish.
Use sRGB D65 + 8-bit finish & Apply
Layer before Glow [0,640)×[0,480). Halo cropped.
Unmanaged 8 bpc → sRGB D65 for this layer stage; RGB clips and coverage rounds.
```

```text
BLOCKED — Glow needs a raster layer in this composition.
Select a raster layer, or choose Try Glow with sample in an empty composition.
```

```text
STALE — The layer changed after the Glow preview.
Choose Try Glow again to preview the current layer.
```

### FilmCraft

```text
READY — Glow can use this clip’s linear Rec.709 surface.
Apply Glow
Clip before Motion [0,640)×[0,480). Halo cropped.
SDR Rec.709, wide gamut off. Exact float return before display encoding.
```

```text
BLOCKED — Glow needs a video clip in this sequence.
Select a video clip, or choose Try Glow with sample in an empty sequence.
```

```text
STALE — The clip’s source frame changed after the Glow preview.
Choose Try Glow again to preview the current frame.
```

### PhotoCraft

```text
CONFIRM — Glow stores this result in 8-bit RGB.
Apply with 8-bit finish
Background raster [0,640)×[0,480). Halo cropped. Transparency stays locked.
Untagged RGB uses working sRGB. RGB clips and alpha stays unchanged.
```

```text
BLOCKED — Glow has no 8-bit finish for working RGB Adobe RGB (1998).
Use an sRGB RGB copy created with Convert to Profile, then choose Try Glow.
```

```text
STALE — PhotoCraft’s working RGB changed after the Glow preview.
Choose Try Glow again to check the current profile.
```

```text
BLOCKED — The selected raster layer is locked for pixel edits.
Select an editable raster layer or unlock pixel edits, then choose Try Glow.
```

Binding details shows extent, origin and phase, actual PAR and Normal blend, signal provenance, profile and
recipe digests, the preview producer/scale, clear border, sigma and reach, directional conversions, sweep and
copy charges, grants, peak live bytes, and actual return/reload and downstream sink. Full Glow logical sweeps
are 1 in + 4 graph + 1 check + 1 out = 7 on EC and PC or 4 graph + 1 check = 5 on FC (counts with fused
checks where applicable). Print actual extra work when unfused. The half-demand path adds one reduction
sweep and uses sigma 12 px, reach 36 px on the raster (arithmetic). Keep full-parent area reduction from AM1 S2.
Reject an alternate native proxy as the graph parent. An equal-area average of white and black gives .5 below
the .8 bright threshold (arithmetic), so reduction belongs before bright.

Native FilmCraft clip effects already receive imagery prepared at reduced demand. The requested scale is
computed at plugins-filmcraft/crates/render/src/lib.rs:615–617, passed to the fetch/base path at :648–650 and
used upstream of clip effects at :652–677. The proposed full-source CPU route intentionally pays for more.
For the 3840×2160 half-demand example with 16 B per decoded RGBA f32 pixel (arithmetic), replace the short
FilmCraft colour route line with the following. Exact float return still appears under Binding details.

```text
Half preview, full CPU source: 132,710,400 B decoded before area reduction.
```

Under Binding details print at least: “Full decode 132,710,400 B/frame; native half-size reference
33,177,600 B/frame (4× decoded RGBA f32 bytes). Area-reduced output 33,177,600 B/frame.” These are decoded
surface payloads from 3840×2160×16 and 1920×1080×16. Actual raw decoder traffic, scratch and concurrent live
peaks use the selected producer’s ledger. The ratio makes no time or peak allocation claim.

Owners: kit lead for diagnostic structure and receipt before PK-GUIDE; editors for actual state-specific repair,
admission and charges. Verify every repair in the installed UI, including keyboard access to Binding details.

## Authoring ladder and witnesses

One stateless Snapshot template consumes a granted stamped projection and returns bounded Findings and, when
an edit offer is already granted, an optional typed EditProposal. Marks-only use requires only the projection
and findings offer. A proposal uses the same existing target/order/authority checks and atomic native undo.
If a target changes after preview, drop stale findings and refuse the whole proposal. Accept a live proposal
once. Job and Session remain separate templates on the shared reducer runtime. Job owns bounded pages and
private staged chunks with host cursor and cancellation. Session owns bounded state across host event turns.
The host retains grants, revision checks and adoption on every entry. No new permissions.

Named offers below are candidate binding descriptions, not SDK syntax or existing route qualifications. The
witness credits only the described task slice. One less-general entry must fail the stated boundary or test.

| Rung | Audited task slice | Named host offer required | Decisive witness |
|---|---|---|---|
| Declared | PR020 pinned title asset and exposed timing fields | FilmCraft pinned asset and declared parameter exposure | Save two instances of the same asset with different exposed timings; reopen with both values and their asset pin. Asset browsing and editable clip placement belong to the broader session task. |
| Recipe | PR071 spread thresholded highlights with separate gain and radius | FilmCraft pre-Motion Rec.709 associated Image; pinned bright, blur and light; explicit Halo | Hold spread fixed and vary gain on a white patch. The adjacent value changes monotonically before finish while the crop stays fixed. Vary radius with gain fixed and sample another position. No runtime or product parity credit. |
| Node | PC030 ordered dither slice of halftone/dither | PhotoCraft canvas-anchored Image tile with absolute coordinates and checked output | Mid-grey with a two-by-two threshold cell has alternating outputs. Shift tile origin by one pixel without shifting the document; the full output remains equal. A tile-local pattern restarts and fails. |
| Snapshot, findings | AE100 preflight for misspellings, solo and mute | EffectCraft stamped text and layer flags projection, bounded Findings | Input typo and separate solo/mute flags return distinct findings on their targets. Change flags/revision before delivery and drop the report; write authority was never supplied. |
| Snapshot, optional proposal | AE060 change selected key times in one edit | EffectCraft stamped selected keys and typed retime proposal | Select two keys in reverse order and ask for stack/host time order explicitly. Invalidate one key before Apply, expect neither write. On fresh Apply expect both moves and one Undo. |
| Reducer, Job | AE065 union crop over a clip/layer duration | EffectCraft bounded alpha pages, private extent chunks and guarded crop adoption | Two sample pages have disjoint nonzero bounds. Complete yields their union once. Cancel after page one, then deliver page two; no crop changes. |
| Reducer, Session | AE075 local subtitle rows and overlap fix | EffectCraft stamped subtitle rows, local event turns and guarded timing proposal | Change two overlapping local rows over two turns; disable before acceptance and observe zero timeline changes. Pasted-link retrieval is out of scope. |
| Program | PR081 prepare and carry dereverb audio state | FilmCraft prepared sound block offer with serial reset/discontinuity | Drive an impulse over a block boundary, then seek and resume. The tail spans contiguous blocks and reset clears private state. A point or stateless block routine loses the tail. |
| Gap | PR063 two-shot wipe with a chosen third video track | FilmCraft qualified pre-Motion third-track read at the same declared clock and space, unavailable in this cut | Admit two valid shot inputs plus a designated third with a distinct marker. Missing third offer refuses before rendering. Substituting either shot fails. |

### Sample count and disputed slice boundaries

Adopt R28b’s secondary **17 job / 7 edit / 7 session / 1 marks** split (counts) for the 32 sampled TSV
Reducer rows as a record of author burden. This is the nonblind sampled split, without runtime or full-task
credit. The blind reading was 13 job / 7 edit / 7 session / 1 marks among 28 blind Reducers. The original
39/60 agreement count refers to basic TSV versus blind full task, not to this revision. AE100 is the sole
global reassignment in this packet, taking the basic counts from 145 Reducer to 144 Reducer and 1 Snapshot.
The sample Edit bucket now fits the same Snapshot template. This packet does not extrapolate a count for
Snapshot edits across all 300.

| Sample bucket | IDs from sorted unique case set |
|---|---|
| Job | AE005 AE015 AE025 AE045 AE050 AE065 PC011 PC021 PC081 PC102 PC107 PC112 PR015 PR025 PR045 PR056 PR076 |
| Edit | AE055 AE060 AE085 PC056 PC066 PR010 PR103 |
| Session | AE070 AE075 AE080 AE090 PC061 PC076 PR005 |
| Marks | AE100 |

| Disputed boundary | Credited slice, named offer and witness |
|---|---|
| PC005 | Recipe candidate for **supplied** homography, with PhotoCraft bounded canvas warp and Clear. A marked corner maps to its supplied destination and an outside tap is clear. Full volume correction remains unproven: straight architecture must stay aligned while off-axis nonplanar shapes get a different correction. A homography-only result can pass the corner test and fail that probe. |
| PC042 | Recipe slice uses a supplied grade/curve on PhotoCraft canvas Image. Two supplied different curves give different mid-grey values. Exploration additionally needs event state and private preset audition on the same input; cycle twice, discard without document edits. Keep Session as the blind full-task result. |
| PC012 | Recipe slice uses a pinned leak plate, PhotoCraft canvas Image with Clear outside that plate, and explicit Halo for light coverage. Probe just outside the mapped plate and a clear pixel reached by valid light. Clear bounds the source; Halo governs coverage on application. Film stock/bokeh parity is outside this witness. |
| AE075 and PR020 | Use the local session and declared preset witnesses above. Network retrieval stays a gap, and full browser-driven editable placement still needs a FilmCraft offer and a separate fixture. |
| AE080 and PC081/PC102/PC112 | The secondary sample split counts local toolbar state or job-shaped transforms. Arbitrary script invocation and named DDS/KTX/BCn, OpenType and editable SVG I/O are unqualified gaps, as the blind review records. A transform-only demonstration earns no credit at those boundaries. |

Owner: kit lead with PK-FIRST author before PK-GUIDE; each host lead verifies supplied offers. The named probes
are proposed; D28-O1 remains open for untested and unaudited Recipe claims. R28b’s broader case judgments stay
at their input evidence levels.

## Scaffold and linear invert

Generate Craft.toml with the required owned ID and metadata; Cargo.toml, Cargo.lock and rust-toolchain.toml
with pins; src/lib.rs with entry/recipe; tests/reference.rs with independent expectations. The author edits
src/lib.rs only on this walk. Glow's authored lines are control attribute, sigma field, threshold call and
output expression. It uses typed pixel σ 24 in [0,200], straight luminance ≥ .8, canonical associated sampled
Gaussian XY with clear exterior in the denominator, then gain 1 with Halo cropped to the saved rectangle.
Invert starts as grade with negative unit diagonal and unit-white offset, preserving alpha. The optional
point lesson maps straight RGB to 1−RGB through a checked view. Label both lessons
“Linear invert”. PhotoCraft code 128 under an opaque U8 sRGB binding decodes to .2158605, inverts to
.7841395 and stores code 229. Native Invert complements the stored code, yielding 127 (arithmetic).
The lesson’s expected alpha is the original coverage. Native evidence is
plugins-photocraft/crates/compose/src/adjust.rs:128 and plugins-photocraft/crates/raster/src/lib.rs:492.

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

```rust
use craft_plugin::prelude::*;
fn invert(source: Image) -> Result<Image> {
    Ok(source.grade([[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]], [1.0; 3]))
}
craft_plugin::plugin! {
    effect "invert" => invert;
}
```

```rust
use craft_plugin::prelude::*;
fn invert(tile: PointTile) -> Result<()> {
    tile.map_straight(|[r, g, b]| [1.0 - r, 1.0 - g, 1.0 - b])
}
craft_plugin::plugin! {
    point_effect "invert" => invert;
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
file to picture (count 13 overall with an eligible, content-ready target or a staged sample). For a fresh
white PhotoCraft Background, adding a dark stroke to the same walkthrough counts one action each time
the run begins with a new blank canvas, assuming the brush is ready. Independent reference results gate pack.
Recipes need zero guest copies.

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
O-012 and P-016 as proposal changes before first freeze. Run the Adobe RGB and
locked Background cases above as independent controls. Registered colour approximations, sink coverage,
no-plugin regression, performance, revision continuity and fresh author testing are outstanding. All three
editors remain unqualified.

## Disposition of RV-PK-FIRST required changes

| Required change | Status | New text and test | Owner and phase |
|---|---|---|---|
| 1 PhotoCraft colour and staleness | Closed in design | “Resolve the session’s ColorState::document_profile(doc). Qualify its exact digest and pixel format against the registered pair. Bind digest and provenance, then re-resolve at Apply. An unregistered working RGB blocks. A changed binding invalidates the preview.” B1/B2 and tagged control below. | PhotoCraft adapter, first freeze |
| 2 PhotoCraft Background and sample | Closed in design | “Admit the Background with position unchanged. For transparency lock require post-mask alpha equality and original stored alpha words. Stage only after an explicit sample action when no raster target exists.” B5 and positive visible-halo control below. | PhotoCraft adapter, first freeze |
| 3 Exact refusal/stale texts and rung evidence | Closed in design | The selected placement views give literal BLOCKED/STALE text and repair for each editor. The ladder links a task slice, named offer and witness per rung, with the sampled 17/7/7/1 split explicitly adopted and disputed scope recorded. | Kit lead with author, before PK-GUIDE |

Additional verdict changes applied: native FilmCraft reduced-demand gloss fixed and bytes shown for half demand.
Short inspect capped at four lines with expandable sweeps. Marks/edit use one Snapshot template. The lesson
names linear invert and compares PhotoCraft native code. The vote distinguishes the colour and target choices.
The default return vote retains exact-only admission as its recorded alternative, as the packet vote format
requires. This alternative is out of the proposed workflow.

The originating review flagged 90fa4ffddac2185e in its prior dispatch. This revision’s dispatch explicitly
identifies e3880673b484dd48, and the digest matches the reviewed bytes. The older digest was not substituted.
The recommendation is ready for a design vote. Installed qualification and release remain blocked.

## R28b replay re-run

| R28b item | Current verdict | New evidence |
|---|---|---|
| Req 1a default Glow paths | Closed in design | Pinned table, placement and lock/profile rules define one CPU route per editor. |
| Req 1b refusal and repair separate from sample | Closed in design | Exact BLOCKED paths and sample availability in placement inspect. |
| Req 1c qualified | Open, installed check | No editor was run; owners owe real target receipts and correct rendered output. |
| Req 2a stateless marks/proposal | Closed in design | Shared Snapshot entry, separately scoped findings and proposal witnesses. |
| Req 2b separate Job and Session templates | Closed in design | Different author state/cursor shapes, shared adoption, negative fixture per shape. |
| Req 2c task slice, offer and witness | Closed in design | Ladder table and explicit 32-row sampled split, D28-O1 stays open for executable proofs. |
| Req 3a short verdict plus full receipt | Closed in design | Four-line short views and separate expandable Binding details. |
| Req 3b real first application counted | Closed in design | Four eligible placement actions with Apply, one extra counted native stroke on a blank Background with brush ready. |
| Glow/invert verdict | Closed in design | Linear invert first, fixed alpha, distinct native example, counts preserved. |
| Mistakes verdict | Closed in design | Binding catches colour mismatch. Wrong explicit selection order can pass. |
| Ladder verdict | Closed in design | Separate scope and proposed witnesses for PC005, PC042 and the other named disputes. |
| Inspect verdict | Closed in design | Provenance, route, preview producer and actual ledger specified; FC half-demand byte arithmetic visible. |
| Limits and release verdict | Open, installed check | Independent recheck and actual editor/downstream qualification still owed. |

Count: 11 closed at design level, 2 open for installed or release evidence, 0 words-only.

## RV break replay

| Break | Before → revised (design walk) | Replay and deciding observation |
|---|---|---|
| B1 untagged Adobe RGB | Wrong → refused | Set working RGB to Adobe RGB, New leaves no ICC tag, resolver identifies Adobe RGB; registry currently proposes only sRGB U8, so BLOCKED with named repair. No sRGB label, pixels or tag written. |
| B2 working RGB changes after Try | Wrong → refused | Preview in factory sRGB, change to Adobe RGB before Apply. Re-resolve before use at adoption; digest differs, STALE; refresh then BLOCKED. Embedded sRGB control continues to bind embedded sRGB. Undo/history stay untouched on refusal. |
| B3 EffectCraft double finish | Same → same | Finish output already encodes bounded integer levels; legacy re-quantizing those changed pixels gives the same codes at the stated levels. Bypass remains required to protect original native words on unchanged paths. Verify CPU success branch cannot enter legacy quantizer. |
| B4 FilmCraft half producer | Same, incomplete ledger → same | UHD normalized RGBA f32 full 3840×2160×16 = 132,710,400 B, direct half output 1920×1080×16 = 33,177,600 B. Show 4× decoded surface payload and one separate reduction. An alternate native proxy still refuses. |
| B5 PhotoCraft Background | Refused → admissible | Select sole factory raster Background, then Try and Apply once. Halo alpha 1 remains 1; stored code 255 remains 255; layer count stays 1. White saturated content alone cannot show a halo. Repeat with a dark mark or prepared test pattern and check visible halo, same layer, Undo. Pixels/all lock and an alpha-changing result are refusal controls. |
| B6 invert intent | Wrong intent → same defined result, explained | For opaque U8 sRGB code 128, decode .2158605, invert to .7841395, encode ≈.8983441, round to 229. PhotoCraft native stored-channel inverse gives 255−128=127, difference 102 codes. Keep one authored expression. |
| B7 cancel staged sample | Same → same | Cancel after private staging; no native layer or clip remains. A successful fresh Try/Apply makes one native history transaction, removable with one Undo. |
| B8 FilmCraft mask domain | Same → same | Outer Mask .5 between P red opaque and P blue with alpha .2 gives (.5,0,.1,.6). Stored straight mix yields (.3,0,.3,.6) after association and fails. Apply once before downstream Motion. |

Count: 6 same or now admissible under the proposed contract, 2 intended refusals, 0 wrong in the design walk.
The invert row addresses a tutorial expectation. It preserves the numerical distinction from the native action.
No design prediction has been exercised in an installed editor.

## Vote sheet

| Decision | Choose | Alternative | Only an installed editor can settle |
|---|---|---|---|
| Default return | Visible AM1 integer finish, unchanged native words bypass, registered rounded changed float returns | Exact-only admission, with 151 of 214 exact-only refusals in the label proxy | Actual reload, clipping, signed zero, hidden paint and Undo |
| PhotoCraft colour source | Session document profile with exact registered pair, digest and revision check at Apply | Fixed sRGB assignment for untagged RGB | Adobe RGB refusal, stale after working-space change, tagged control |
| PhotoCraft first target | Background raster Apply under alpha equality; sample only by explicit Try when no raster exists | Refuse every locked target and stage a sample | One Apply on Background, unchanged stored alpha and layer count, correctly visible halo on contrast |
| EffectCraft finish | Registered integer finish replaces legacy quantize on the qualified route | Retain a second native quantize pass | Byte equality on changed levels and preservation on unchanged paths |
| FilmCraft half preview | Full canonical CPU source and charged area reduction | Qualify native reduced decode as a separate producer | Actual edge picture and producer costs at half/full demand |
| Signal and graph | AM1 Image, Halo with saved crop, clear border and exact graph/finish pins | Substitute native operations | Equal graph results at equal demand, reload from pinned revision, withdrawn revision refusal |
| Authoring templates | One Snapshot findings/proposal shape, plus Job and Session templates | Separate snapshot templates for findings and edits | Stale marks discarded, guarded proposals adopt once, cancellation and native Undo |
| Inspect | Four-line verdict and repair, expandable Binding details | Eight-line initial view | A fresh author reads the real profile, route and budget and completes the repair |
| Invert lesson | Label linear invert and show native difference | Label only “Invert” | Fresh author correctly predicts the 8-bit result |
| Readiness | Vote on the design, keep qualification and release on installed proof | Credit preview or proposal counts as delivery | Real output in each default editor and downstream sink, including negative fixtures |
