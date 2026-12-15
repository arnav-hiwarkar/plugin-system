# PK-GUIDE-r8b · Make a first private Glow preview

15 December 2026 · PK-GUIDE-r8b · GPT-6.3 Astra Medium · Mac
source reading and arithmetic only; nothing built or run.
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · kit 7c9c70be34e1.
r8 37a6eb25c2987d65 · AU9 a170b01fc8fd8a0a · r5c e461c227e64b79f4 · E01 daa9f3c162b51ecb.
VB1 4c2790d6d32f8426 · signed VB2 a908d0dcc1f6d2d8 at f383f19.
All references to D1–D4 below use SIGNED VB2 f383f19. Both leads adopted E01 in V11 at 300852f.
Full input digests follow the edit list. The guide and SDK are proposals for bucket A.

Use one local package to preview Glow in EffectCraft, FilmCraft and PhotoCraft. Finish the first walk with
Cancel in each editor. This walkthrough describes a proposed private preview.

## Step 1. Write Glow

Use a configured local Craft plugin kit and an editor build explicitly cleared for this private Try. Ask
the kit maintainer for a cleared toolkit build and the editor maintainer for the build cleared for
this route. Build IDs and owner clearance are pending. Start only when both maintainers identify the cleared pair.
All Glow CLI examples, on-screen labels, messages, entry paths and focus behavior below are new and unverified.
EffectCraft’s project colour controls are the existing labels. If a command or offer is missing, stop and report
the build and step to the relevant maintainer.
At kit 7c9c70be34e1 all five author verbs are absent (count). Stop before scaffold.

Run the scaffold command with a package ID in a namespace you control. If you control the domain
`rimstudio.example`, for example, the dotted ID would be `example.rimstudio.soft-rim`. Substitute the
reversed labels of your own domain and your own project name. Use lowercase ASCII letters, digits, dots,
hyphens and underscores, with at least two dotted segments and letters or digits at both ends of every segment.
The kit limits IDs to 64 bytes and reserves
`ai.storyteller.`, `org.storytold.`, `io.github.storytold.`, `com.artcraft.`, `ai.artcraft.` and
`com.getartcraft.`. If you lack an author-controlled namespace, stop before scaffolding and ask your team
for one it controls. If none is available, this walk has no supported ID to use. Keep the ID for later
builds of this same plugin and choose a different ID for a different plugin. The naming rule is local.
A package digest is a fingerprint of the packaged bytes.

```text
craft-ext new glow --id example.rimstudio.soft-rim
```

Enter the project root printed by the scaffold. If the path contains spaces, quote or escape it for your shell
so it reaches `cd` as one argument. Keep the generated `Craft.toml`, which has no colour key,
and its pinned reference harness. The scaffold supplies the entry `glow`, the initial version and the
toolkit pin. Edit and save only `src/lib.rs`. The count is 13 nonblank lines, nine generated and four
authored. Write the attribute, field, bright step and return.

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

`Inputs` supplies the Strength control. Strength is unitless, with default 1 and inclusive range [0,1].
`Image` names a recipe node at compile time. It holds no pixels. The host binds the source in
associated linear Rec.709 D65 binary32 RGBA. Bright keeps
positive-alpha pixels whose straight luminance is at least .8. Blur uses fixed sigma 24 stored pixels
at full demand, or sigma 12 evaluation pixels at even half. Taps outside the frozen raster are clear
and still count in the full denominator. Halo crops to that raster. At zero strength, full demand keeps
the original pixel words at the recipe output. Even-half demand returns the validated reduction.
With any positive strength,
Glow adds strength times the spread RGB. Coverage is source alpha plus (1 − source alpha) times spread
alpha. For example, on a clear pixel with spread (.4,.4,.4,.5), strength .5 gives (.2,.2,.2,.5) before the
native finish (arithmetic). A separate saved-sigma example has its own schema.

Build checks the recipe as a fixed list of host operations. The host runs those operations on the selected
source. The recipe needs no file, network, document-edit or conversion grant.

## Step 2. Build, check, pack and inspect

From the project root run these commands. Stop on failure.

```text
craft-ext build
craft-ext test --expect glow-a
```

Before packing, copy the complete line from your intended passing test. It contains the full SHA-256
(64 lowercase hex digits), one space and the exact schema ID. Keep the original output for all three
editors. If you lose the line, stop and use the recovery instructions below.

```text
craft-ext pack
craft-ext inspect <artifact>
```

New and Pack each print only a bare absolute path followed by LF. Build writes nothing to stdout.
Test prints the pair followed by LF only after commit. Inspect prints four LF-terminated lines for Glow (count).
Refusal before output exits nonzero with empty stdout. Stderr begins with `BLOCKED — <reason>. <repair>.`

Pack checks the whole grammar and lowers the fixed recipe again from the source frozen at Test.
Test freezes the exact Build input that produced the staged package, even if you edited the live file meanwhile.
Missing frozen input or any byte difference from the tested package blocks publication. Under the project
lock, Pack verifies a copy of the committed tested bytes and publishes it atomically.
Build and test again to include later edits.
Type the path pack printed for `<artifact>` so the passing line stays on your clipboard.
If the path contains spaces, quote or escape it for your shell so Inspect receives one argument.

`glow-a` checks the .8 tutorial. The pinned harness compares the pre-finish words with independent
expected words. This first preview accepts only the .8 cutoff (binary32 `0x3f4ccccd`). At full demand
and strength 1, use the centre of an opaque neutral .85 linear patch more than 72 stored pixels from
its edges (arithmetic, 3 × 24). A .8 build blooms to about 1.70 per RGB channel and a .9 build stays at
.85. Alpha stays 1. The harness checks inclusive equality at the cutoff separately. The clipped preview
can hide the intended magnitude. This pixel check and the test-result comparison serve different purposes.

Inspect reads the supplied package. Angle brackets stand for the actual values.

```text
UNBOUND — Open this package Off in Plug-ins for review. Use your successful test line.
ID <id> · version <version> · entry glow · digest <digest> · SDK pin <sdk-pin>
Schema <schema-id> · Strength f32 = 1 [0,1] · threshold 0.8 white · fixed sigma 24 px · cropped Halo
Recipe finish: exact, EC255, PC255 · Current source only · no extra grants · no guest calls
```

Check ID, version, entry, toolkit pin, Strength schema and cutoff. For the same reference package you
will use in all three editors, verify that Inspect lists `exact`, `EC255` and `PC255` under **Recipe finish**.
If a finish is missing, stop before Enable and obtain the intended reference package. A package that
lists only `exact` is valid and can use the eligible FilmCraft route. It cannot use EC255 or PC255.
Target, bound finish and bound cost stay pending. UNBOUND describes the supplied file. Keep the sealed
file and the separate passing test line. Continue to Off review.

Missing or invalid input starts with BLOCKED and gives a reason and repair before any path or identity.
Inspect exits nonzero. Example first lines

```text
BLOCKED — Artifact is missing. Check the printed path and inspect the existing file.
BLOCKED — Artifact is invalid. Choose an intact package and inspect it again.
```

### Recover the intended build A

**E01 adopted in signed V11**

> Keep independent evidence of the original successful test’s full SHA-256 and exact schema ID outside
> the build slot and export. Never retest the retained slot. Never fill the expected line from Inspect,
> the editor’s actual values or a new test. A Match belongs only to the same unchanged review.
> A new import opens Off with an empty field. Paste the original line and check both fields again.
>
> If you lost the clipboard, recopy the complete line from the original successful test. If you lost
> that output too, use the original line and immutable package from a previously matched review if
> the editor provides a recovery route. Use a known intact export or a verified copy. Check its full
> digest and exact schema against the original line, then inspect it and repeat Off review.
>
> If you cannot recover the original package this way, restore the intended source and its pinned
> SDK, toolchain and build inputs. In a separate project copy or with exclusive build access, build,
> test and copy the new passing line. Compare both fields with the original passing pair if you have it.
> A missing original field or different value blocks exact recovery. For a new private preview, use
> the fresh intended build and its own line. Pack, inspect and repeat Off review for that build.
> Keep migration unavailable until exact A recovery is demonstrated. If the intended source or pins
> are unavailable, stop the rebuild.
>
> Only repack if the kit can keep the exact eligible tested snapshot selected by the original pair
> through verification and publication. If pack can only take whichever build is latest, use a verified
> copy or the intended-source repair. Never retest the slot to make it eligible.

> An intact tested snapshot alone cannot repair a damaged export. Use an intact verified copy if you
> have one. To pack again, keep the original passing line and verify the eligible snapshot against
> both values. Pack must also pass its required source check and any required exact replay. If that
> check fails, use the intended-source repair. Inspect any successful copy and keep the original line.

Pack requires the source frozen at Test and exact byte replay. Editor retrieval still needs qualification.
Never retest a retained or overwritten slot to recover A. Exact recovery needs verified bytes matching
the original full digest and exact schema retained independently. Without both fields, start a fresh
review with the new intended build and its own line.

## Step 3. Match the test result, select the target and enable the build

In each editor, use **Inspect local package…** in **Plug-ins** or drop the sealed file into **Plug-ins**.
Keyboard access to this proposed picker and its return to review are unverified in every editor.
Use prepared documents for a keyboard walk. In each target below use a vertical opaque white edge
against black, with the dark side on the right. Prepare it before starting the walk.

Keep the imported build Off, including in development. Read the ID, version, entry,
toolkit pin, actual digest and schema. Check the recipe, cutoff, Strength, operations, static work and
access. For positive Strength expect five base sweeps (count) before native costs. Target, bound finish
and bound cost are pending in this review. The editor review wording for these fields is pending.
Stop if a required field is missing or the recipe is unexpected.
Paste the complete intended passing line yourself into **Successful test result** in each new Off review.
The editor compares both values with its immutable import. The field starts empty. The editor never
fills it from the import, local passes, Inspect or a handoff. A match expresses intent only.
Manual paste is the signed design default. The owner may change it. Every local Enable requires a
current Match, including direct activation, queued requests and development.
Keep the test line as your expectation. Pack, Inspect and the editor describe the artifact they see.

- **Missing test result. Paste the complete line from test.** Replace incomplete or malformed input.
- **Mismatch. Check the tested package and test result.** Stay Off and follow Step 2 recovery. Repeat
  review with the original passing line for exact A or the fresh intended build's own line.
- **Match. Still Off.** Check the finish list below before selection. Repeat review after replacement or reinstall,
  including identical bytes. Each editor grants permission separately.

Missing, malformed or unequal input keeps Enable unavailable, including through direct activation.
If you lose the clipboard, follow Step 2 recovery. Keep the intended test output separate from the file.

While Off, check that **Recipe finish** still lists `exact`, `EC255` and `PC255` for the reference package.
If a finish is missing, keep the build Off for this walkthrough and return to Step 2. A pending target
at this point is normal. After Match and the finish check, select a target below using native controls.
If none qualifies, stay Off. Selection is your action. Glow has no access to that source while Off.
In PhotoCraft, review Off, select the Background, Enable locally, then choose Try Glow after checking
the offer. Paint the optional stroke between selection and Enable. Selection prepares the native target.
Use the binding checklist at the stage each check is available.

| Editor | Select this target | Check this binding on the offer and in the Try result |
|---|---|---|
| EffectCraft | Select an existing plain raster layer in an 8-bit test project. Set **Working space** to **None** and turn **Linearize working space** and **Blend colors using 1.0 gamma** off. Use an opaque white edge on black. Check the separate **Working gamma** setting. | The source is the fixed layer rectangle at the effect slot before padding. Check effective Working Gamma 2.2, any differing stored value, and the approved sRGB D65 pair and EC255 finish. EC255 encodes to sRGB, rounds alpha first and caps associated RGB at the rounded alpha. Adjustment layers require separate qualification. |
| FilmCraft | Select a real video clip in a plain SDR Rec.709 sequence with wide gamut off. Use verified original full-size media with proxy, interpolation and partial effect masks off. Park on a frame with an opaque white edge on black. | Read the eligibility metadata and expected original-media binding on the offer. During Try the editor checks the actual decoded full CPU frame, producer, observed PTS, indexed occurrence and dimensions on both fetch paths before Motion. The result returns exact associated linear float. At even half it fetches the full original and area-reduces before Bright. |
| PhotoCraft | Select an editable, opaque RGB U8 Background with built-in sRGB on a full-resolution canvas with square pixels. Clear any partial selection. If it lacks a dark edge, paint a broad black stroke across the white Background before Enable. This is a normal document edit. | Check the consumed profile and its digest. The editor uses the embedded profile if present, or the actual working RGB profile for an untagged document. Check position and transparency locks. Full or pixel lock blocks. The editor checks transparency lock before storing and verifies the scratch reload. PC255 writes straight encoded RGB, clipped and rounded without dither. |

If you choose Enable after Match without a Background selected, PhotoCraft stays Off.
**Select Background, then choose Enable.** Selection alone leaves Glow Off.

After selecting the target, choose **Enable** locally for this reviewed import. Denial leaves it Off
without pixel access. In this proposal the **Try Glow** offer or named refusal and its **Details** first
appear after approval. Read **Editor policy** on that offer before activating Try. Until reservation,
the editor can check eligibility metadata only. The actual decoded frame and return checks happen during Try.

| Editor | Recipe finish visible while Off | Editor policy visible on the target offer |
|---|---|---|
| EffectCraft | EC255 declared | EC255 approved |
| FilmCraft | Exact associated linear float supported | Plain SDR Rec.709 eligible. No integer finish approval needed. |
| PhotoCraft | PC255 declared | PC255 approved |

Recipe finish and policy are visible without Details at their respective stages. If approval or eligibility
is missing, stop and ask the editor maintainer for a qualified route. A named finish confirmation at a
later Apply is a separate choice. Native menu paths for gamma, media verification and locks are unverified.

## Step 4. Try Glow

Check the target offer at Strength 1. Read the verdict, action, target, crop and binding. Before Try,
look on the offer or expand **Details** for finish, access, estimated work and peak live bytes. In
PhotoCraft also check profile name, digest and locks there. Close Details before Try. Stop if a required
readback is absent. The visible summary has a proposed four-line cap.

Activate **Try Glow** to start immediately. The editor rechecks target, finish, policy and budget
before reading pixels for Glow. Check the actual binding again on the result.

Pending means the current request is working. A ready verdict identifies the target and finish after
the picture appears. At the white edge, look for light spreading onto the dark side inside the crop.
On the prepared edge check just right of the boundary. In PhotoCraft at full demand, look for light
on the black side just inside the painted stroke’s edge. The centre of a broad stroke can stay black.
If the editor reports ready
but the picture looks unchanged, check the frame, Strength and source contrast. A source entirely below
the .8 straight-luminance threshold can deliver an unchanged picture. BLOCKED gives a reason and repair.
If the qualified control offers it, compare Strength 1 and 0. At zero the recipe keeps the original
pixel words at full demand and returns the validated reduced picture at even half.

Each Try evaluates fresh with one bounded CPU worker, one fixed partition and one request in flight.
The editor checks the binding before any upstream source lookup it uses. A changed binding ends a pending Try as
stale. After accepted presentation, invalidation clears
the displayed picture and preserves the settled outcome.

### Keyboard entry and return · unverified in all three editors

The signed walk names Enable, Try Glow and Cancel. Select a native target before Enable. Activate Try
Glow separately, then use Cancel to leave the preview. No signed shortcut or focus destination is given.
For each editor the keyboard route into Plug-ins, file selection, return to Off review, test-line paste,
target selection and return to Glow, Details close, Cancel return and fallback still need verification.
Use the prepared edge to avoid painting. Stop at the first unreachable control or unknown return.
Record the editor, last focused control and missing action. Do not assume Escape, Enter or a Tab order.

## Step 5. Cancel or follow the named repair

Choose **Cancel** in each editor. If Cancel wins while the Try is pending, no picture appears.
After the first accepted present, dismissing the preview clears the view and keeps that Try's successful
outcome. Both leave the document and Undo untouched. The PhotoCraft stroke remains.

**Optional Disable exercise.** Cancel leaves approval in place. To revoke it, open **Plug-ins**, choose
**Disable** for this reviewed import and check that Glow reads **Off** in this editor.
To check revocation during Try, choose Disable while a preview is pending or visible in separate trials.
Check the status below for the original target. A pending preview that loses to Disable never appears.
An accepted preview clears and keeps its settled outcome. Neither case adds an Undo entry.
The control label and focus return still need verification.

When a binding changes, the signed panel reads **STALE — The Glow binding changed. Choose Try Glow again.**
Check the changed target, time or profile in Details. Select an eligible target and start a fresh Try.
If approval is revoked, repeat Step 3 with the intended passing line and start a fresh Try. A new approval
never restarts the old request. The current status location after return is unverified.

X7 after accepted presentation and committed clear (VB1 row 5)

> Attempt 7. Approval revoked. Preview for Test image cleared. Review this build.

XP7 when Off wins before accepted presentation (VB1 row 5)

> Attempt 7. Approval revoked. Preview for Test image did not appear. Review this build.

Both use the target frozen by that Try. A skipped Ready update leaves the present-first result unchanged.
Exact Working, Ready and pending stale cause wording is pending.

| First line or refusal cause | Author action |
|---|---|
| **BLOCKED** — Glow needs an existing eligible raster target. | Select the layer, clip or Background in the target table. If Try is unavailable, start with selection. |
| **BLOCKED** — This Glow build is Off. | Repeat Step 3 using the intended passing line. Denial and replacement each need a distinct reason. Their exact approval wording is pending. |
| **BLOCKED** — Glow requires the registered EC255 finish and effective Working Gamma 2.2. | Read the failing setting. On the test project with Working space None and both switches off, choose **Working gamma → 2.2** if needed. Retry and verify effective 2.2 and EC255 in the offer. A different stored gamma alone can still be eligible. If the offer still lacks either check, stop and ask the EffectCraft maintainer. |
| **BLOCKED** — The selected frame is a proxy, or the original frame could not be verified. | Read the specific cause and named frame. Use verified full-size original media without proxy, interpolation or partial mask. In Details, expect the applicable bind code: TEMPORAL_UNAVAILABLE, LINKED_AUDIO_UNAVAILABLE or PICTURE_UNVERIFIED. Exact cause and repair wording is pending. |
| **BLOCKED** — Glow needs an unmanaged 8-bit project with linearization and gamma blending off. | Use the EffectCraft test settings and verify effective 2.2 and EC255. |
| **BLOCKED** — Glow needs plain SDR Rec.709 with wide gamut off. | Use a verified SDR Rec.709 clip in a plain SDR Rec.709 sequence. Check the original frame separately. |
| **BLOCKED** — Glow cannot resolve working RGB for this untagged document. | Choose a test document with embedded built-in sRGB or select built-in sRGB as working RGB and retry. |
| **BLOCKED** — Working RGB for this untagged document requires an external file. | Choose a built-in sRGB test document. The editor cannot open the file implicitly. |
| **BLOCKED** — Working RGB is unsupported for Glow on this untagged document. | Check the resolved name. Use built-in sRGB and retry. |
| **BLOCKED** — Glow cannot read the embedded RGB profile. | Keep the original and choose an eligible RGB U8 Background with a valid sRGB tag. |
| **BLOCKED** — The embedded profile does not match the document mode. | Use a matching sRGB RGB U8 test document. Duplicate before deliberate profile repair. |
| **BLOCKED** — The embedded RGB profile is unsupported for Glow. | Check the resolved name. Choose a built-in sRGB RGB U8 test document. |
| **BLOCKED** — The Background has a pixel lock, full lock or partial selection. | Read which condition failed. Select an eligible Background or clear the partial selection. An alpha, hidden RGB or scratch reload failure needs its actual cause in Details. Exact cause and repair wording is pending. |
| **BLOCKED** — The required integer finish is unavailable for this recipe. | An exact-only recipe can use the eligible FilmCraft route. For EC255 or PC255, use a kit-generated build with the required declaration on an editor route with approved policy. |
| **BLOCKED** — Glow needs <need> <need unit>, limit <limit> <limit unit>. | Choose a smaller eligible source if the named cap supports that repair. A small view still needs the full parent. For other caps, read the reason in Details. Exact per-cap wording is pending. |
| **BLOCKED** — Preview unavailable. | Read the actual failed host check in Details. Use the named repair or stop. The signed unguardable-recipient reason is “Cannot guard Glow preview.” Changed binding, refused handoff, missing build and proven presentation failure need their own observations. Exact host cause and repair wording is pending. |

Unbounded-cost wording adopted in VB1 row 5

> If the editor cannot bound the work, open details for the reason and any known resource.

Refusal, revocation, cancellation and staleness that win before the first accepted present leave zero
result handoffs and zero Undo steps. When losses coincide at pending settlement, revocation takes
priority, followed by cancellation and staleness. A later loss leaves the settled outcome in place.
After presentation, invalidation or dismissal clears the displayed preview and preserves Ready.

## When the file you open differs from the build that passed

**Strict same-version fixture · withheld pending genuinely valid same-metadata Y.**

Suppose your .8 build A passes. Keep A’s test line and pack A. Before inspect and import, the file at
the printed path is replaced with valid .8 build Y. Y has a different package digest. Its ID, version,
entry, toolkit pin, cutoff, Strength schema, operation versions and finish summary all match A.
Inspect can show UNBOUND because Y is valid. Use the same Off review you would use for A.

| Editor | A with A’s passing line | Y with A’s passing line |
|---|---|---|
| EffectCraft | Import Off, review and paste. On **Match. Still Off.**, select the admitted unmanaged U8 raster at effective gamma 2.2 with approved EC255. Enable locally and Try. | Same import, review and paste. **Mismatch. Check the tested package and test result.** Enable is unavailable. Glow never reads the test raster. |
| FilmCraft | Import Off, review and paste. On **Match. Still Off.**, select the eligible original-media clip in plain SDR Rec.709 with exact return. Enable locally and Try. | Same import, review and paste. Mismatch before Enable. Glow never looks up or decodes the test frame for this request. |
| PhotoCraft | Import Off, review and paste. On **Match. Still Off.**, select the eligible opaque sRGB U8 Background with approved PC255. Prepare the dark edge if needed, Enable locally and Try. | Same import, review and paste. Mismatch before Enable or stroke preparation. Glow never resolves or reads the Background for this request. |

After A's first accepted present, Cancel clears its picture and keeps that Try's success settled.
With Y, dismiss or follow the normal mismatch repair in Step 3.
A direct activation command also refuses Y. The copy during test and paste during Off review are part of
the normal flow for both files. The refusal needs no extra author step.
This walkthrough predicts refusal if the editor performs the comparison. Behavior on an installed editor
still needs verification.

## Later, when Apply and saving qualify

The private walk ends at Cancel. For the separately qualified Apply path, start a fresh Try. In
PhotoCraft, duplicate the untreated document after making the stroke and before this Try. Use the copy
for the bake and keep the untreated original open. On a qualified FilmCraft READY offer choose **Apply
Glow** once. For a qualified EffectCraft or PhotoCraft CONFIRM offer, read and confirm the named finish
once for the placement, then Apply. Decline to leave the target untouched. A fresh successful Apply adds
one Undo step. An intervening effective history restore invalidates pending Apply even when the pixels match.

Undo and redo at the same demand. Once durability qualification permits it, save and reopen an isolated
copy. Check that EffectCraft and FilmCraft recover the exact live build and saved strength, and PhotoCraft
recovers the same-size baked pixels, alpha and locks. Ordinary saving needs its own gate. A reopened
document carries no approval. Turn A Off in Plug-ins and reopen. Live A goes inert until exact reapproval,
and a completed PhotoCraft bake remains.

For a qualified writer, a proven switch followed by EIO leaves the new output in place. Report
“Durability unconfirmed” only to the original live, entitled caller. Recheck at send and receipt.
Saved status, Done and follow-up actions require confirmed current publication.

### Migration deferred until exact A recovery is demonstrated

Before building B, preserve A’s sealed export and original successful line separately from B and from the
replaceable snapshot. The line alone cannot restore A. This precaution belongs only to the later exercise.
There is no demonstrated way here to restore exact A alongside B. Do not attempt a live migration yet.

For a later qualified fixture only, change just `white(0.8)` to `white(0.9)`. Use Step 2 with
`craft-ext test --expect glow-b`. Keep B’s own passing line. Look for `threshold 0.9 white` in B’s
Inspect summary and .85 per RGB channel at the .85 probe in the harness’s pre-finish comparison.
The comparison report location is unverified. Stop if unavailable. Repeat Step 3 for B only on that route.
Bucket A rejects .9.

To lift the deferral, demonstrate independent exact recovery without displacing B or assuming joint approval.
In each live editor start with two A occurrences, migrate only the selected one to B and check the other
still identifies A. Undo must restore both A identities and values without restoring grants. Require exact
A bytes and fresh review with A’s line for reapproval. Check unrelated B remains intact. For PhotoCraft
use the untreated original and save a separate bake. Never derive the original from baked pixels.

For a later admitted change with independent expected words, choose a probe grey strictly between the intended
and competing cutoffs in the comparison domain. Use the same opaque full-demand patch and equality check.
For .82 versus a copied .8, .81 predicts .81 versus about 1.62 per RGB channel. For .92 versus a copied .9,
.91 predicts .91 versus about 1.82 (arithmetic). Verify binary32 words and bounds with the independent reference.

## Author effort

One deliberate task includes its readback. The eight shared tasks are scaffold, enter the project root,
edit/save, build, test, copy the passing line, pack and CLI inspect. For each editor count six tasks
for pick or drop, static Off review, paste with Match readback, select, Enable and Try. A picker
includes choosing its file. Extra key presses are outside this task count. PhotoCraft adds a stroke
if its edge is absent. Each Cancel adds one. A Details visit counts once including expansion, read and close.
Optional Disable adds one task per editor including the Off check. It falls outside the walk through Cancel.
Budget, policy and finish readbacks ride the existing tasks. Counts assume a cleared kit,
eligible open documents and any
required brush available. Add setup, parking, changing gamma, removing a partial selection or retries
where needed.

| Tasks (counts) | EffectCraft | FilmCraft | PhotoCraft with stroke | Shared kit once |
|---|---:|---:|---:|---:|
| Through preview, inline checks | 14 | 14 | 15 | 27 |
| Through Cancel, inline checks | 15 | 15 | 16 | 30 |
| Through preview with one Details expansion before presentation per editor | 15 | 15 | 16 | 30 |
| Through Cancel with one Details expansion per editor | 16 | 16 | 17 | 33 |
| Prepared PC edge, through preview / Cancel, inline | 14 / 15 | 14 / 15 | 14 / 15 | 26 / 29 |
| Prepared PC edge, Details before preview / through Cancel | 15 / 16 | 15 / 16 | 15 / 16 | 29 / 32 |

AU7 found r6 usable on paper with a cleared pair and prepared fixtures. Through preview / Cancel, its
inline counts are 14 / 15 for EffectCraft and FilmCraft, 15 / 16 for PhotoCraft with a stroke, and
27 / 30 across all three. Arithmetic is 8 + 6 + 6 + 7 = 27. Three Cancels and three Details visits give 33.
Details after presentation adds only to the later total. The swap reaches refusal at the third local
task in each editor, or task 11 for a single editor (8 + 3). A normal A walk reaches Match at the same
point. Reaching all three verdicts costs 17 tasks (arithmetic, 8 + 3 + 3 + 3).
Zero additional tasks to detect the swap or to check finish membership against r5b. One local approval
per editor. Recopy costs one task. An intended-source sequence from build through inspect costs five
before renewed review (counts excluding source restoration, navigation and retries).
FP1 counts 19 concepts or 17 with port and extent bundled. The broader r5b vocabulary inventory reports
22 EC, 22 FC, 23 PC and 26 across editors. Eleven SDK names are a separate count. These inventories
measure different things. None measures keystrokes, accessibility or time.

## SDK reference · kit 7c9c70be34e1

| Status at the pin | Surface |
|---|---|
| Existing | Extension ID syntax and first-party prefixes, `plugins-craft-extensions/crates/ext-core/src/id.rs:31–65,72–75`. Ownership of the chosen namespace is a guide rule. |
| Existing | Store installs and enables by ID for an app. Install refuses equal versions and adds enablement for each listed app. `plugins-craft-extensions/crates/ext-store/src/store.rs:176–202,235–250`. The unpacker checks member hashes at `plugins-craft-extensions/crates/ext-store/src/unpack.rs:133–170`. |
| New | The entire private Glow surface below, including `craft-ext new glow`, build/test/pack/inspect behavior, `Craft.toml`, prelude, recipe grammar and operations, named finishes, harness, editor match and grant, Try, Details, Cancel, and status projection. `plugins-craft-extensions/Cargo.toml:1–3` uses a wildcard. The pinned crates/ tree contains only ext-core and ext-store at this tree. `plugins-craft-extensions/docs/ARCHITECTURE.md:304,606` mentions pack and test as design. |
| New | The tested-snapshot state, full-package comparison, editor-owned Off review and instance-scoped grant. The existing store path cannot serve this private route. |

All proposed output and control wording below is unverified. Use the qualified toolkit and editor pair
for private runs once the maintainers identify it and authorize the walk.
At kit 7c9c70be34e1, stop before scaffold. All five author verbs are absent (count).

From the project generated by `craft-ext new glow --id <owned-id>`, edit `src/lib.rs`. The template supplies
identity, entry, SDK pin and test harness. Edit the attribute, field, bright step and return (four lines).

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

**Inputs and registration.** The recipe prelude exports `Inputs`, `Image`, `Result`, `Px`, `white` and `Halo`.
The `Inputs` derive accepts the `param` helper. `Image` provides `bright`, `light` and `blur`.
Call `plugin!` through `craft_plugin::plugin!`. The public names total 6 + 1 + 3 + 1 = 11 (arithmetic).
Rust supplies `Ok`. Registration uses public prelude paths.
`Inputs` generates a Strength slider from the finite `f32` field. Its stable key is `strength`, unitless, default
1, inclusive range [0,1]. `plugin!` registers `glow` with one current-source Image and one output. Each Try binds
the symbolic `p.strength` slot. Restore checks the schema ID before the value. The saved-sigma schema has its
own ID. A saved 1 px sigma cannot populate strength.

**Recipe checks and tested snapshot.**
`Image` names a recipe node at compile time. It holds no pixels. The host binds the source in
associated linear Rec.709 D65 binary32 RGBA.
`bright`, `blur` and `light` borrow their receivers. Build and Pack check the complete source grammar,
including registration, field, wiring and literals, without executing the author body.
Accept the shown wiring, declared slot, registered literals and `Ok(image)`. Reject a branch, loop or
`Err(loop {})` with a source diagnostic. `Result<Image>` uses `Infallible` as its error type. The host repeats
the sealed declaration and exact operation-version checks independently before access.

Each project has one immutable tested snapshot at most.
Build stages the final immutable package as untested. Accepting build or test durably retires old success
before work begins. A successful test atomically records the same tested snapshot’s full SHA-256 and parsed
schema after the pinned independent comparisons. It prints the copyable pair only after commit. Failure or
interruption before commit leaves no eligible package. Serialize these steps across processes.
Keep the project lock through Pack publication and success output. A failed Pack alone leaves an
intact tested snapshot eligible. Missing eligibility or ambiguous identity blocks publication.
Pack checks the whole grammar and lowers the fixed recipe again from the source frozen at Test.
Test freezes the exact Build input that produced the staged package, even if you edited the live file meanwhile.
Missing frozen input or any byte difference from the tested package blocks publication. Under the project
lock, Pack verifies a copy of the committed tested bytes and publishes it atomically.
Build and test again to include later edits.
A changed copy or failed check exits nonzero. Recover a lost result using the independent original pair and a
verified copy. When these cannot be recovered, restart from the intended pinned source as in
Step 2. A new test cannot establish the historical pair.

**Pixels.** The host binds associated linear Rec.709 D65 binary32 RGBA. Bright uses straight luminance at
positive alpha and keeps pixels at or above the threshold. Blur uses sigma 24 stored px at full demand
or 12 evaluation px at even half with clear exterior and the full denominator. Halo crops to the frozen
frame. At zero strength, complete admission and source checks, then skip the Glow kernels. Full demand
preserves the original pixel words. Even-half demand returns the validated canonical reduction.
At positive gain `g`, output RGB is
`source.rgb + g × spread.rgb` and alpha is `source.a + (1 − source.a) × spread.a`. On clear with spread
(.4,.4,.4,.5), strength .5 gives (.2,.2,.2,.5) before finish (arithmetic). Coverage jumps from clear at zero.

**Inspect and Try.** From the project root run `craft-ext build` and
`craft-ext test --expect glow-a`. Stop on failure. Copy the full SHA-256 and schema line from the
intended passing test before running `craft-ext pack`. The format is 64 lowercase hex digits, one space
and the exact schema ID.
If you lost the original output, follow Step 2 to recover the original pair or start a fresh intended
build. Type the path pack prints into `craft-ext inspect <artifact>` to keep the line on your clipboard.
If the path contains spaces, quote or escape it for your shell so Inspect receives one argument.

New and Pack each print only a bare absolute path followed by LF. Build writes nothing to stdout.
Test prints the pair followed by LF only after commit. Inspect prints four LF-terminated lines for Glow (count).
Refusal before output exits nonzero with empty stdout. Stderr begins with `BLOCKED — <reason>. <repair>.`

```text
UNBOUND — Open this package Off in Plug-ins for review. Use your successful test line.
ID <id> · version <version> · entry glow · digest <digest> · SDK pin <sdk-pin>
Schema <schema-id> · Strength f32 = 1 [0,1] · threshold 0.8 white · fixed sigma 24 px · cropped Halo
Recipe finish: exact, EC255, PC255 · Current source only · no extra grants · no guest calls
```

Inspect hashes and parses the supplied snapshot. Target, bound finish and bound cost are pending.
The pinned store reader illustrates different container bytes for equal decoded members. It establishes
neither a Glow1 carrier nor a valid strict twin. Compare the complete immutable package digest and exact schema.
For the same reference package you will use in all three editors, verify that Inspect lists `exact`,
`EC255` and `PC255` under **Recipe finish**. If any is missing, stop before Enable and obtain the intended
reference package. An exact-only declaration is valid and can use the eligible FilmCraft route.
It cannot use EC255 or PC255. The editor offers only a declared, registered and approved finish.
Optional `--details` describes operation versions, signal and gain, crop and exterior, access and work.
Bright, both blur axes, light and validation are five base sweeps (count), before native work and peak
live-byte accounting.
A saved-sigma build uses its own schema and Sigma summary. Use `craft-ext test --expect glow-b` and B’s
own passing line only on a later route that admits .9. The private route admits exactly .8
(`0x3f4ccccd`). A well-framed .9 declaration refuses with proposed copy “Expected bright threshold 0.8.”

Missing or invalid input starts with BLOCKED and gives a reason and repair before any path or identity.
Inspect exits nonzero, with these example first lines

```text
BLOCKED — Artifact is missing. Check the printed path and inspect the existing file.
BLOCKED — Artifact is invalid. Choose an intact package and inspect it again.
```

**E01 adopted in signed V11**

> Keep independent evidence of the original successful test’s full SHA-256 and exact schema ID outside
> the build slot and export. Never retest the retained slot. Never fill the expected line from Inspect,
> the editor’s actual values or a new test. A Match belongs only to the same unchanged review.
> A new import opens Off with an empty field. Paste the original line and check both fields again.
>
> If you lost the clipboard, recopy the complete line from the original successful test. If you lost
> that output too, use the original line and immutable package from a previously matched review if
> the editor provides a recovery route. Use a known intact export or a verified copy. Check its full
> digest and exact schema against the original line, then inspect it and repeat Off review.
>
> If you cannot recover the original package this way, restore the intended source and its pinned
> SDK, toolchain and build inputs. In a separate project copy or with exclusive build access, build,
> test and copy the new passing line. Compare both fields with the original passing pair if you have it.
> A missing original field or different value blocks exact recovery. For a new private preview, use
> the fresh intended build and its own line. Pack, inspect and repeat Off review for that build.
> Keep migration unavailable until exact A recovery is demonstrated. If the intended source or pins
> are unavailable, stop the rebuild.
>
> Only repack if the kit can keep the exact eligible tested snapshot selected by the original pair
> through verification and publication. If pack can only take whichever build is latest, use a verified
> copy or the intended-source repair. Never retest the slot to make it eligible.

> An intact tested snapshot alone cannot repair a damaged export. Use an intact verified copy if you
> have one. To pack again, keep the original passing line and verify the eligible snapshot against
> both values. Pack must also pass its required source check and any required exact replay. If that
> check fails, use the intended-source repair. Inspect any successful copy and keep the original line.

Pack requires the source frozen at Test and exact byte replay. Editor retrieval still needs qualification.
Never retest a retained or overwritten slot to recover A. Exact recovery needs verified bytes matching
the original full digest and exact schema retained independently. Without both fields, start a fresh
review with the new intended build and its own line.

Open the same file Off in each editor using **Inspect local package…** in **Plug-ins**, or drop it there.
For keyboard limits see Step 4. For clipboard recovery see Step 2.
Review ID, version, entry, toolkit pin, actual digest, schema, cutoff, Strength, operations, static sweeps
and access. Paste the complete intended passing line yourself into **Successful test result** in each new Off review.
The editor compares both values with its immutable import. The field starts empty. The editor never
fills it from the import, local passes, Inspect or a handoff. A match expresses intent only.
Manual paste is the signed design default. The owner may change it. Every local Enable requires a
current Match, including direct activation, queued requests and development.

| Off review | Proposed verdict and next action |
|---|---|
| Missing or malformed line | **Missing test result. Paste the complete line from test.** Supply the complete passing line. |
| Either value differs | **Mismatch. Check the tested package and test result.** Stay Off. Use Step 2 recovery and repeat review. |
| Both equal | **Match. Still Off.** Confirm the reference finish list and select an eligible target before Enable here. Denial leaves it Off without pixel access. |

Missing, malformed or unequal input blocks Enable, including direct activation. Tie the comparison to
the editor, immutable import instance, digest, schema and current comparison input.
Serialize Enable with replacement and edits. Recheck the current comparison and the normal grant conditions
before issuing the instance a fresh approval epoch. Reinstall or replacement revokes the old approval,
retires the old review and begins Off with empty input even for identical bytes. A path change after import
leaves the immutable instance intact. A queued Enable cannot attach to a replacement import. This flow
assumes the author uses trusted output from the intended test. Someone supplying Y’s own passing line
can review Y. The line carries no runtime grant.

PhotoCraft captures the import, proof, selection intent and approval generation at each Enable gesture.
Queues and retries retain that generation. Recheck all four under the grant guard. Grant and advance
the generation atomically. Effective Disable revokes and advances together.

**Bind and try.** While Off, read **Recipe finish** and verify `exact`, `EC255` and `PC255` for the reference
package. After Match and the finish check, select an eligible native target before local Enable in each
editor. Only after approval show the proposed Try offer or repair and Details. Read **Editor policy** on
that offer. Each finish check is inline at its stage. Limit pre-reservation access to eligibility metadata.
Activate **Try Glow** explicitly at Strength 1. Recheck target, finish, policy and budget before Glow reads
pixels. Report known need and limit with their units. Refuse unbounded work before fetch.

Unbounded-cost SDK wording adopted in VB1 row 5

> If the editor cannot bound the work, open details for the reason and any known resource.

| Adapter | Bind before allowing this private Try |
|---|---|
| EffectCraft | Plain existing raster at the slot before padding. Unmanaged 8-bit, Working space None, linearize and gamma blending off, effective Working gamma 2.2. Require declared and approved EC255 with the registered sRGB D65 pair. Round alpha first and cap associated RGB. |
| FilmCraft | Plain SDR Rec.709 with wide gamut off. Read eligibility metadata on the offer. During Try verify the actual full original CPU frame before Motion on each fetch path. Refuse proxy, interpolation and partial effect masks. Canonical area reduction before Bright when half is offered. Return exact associated float. |
| PhotoCraft | Review Off, select the editable built-in sRGB RGB U8 Background, Enable locally and check the offer before Try. Require a full-resolution canvas with square pixels and no partial selection or full/pixel lock. Resolve actual embedded or untagged working RGB strictly. Require declared and approved PC255. Check position and transparency locks, compare locked post-mask alpha before store and verify scratch reload. |

If you choose Enable after Match without a Background selected, PhotoCraft stays Off.
**Select Background, then choose Enable.** Selection alone leaves Glow Off.

One bounded worker, one request in flight, one fixed partition. Freeze approval epoch, occurrence, time,
controls, demand, expected producer, binding and recipient. Guard upstream lookup and each use. Serialize
single-use handoff and first accepted present with invalidation. Pending revoke outranks Cancel, which
outranks Stale at settlement. On a closed exit expect zero handoffs and zero preview-generated Undo
steps (counts). If Cancel wins while pending, no picture appears. The first accepted present settles the
Try successfully. Dismissing the preview after that clears the view and keeps the successful outcome.
A presented revoke also clears the view and replaces the current status, while the earlier Ready outcome
remains settled. Reapproval does not restart retired work.

FilmCraft requires proof of transaction mode at drawable acquisition for an ordinary Metal present.
EffectCraft Ready requires proof of current configuration joined to the exact synchronous Good result.
Native qualification remains open. EffectCraft A/P1 stays held.

If a native stage uses GPU work, carry its device epoch through producer ancestry, including CPU-backed
descendants. Under the same live-use guard, order loss of that epoch against the final comparison and
commitment of each handoff or delivery. If retirement wins, permanently retire the attempt and refuse
pending dependent outputs, even after a rebuild with the same profile. If commitment wins, preserve the
settled outcome and withdraw stale provisional display. A change of qualified backend, implementation
revision or numeric mode also retires the affected attempt. Discard completed fallbacks. Resume only
with fresh, independently authorized execution from scratch on a qualified route. See VB1 row 13 (N4, B6).

**Keyboard and current status.** Only the action sequence in Step 4 is specified here. Keyboard entry,
return, shortcuts, invalid edit handling, focus and reader behavior are unverified. Qualification should
check both traversal directions, repair and return, explicit Try and reachable Cancel during invalid input.
For presented revocation, format from the cleared occurrence and its target, committed with the clear.
The VB1 row 5 fixture uses identical visible and atomic assertive Status text. X7 reads

> Attempt 7. Approval revoked. Preview for Test image cleared. Review this build.

When Off wins before accepted presentation, use the XP7 fixture text adopted in VB1 row 5

> Attempt 7. Approval revoked. Preview for Test image did not appear. Review this build.

Choose X7 or XP7 from accepted presentation and committed clear, even when the last tree still shows
Working. A quiet EffectCraft wrapper return leaves presentation unconfirmed. The guarded accept cut must
qualify before either fixture arm receives proof. When binding alone changes, keep the signed panel
**STALE — The Glow binding changed. Choose Try Glow again.** After accepted presentation and committed
clear, keep the historical Ready. Exact live stale and dismissal wording is pending. Reject stale tree
snapshots and late callbacks. Keep current status readable through repaint and drain without re-emitting.
Check paint, tree, automatic speech and focus reread independently.

**Strict same-version fixture · withheld pending genuinely valid same-metadata Y.**

**Deciding test.** Let A pass and keep its line `digestA schemaS`. Substitute another
valid .8 artifact Y at the printed path after pack and before inspect or import. Give Y the same ID, version,
entry, toolkit pin, schemaS, cutoff, Strength settings, operation versions and finishes, with a distinct
full digest. Inspect can correctly
report UNBOUND for Y. Use exactly the same copy and paste as in the normal successful walk.

| Editor | Inspect and Off review | Required observable |
|---|---|---|
| EffectCraft | Inspect Y. Import Y Off. Paste A’s line in the normal field. | Show mismatch before Enable. No grant, Glow layer source access, private picture or added Undo. |
| FilmCraft | Inspect Y. Import Y Off. Paste A’s line in the normal field. | Show mismatch before Enable. No grant, Glow media lookup/decode, private picture or added Undo. |
| PhotoCraft | Inspect Y. Import Y Off. Paste A’s line in the normal field. | Show mismatch before Enable. No grant, Glow target/profile resolution or pixel read, private picture or added Undo. |

Require direct activation to refuse Y too. Repeat with A in every editor. Expect Match while Off, then
finish check, target selection, local Enable and one guarded preview after Try. After first accepted present,
Cancel clears the preview
and retains the settled success. In a seam check, change the comparison line or replace the import
after Match while Enable is queued. Require a new current review before a grant. Compare with
an implementation that prefills from Y or checks only the visible metadata. Those variants admit the wrong
build and fail the tested-build check. Both pages achieve the deciding test on paper with zero extra actions
on the substituted path beyond normal Off review. If no real valid same-metadata twin can be produced,
record that blocker for the installed fixture and keep a mock comparison check separate.

## Contract wording and FP1 pointer

V09 signs FP1-r3 and CP1-r3. V10 signs r5c as revision 5 for bucket A. Revision 2 governs other buckets.
The signed A text requires Off import, selection before local Enable and an eligible private recipient.
Both leads adopted E01 in signed V11. It controls this walkthrough over the cited r5c lines.
The signed r5c bytes remain unchanged. VB2 f383f19 signs frozen-source replay (D1), the compile-only
Image reading of r5c S:32 without amendment (D2), the eleven SDK names (D3) and manual paste (D4).

| Location | Status for r8b |
|---|---|
| D04 r5c:240–245,247–248,253 | E01 adopted in signed V11. All seven replacements (count), including both summary lines, and the FP1 pointer are signed. Copy the intended passing line before Pack. Inspect reports UNBOUND and the finish list. Require current Match before every local Enable, including direct, queued and development paths. |
| D04 r5c:256–258 and FP1-r3:23–30 | Selection before Enable follows FP1. Read the target offer after approval and before explicit Try. See the pre-pack pointer below. |
| D04 r5c:27,30 (G1) | Signed VB2 f383f19 D1 requires whole-grammar validation, frozen-source replay and exact byte equality at Pack. |
| Recovery controls and detailed causes | Retrieval of immutable A and the original input, including its keyboard route, needs qualification and signed control wording. Use the actual denial, replacement, host, FC or PC cause where known. Exact new strings in these surfaces are pending. |

FP1-r3:23 companion pointer, **E01 adopted in signed V11**

> Before you pack locally, follow guide Steps 2–3 and SDK “Inspect and Try”. Copy the full passing line
> from the intended test now. Use Step 2 below if you lose it or the package. In each editor import Off,
> paste the line and require **Match. Still Off.** Check all three finishes while Off. Select an eligible
> target and Enable locally, even in development. Read the approved return on the offer before Try.

## Paper checks after AU8

AU8 received the r7c author pages through the SDK deciding test. Its evidence remains historical.
AU8-CHECKS counts 23 AU6 findings standing, two implementation gaps and one closure.
Both r8b entries stop before scaffold at the kit pin. The following observations still need qualification.

| Attempt | Required observation |
|---|---|
| Strict same-version fixture · withheld pending genuinely valid same-metadata Y. A and a valid same-metadata, same-settings .8 Y with a different digest | A matches while Off and presents once after selection, local Enable and Try. Y with A's original line is refused before Enable with zero extra author actions and zero grant, Glow source work, handoff or Undo. A metadata-only or prefilled comparison fails. An installed result needs a genuinely valid Y. |
| Empty proof on fresh A imports Off with valid targets | 3 editors × 2 modes (installed and development) × 2 entries (normal and direct) = 12 cases (arithmetic). Even with a local pass, stay Off with zero grants and zero Glow work. Paste A’s own line for the positive. An older intact A can Match after testing B. A version-only swap earns no strict credit. |
| PhotoCraft queued approval | Queue two gestures at G0. Grant one at G1 and Disable to G2. The old gesture stays Off even with identical import and proof. A fresh G2 gesture grants once. |
| Missing or malformed line and queued Enable | Missing or malformed input refuses normal and direct Enable. After Match, change the input or reinstall even identical bytes while Enable queues. The retired review cannot authorize the current import. |
| Lose clipboard and stdout, then replace the retained slot with passing Y | Start from each author entry. A verified held package and original independent pair permit a fresh Off review. Without that package use intended pinned source under exclusive or isolated build access. A changed digest or missing original schema blocks exact recovery. Y's own test cannot certify A. |
| Damaged export | Verify both original fields on an intact copy. Test repack with and without frozen source. Build and stage A with the .8 cutoff. Before Test, change the live cutoff to .9 without rebuilding. Test must pass on staged A. Pack must replay A’s frozen Build input and publish exactly the tested A bytes. Remove the live source after Test and repeat Pack. It must publish the same bytes. For the missing-capture control, restore the live source for A and remove only A’s frozen Build input. Missing frozen source or unequal replay despite an intact seal publishes nothing. Use intended-source repair if no verified copy or eligible replay survives. |
| Off and present in opposite orders with Ready withheld | Present first gives one handoff and one settled Ready, then X7 after committed clear. Off first gives one Revoked terminal, XP7 and zero handoffs or presents. Both add zero Undo. Inject late callbacks and same-digest reapproval. Pending Cancel alone and stale alone each hand off zero. |
| Numeric and unbounded work | With 1,200 bytes needed and 1,199 allowed, refuse before fetch by one byte (arithmetic). At equality allow admission when the other gates pass. Unknown presentation cost refuses before fetch. Show the actual reason and any known resource. |
| PC and FC binding | PC requires full resolution, square pixels and strict profile resolution. A working RGB preference change leaves tagged work valid and stales untagged work if its consumed profile changes. FC checks observed producer, PTS, occurrence and dimensions during Try on both original-frame paths. |
| GPU retirement | Retirement before delivery defeats a completed CPU descendant of that GPU epoch even after an identical-profile rebuild. Reverse order to preserve a committed effect and refuse its pending sibling. |
| Shared output | Render the settled reason once. Preserve committed outcomes. End the invocation between send and receipt after a switch and EIO. A reused endpoint gets no report or success. No automatic replay. |
| Release QA only | Use the overlay (114 rows, 44 families, 96 assignments by count), diagnostic option A and fixture index r3 with corrected row 97. Exclude the three PC oracle decisions. B11/B23 holds affected CLI effects only. Desktop cleanup can still remove a valid project open in another desktop. Writer coverage and caption qualification remain separate. |

The deciding swap takes three local tasks through refusal (count), 11 for one editor or 17 across three
(arithmetic). PhotoCraft stops before preparing a stroke. The successful and substituted paths have the
same ordinary review tasks through the verdict. Installed keyboard paths, cleared IDs, native readbacks
and qualified acceptance remain owed.

## Changes against r6

| r6 lines | r7 change |
|---|---|
| 89–90, 123–138, 395–405, 419–420, 449–450 | Adopt r2 shared recovery copy. Require independent historical digest and schema. Use an intact verified copy or intended pinned source. Hold repack recovery pending G1. |
| 149–172, 452–484 | Block normal and direct Enable without current Match. Point mismatch to recovery. State the PC Off → select Background → Enable → Try sequence. Separate FC offer metadata from actual decode. Add full resolution and square pixels to PC. |
| 199–210, 228–260, 486–505 | Add XP7 alongside X7 in both pages. Use the signed stale panel and preserve settled outcomes. Mark detailed cause wording pending. |
| 254–255, 476–478 | Use conditional budget repair. Add the unbounded-cost wording as an RV2 proposal in r7 (adopted in VB1 row 5). |
| 262–280, 320–348, 507–526 | Keep AU7's task counts and valid Y refusal with zero extra actions. Add recovery, Off/acceptance and budget controls. Remove the recovery retest count. |
| 528–575, 603–616 | Identify all seven erratum lines, preserve FP1 selection order and mark the companion pointer pending. Record owners and proof owed. |

## Verification appendix

Design files are in plugins-home/docs/system/plan/design. AU7:17–44 gives the task counts.
PK-J-FIRSTPATH-PC-r4:14–45 gives the PC sequence. PK-AUTHOR-COPY-DIFF:122–253 identifies the wording gaps.
PK-J-FIRSTPATH-PC-r6:61–72 supplies the current selection repair and approval generation rule.
PK-RETAINED-A-RECOVERY-r2:48–133 supplies the predicate and recovery copy. RV-PK-RETAINED-A-RECOVERY:63–85
supplies the lost-output counterexample. PK-REVOKE-WORDING-r2:24–80 supplies the line and X7/XP7 adopted
in plugins-home/docs/system/plan/design/VB1-vote-batch-1.md:16.
The following receipts are historical r7c evidence. The r8 input ledger follows the edit list.

The live manifest and register receipts record the m1 observations. Both changed during the run.
The final check still found the pinned case digest in the manifest and both register entries open.
Loaded case IDs as a set, 300 distinct, 100 each AE, PR and PC (counts). L-003 and L-046 stay open.
CP1 remains a speed gate. This paper walk grants no installed, case, speed or release credit.

| Input | SHA-256 |
|---|---|
| .projectash/design-worker-1215.md | 335546c4730634d9ef5570a7f9945d772928069b627fc29673681c2f59e0b3d0 |
| CACHE/pk/PACKETS.md | 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445 |
| CACHE/cur/cases.tsv | 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23 |
| CACHE/cur.MANIFEST.sha256 | 005d4f6511626110a46b67fc9e1898bc8d31621df92e7a7df61e9ab2ec39e8eb |
| plugins-home/docs/system/plan/design/V09-first-path-vote.md | ebb9bb3a8b18cafc70f9fe181a61983590ad6ae38abb244865a5203b6d74a71a |
| plugins-home/docs/system/plan/design/V10-base-contract-vote.md | c8f8989032b019f6014f249327dc46ae46dcd3518574f481dd4ca247ac03cfb2 |
| plugins-home/docs/system/plan/design/D04-contract-r5c-candidate.md | e461c227e64b79f4b0228fbd3ee6253e984f3f212b08ff64746e656f57be5e77 |
| plugins-home/docs/system/plan/design/FP1-first-working-path-r3.md | c6513e29f6748a27cf38ebf62f45cdc5a3d972c52d899cad3324b64dc48058d0 |
| plugins-home/docs/system/plan/design/CP1-copy-map-and-gate-r3.md | 2b9a58b8384f88396ece9d4c1cb5167a7f09c709db61e53553eececbf9b1b7ba |
| plugins-home/docs/system/plan/design/LIMITS.md | e0c03425f764bf3d735c5c1f9fea66d9981e46894455cc571bcc3de50a3b1618 |
| CACHE/w5/PK-GUIDE-r6/PK-GUIDE-r6-final.md | 2ead54a4218714c940eb53ccd4a903d27c9170aa9ab72374f8b38b80400cd4b7 |
| CACHE/w5/PK-AU7/PK-AU7-final.md | b6031a96050bafc487a4fb168498b0d2e08261eac6500c59ae04856cf067581d |
| CACHE/w5/PK-AUTHOR-COPY-DIFF/PK-AUTHOR-COPY-DIFF-final.md | 84500db853ba4b2d50e5d08dace00a5840567a95d8a080d96a01ade3ddb8d983 |
| CACHE/w5/RV-PK-RETAINED-A-RECOVERY/RV-PK-RETAINED-A-RECOVERY-final.md | 6c3c35385a7e3a6e1e588f214f64abb712cd0e8add88d741da949bfc34f881a1 |
| CACHE/w5/PK-RETAINED-A-RECOVERY-r2/PK-RETAINED-A-RECOVERY-r2-final.md | c8c1a93cf88f6a290c5a4cd88110ccc3751fb4632f8bb961a24b88001fcb7aae |
| CACHE/w5/PK-REVOKE-WORDING-r2/PK-REVOKE-WORDING-r2-final.md | e7f8cc5c70aa74bdf11533be47ef18457afcc78df7a260606bd9437f8faab3a8 |
| CACHE/w5/PK-J-FIRSTPATH-PC-r4/PK-J-FIRSTPATH-PC-r4-final.md | 6cc2ba80a2a8bb4e971f398618d3496174fa93b30d7fbca3093fe1e8acf6b1af |
| CACHE/w5/RV2-PK-REVOKE-WORDING/RV2-PK-REVOKE-WORDING-final.md | 0832670a7ccddbaf2d70b23e9f64e7b2b77a064e2e1d72fa6e2470cdce341d7b |
| plugins-effectcraft/crates/ui-egui/src/panels/forms.rs | 46e8cf680f89a20a68d5e9952573cd1cdab4be52ca6aff749fc5a4305cd7267f |
| plugins-filmcraft/crates/render/src/lib.rs | 94af8eeda22ec25630fa2ae3299fb79cf8283f00f5bb3db01c583ed1b3c8a4d2 |
| plugins-photocraft/crates/doc/src/lib.rs | 287ff83b9aaf4a2948089172d91c73eb5beae0ff1b4a14a53b1c3e039347c50e |
| plugins-craft-extensions/Cargo.toml | 528b9f352549468502c3d956fda949881eff390eb4932cf242e728cacc41f1a8 |
| plugins-craft-extensions/docs/ARCHITECTURE.md | af4411c430ffa1fac1a9507218363e510f892bd015a5edeb0badb2621d5627ab |
| plugins-craft-extensions/crates/ext-core/src/id.rs | aafd063878d4d659ac4682f5057609c5efb4e8242586728d557058495a5332c9 |
| plugins-craft-extensions/crates/ext-store/src/store.rs | d1996f9ee297d8a37150e437aafa53de40eb614cf7c201b013205aea802195cf |
| plugins-craft-extensions/crates/ext-store/src/unpack.rs | 5550d9704fb27c99af5ff2591d36278fb1b8ad147f2479856a1a2051c3123c1d |

## Vote sheet

| Owner and gate | Proposed choice | Alternative | Installed check or open requirement |
|---|---|---|---|
| Both leads · A · L-046, L-003 | E01 and FP1 pointer adopted in signed V11. Signed VB2 f383f19 D4 defaults to manual paste only. | Owner may change the default. | Blind entry from both pages including development. A presents and valid Y refuses before Enable with zero extra author actions. Test direct activation and queued replacement. |
| Kit · A G1 · signed VB2 f383f19 D1 | Require frozen-source replay and exact byte equality. | Refuse repack and use a verified copy or intended-source repair when custody fails. | Test lost export with and without frozen source, live edits, interrupted commits, changed bytes and missing historical schema. |
| Editor owners · A · L-003, L-048 | Apply VB1 row 5: choose X7 or XP7 from accepted present and committed clear | Format from last displayed status | Reverse order while Ready is withheld. Observe native acceptance, inject late callbacks and check paint, tree and speech independently. |
| UI and kit owners · A · VB1 row 5 | Use the adopted unbounded-cost line | Promise a smaller source will bound unknown work | At one byte over and with unknown transfer cost, compare actual reason and any known resource. Reserve before source work. |
| Editor owners · A · L-049 and L-026 | Keep native G, P0 and owner gates before first use | Credit paper traversal | Verify cleared IDs, native menus, focus and qualified acceptance. Kit owes independent fixed-partition goldens (D28-O1). |
| Kit and editors · later Apply and migration | Defer migration until exact A recovery and separate approvals | Continue deferral | Reopen A alongside B, migrate just one placement, Undo and redo without reviving grants. PhotoCraft uses a separate untreated original. |

## PK-GUIDE-r7b changes against r7

15 December 2026 · Mac · design only.

| r7 lines | Change | Basis |
|---|---|---|
| 245–251, 527–534, 657 | Mark X7 and XP7 adopted after their respective native acceptance outcomes. Both copies of each string match the adopted bytes. | VB1 row 5. PK-REVOKE-WORDING-r2:71–74. |
| 275–277, 505–507, 605, 614, 658 | Mark the unbounded-cost line adopted in both places and record its disposition in the history, sources and vote sheet. Both copies match the adopted bytes. | VB1 row 5. PK-REVOKE-WORDING-r2:25–46. |
| 515–522 | Specify guarded retirement on loss of a device epoch used by a native GPU stage, including CPU-backed descendants and same-profile rebuilds. Record the fresh-attempt rule after a change of qualified execution. | VB1 row 13. D40 r2:215. PK-VAL r2:71–79. FP1C-FOUND-N4 r2:39–48. |

## PK-GUIDE-r8c · Editorial record

Guide-only SHA-256 (L1–808 including LF) `32f1964eb4ef1fe64be471f5a9ede07cc0ba9cac22b792df62ddc36af3079c0a`.
The r8b heading and provenance remain verbatim to preserve the single-line diff.
RV-PK-GUIDE-r8b-final.md:24–35 supplies this replacement. Both adjacent refusal sentences remain intact.

| File and line | Exact edited span |
|---|---|
| PK-GUIDE-r8b-final.md:721 | Build A, edit the live file to B before Test, then Test the staged A. Pack must replay A’s frozen Build input and publish exactly A. Edit the live file again after Test and repeat Pack with the same expected bytes. |
| PK-GUIDE-r8c-final.md:721 | Build and stage A with the .8 cutoff. Before Test, change the live cutoff to .9 without rebuilding. Test must pass on staged A. Pack must replay A’s frozen Build input and publish exactly the tested A bytes. Remove the live source after Test and repeat Pack. It must publish the same bytes. For the missing-capture control, restore the live source for A and remove only A’s frozen Build input. |

A live .9 reread changes the lowered recipe or causes refusal. Either fails the required publication of A.
A comment-only edit could leave the bytes unchanged. Restoring live A tests for fallback after capture loss.
Signed plugins-home/docs/system/plan/design/VB2-vote-batch-2.md:13 at f383f19 governs D1.
The current cache differs from the signed blob and is excluded.

Arithmetic at L403–404 and r8b:821–823 gives 8 + 3 × 6 + 1 = 27 through preview.
Three required Cancels give 30. Optional Disable with Off readback in each editor gives 30 + 3 = 33.

All nine examples match byte for byte (count). Each digest covers both fences and the final LF.

| Opening line in both guides | Bytes (count) | SHA-256 in both guides |
|---|---|---|
| 35 | 63 | 2474424c364069b8508c657e65938174ef84f72a0d04c4296143d6c130213ec1 |
| 45 | 355 | a438ee8009ed15164fa115a9c59d646a40e2346328c314f4bb5d105ac71200d2 |
| 80 | 59 | 63a913f01a9a15eca7b4b62b0ee33cb2383c57bc02cc022f2e1f44e3d6e7efdf |
| 89 | 56 | d482593a3a9adca6ea88548a53fcab6d73752865598a636dd2c42f34b0ce782d |
| 115 | 384 | 5e8f9bce3d6589c8e721cf030713ed937265c5f6c6b0a0c31fe14c5a66b10872 |
| 132 | 179 | 2260a5cdbe93a83cd2bcb511dc13eab28b36e00ca214e76735d3f2032624459f |
| 439 | 355 | a438ee8009ed15164fa115a9c59d646a40e2346328c314f4bb5d105ac71200d2 |
| 510 | 384 | 5e8f9bce3d6589c8e721cf030713ed937265c5f6c6b0a0c31fe14c5a66b10872 |
| 534 | 179 | 2260a5cdbe93a83cd2bcb511dc13eab28b36e00ca214e76735d3f2032624459f |

## PK-GUIDE-r8c · Pack fixture verification

15 December 2026 · PK-GUIDE-r8c · GPT-6.3 Astra Medium · Mac
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · kit 7c9c70be34e1.
Source reading and arithmetic only; nothing built or run. Input SHA-256 values follow.
Case IDs loaded as a set yielded 300 distinct IDs, 100 each for AE, PR and PC (counts).

| Input including inherited r8b receipts | shasum -a 256 |
|---|---|
| w5/PK-GUIDE-r8b/PK-GUIDE-r8b-final.md | 6464c503f2018eee1bed65f63c73368660f6aee8da2de4362b4591a7d8b63920 |
| r8b:1–808 | c30a640238dd62ba025486486a7d5743a21020a4b366cf531873c9d3b7242918 |
| w5/RV-PK-GUIDE-r8b/RV-PK-GUIDE-r8b-final.md | 7807e03df02f22f74f819a98dcc3588382bb556f302ca478fcb6a6342e7100ae |
| w5/PK-GUIDE-r8/PK-GUIDE-r8-final.md | 37a6eb25c2987d65a65e4d12edac9fd8383dafdd9ac6ab311d7d6ddcfca8945f |
| w5/PK-GUIDE-r8/PK-GUIDE-r8-final.md L1–795 with LF | 3a18dfab47919c50ae1c8056bca1dfc039698179fae5f7958170cfb06eab2922 |
| w5/PK-AU9/PK-AU9-final.md | a170b01fc8fd8a0a9665dde219ff62e15ce3b8b66310fb96881f9856ca72a1e2 |
| .projectash/design-worker-1215.md | 335546c4730634d9ef5570a7f9945d772928069b627fc29673681c2f59e0b3d0 |
| pk/PACKETS.md | 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445 |
| cur/D04-contract-r5c-candidate.md | e461c227e64b79f4b0228fbd3ee6253e984f3f212b08ff64746e656f57be5e77 |
| cur/E01-r5c-walkthrough-erratum.md | daa9f3c162b51ecb3f872c51e17b44657142f4383c9088f769e6542ae41d00cd |
| cur/V10-base-contract-vote.md | c8f8989032b019f6014f249327dc46ae46dcd3518574f481dd4ca247ac03cfb2 |
| cur/V11-e01-erratum-vote.md | 836adb80e2398b016c9fe7adeb598e17139c45132661c4cefadd1fb80a734629 |
| cur/VB1-vote-batch-1.md | 4c2790d6d32f8426ea32e6002cfb3f5a0ae77447eeb485824d32160d437c26e6 |
| cur/VB2-vote-batch-2.md (excluded, changed since r8b) | d491510046a5bee04f259af5aa69f1968bf62aa5ba09c743162d5217b0a62856 |
| cur/PK-GUIDE-r7c-final.md | 9236109b65c255e96ca8636bbfe56fcb0988e4ee61560aaaa9987bfa10a37e25 |
| cur/PK-GUIDE-r7c-m1-inputs.md | 3c82ea2bd4de1d793f945c6dfb79938d6c6085e3fbf75757fd43a8e7c254525f |
| cur/PK-GUIDE-r7c-m2-delta.md | e744a6375bbcc9c4b6228587827060c0edb31d8b10eac513c451d2611a0ce0e3 |
| cur/cases.tsv | 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23 |
| w5/PK-AU8/PK-AU8-final.md | eca98c2142beeddaf96d83a62f27f12b1a1fc696e1b55de1e98b1631b367c094 |
| w5/PK-AU8-CHECKS/PK-AU8-CHECKS-final.md | 6fe2735b958e46f7d31342d409cf6ee6ce392882827c7944f99c6226d9162bfd |
| w5/PK-GUIDE-DELTA-POST-VB2-r2/PK-GUIDE-DELTA-POST-VB2-r2-final.md | 91c0e5ab66e8b51b5ef07e7e223d8eb5d758de0a94dd5954939529123cb771e8 |
| w5/PK-KIT-CLI-DESIGN-r2/PK-KIT-CLI-DESIGN-r2-final.md | 73191a88be67c0136bb56dabafb57193213a9c660b4538aae3e03c48b79b4b18 |
| w5/RV2-PK-KIT-CLI-DESIGN/RV2-PK-KIT-CLI-DESIGN-final.md | c3270a203810cfd7cde2b302387e15fee09e6881e56d57d3ad565bccc8c1f081 |
| w5/PK-J-FIRSTPATH-PC-r6/PK-J-FIRSTPATH-PC-r6-final.md | 4ffecdddddf2737a9721176bcbd7072df35ad5c0c5a07680a808e365839cfd7d |
| plugins-home@f14a336:VB1-vote-batch-1.md | 4c2790d6d32f8426ea32e6002cfb3f5a0ae77447eeb485824d32160d437c26e6 |
| plugins-home@300852f:E01-r5c-walkthrough-erratum.md | daa9f3c162b51ecb3f872c51e17b44657142f4383c9088f769e6542ae41d00cd |
| plugins-home@300852f:V11-e01-erratum-vote.md | 836adb80e2398b016c9fe7adeb598e17139c45132661c4cefadd1fb80a734629 |
| plugins-home@62a1238:VB2-vote-batch-2.md | 8d24bfd31c0f6735a5503ce1d6664771f270a8fe0dc41d41cfcdd5b6dad3d124 |
| plugins-home@f383f19:VB2-vote-batch-2.md | a908d0dcc1f6d2d82b0ec7a2334f78b9713d06d15968f3360cfd05348886b1e2 |
| plugins-home@1ee6f19:docs/system/plan/design/PARALLEL.md | ff5f8b42c5dd1293d9ca1e8d73a769f42cb730c9814053bdbc1bf20e6c4bf754 |
| plugins-home@1ee6f19:docs/system/plan/design/QUALITY.md | 3ae52c303bfe625596635437e6753488ebfaf1b1c18ce639114b8b564995a6de |
| cur/FP1-first-working-path-r3.md | c6513e29f6748a27cf38ebf62f45cdc5a3d972c52d899cad3324b64dc48058d0 |
| cur/CP1-copy-map-and-gate-r3.md | 2b9a58b8384f88396ece9d4c1cb5167a7f09c709db61e53553eececbf9b1b7ba |
| plugins-home@300852f:D04-contract-r5c-candidate.md | e461c227e64b79f4b0228fbd3ee6253e984f3f212b08ff64746e656f57be5e77 |
| plugins-home@300852f:V10-base-contract-vote.md | c8f8989032b019f6014f249327dc46ae46dcd3518574f481dd4ca247ac03cfb2 |

## Vote sheet

| Owner | Choice | Alternative | Installed check |
|---|---|---|---|
| Kit and guide leads · A G1 | Adopt the observable .8 to .9 control. | An unspecified edit can hide a live reread. | Verify staged Test, exact A publication with live .9 and absent source, then refusal without the frozen input. |
