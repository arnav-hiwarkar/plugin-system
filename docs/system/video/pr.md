# Premiere Pro add-ons and FilmCraft

**41 of 100 workflows fit on paper, 44 lose a capability and 15 are blocked.** The
[assessment](pr.tsv) tests the FilmCraft proposal at `fe0fa21`. These totals preserve the
original IDs, including a disputed host listing and a bundled importer. They measure engineering
scope, not the number of separately installable Premiere products.

## Selection and evidence

The [ID ledger](pr-evidence.md#product-ledger) links each workflow to its evidence.
**15** appear in two or more [shortlists](pr-evidence.md#how-to-reproduce-the-cross-check).
Excalibur, Sapphire, Universe and Neat Video have support across different lists. Watchtower
appears on just one, yet editors mention it in nine of the 14 sampled threads. The sample
overrepresents active discussions. Neither mentions, affiliate picks nor marketplace sales
give comparable install counts. Adobe’s directory names 42 products, including older editions.

Keep PR001–100 stable for comparison. For a selection with explicit Premiere host evidence,
replace PR053, PR088 and PR094 with [DEFlicker, RX Voice De-noise and Brevidy](pr-evidence.md#additional-cases).
Those three and 13 other probes have no grades here. Historical examples remain in both sets.

- **PR053** is a negative control for selection. Adobe lists Video Gogh, but the maker
  [excludes Premiere for 3.5](https://revisionfx.com/news/2010/05/11/revision-effects-ships-new-versions-of-all-their-adober-after-effectsr-compatible-plugin-products/)
  and [lists AE for version 4](https://revisionfx.com/products/video_gogh/after-effects/).
  A feasible brush-stroke test cannot establish that Premiere runs that product.
- **PR088** tests legacy EXR exchange. [Fnord](https://www.fnord.com/) says Premiere now
  includes the plugin. [Other exclusions](pr-evidence.md#exclusions-and-lifecycle) distinguish
  built-ins, separate apps and retirement. Maxon’s [limited maintenance notice](https://www.maxon.net/en/article/pluraleyes-to-enter-limited-maintenance-mode)
  for PR018 promised one year of critical fixes in January 2023.
- **PR094** is historical. [Pond5’s support notice](https://www.pond5.com/help/en/articles/10086128-why-can-i-not-see-all-my-files-or-purchases-in-the-add-on)
  supersedes the still-visible download offer for assessing support.
- Count one suite each for AutoPod, Sapphire, Continuum and CrumplePop. Mocha Pro is separately
  available. The old Premiere Composer name and Animation Composer for Premiere share PR020.
  Include PR022 for its reviewed panel workflow and PR074 for an editable versus rendered
  import choice. A pack name alone cannot establish an extension. PR089–100 require an actual
  in-editor integration. O12 keeps their account, storage or compute services unavailable.

The TSV has 95 distinct source URLs. `opened` records a page read, sometimes partial, across
the investigation. The evidence ledger adds other sources, including indexed excerpts.
No product, account, vendor development kit or implementation was exercised.

## Reading the verdicts

[Review 10](media.md#four-grade-changes) credits PR074 for offering either editable graphics or a rendered clip when available.

A full result means the named workflow has a coherent design path at the stated scale. It says nothing about proprietary algorithms, visual equality, other suite features, throughput or binary compatibility. Partial means a material step is lost or still needs a typed binding or qualified implementation. Blocked means the defining service, input or codec has no usable route. The test column describes observable future behavior, including refusals. No delivery gate has passed.

| IDs | Workflow | Full | Partial | Blocked |
|---|---|---:|---:|---:|
| PR001–018 | Editorial tools, timing and multicamera | 4 | 13 | 1 |
| PR019–030 | Captions, titles and asset panels | 4 | 8 | 0 |
| PR031–040 | Effect builders, grading and tracking | 8 | 2 | 0 |
| PR041–058 | Restoration, retiming and optics | 10 | 8 | 0 |
| PR059–073 | Graphics, transitions and finishing | 13 | 2 | 0 |
| PR074–076 | Pack import, search and take selection | 1 | 2 | 0 |
| PR077–081 | Speech restoration | 1 | 4 | 0 |
| PR082–088 | Collection, codecs and export | 0 | 5 | 2 |
| PR089–100 | Stock, shared storage and generation services | 0 | 0 | 12 |

Read the routes as Rust kit design descriptions. FilmCraft §§2–6 supply offers, clock resolution, project edits and output. The SDK §§5 and 7 define the callable surface. The permissions, limits, compute and document chapters constrain each call. Earlier FC inventory rows helped identify cases. The selected PR workflows have independent scopes and grades. All picture proofs use interpretable linear premultiplied inputs, a specified working space, a known time mapping and an admitted resource budget. Use 1080p or smaller for whole-frame analysis unless explicitly qualified. A processor's bound input grants no general project browsing rights.

## Six changes to the assessment

[Review 02](reviews.md#02--premiere-selection-and-depth) moved four workflows to partial
and two to full. The table records those changes. The totals above include later reviews.

| ID | Decisive test | Consequence for API 4 |
|---|---|---|
| [PR006](https://knightsoftheeditingtable.com/anchor) | Move an animated pivot by (10, 0) while rotation sweeps from 0° to 90°. At 45° the compensating translation is (7.071, 7.071). Interpolating the endpoints gives (5, 5), a 2.929 px error. | Partial. [FilmCraft motion edits](../apps/filmcraft.md#family-edits) can bake bounded frame samples. Check between keys and after a frame-rate change before promising continuous compensation. |
| [PR027](https://fxfactory.com/info/motype/) | Select part of a title as a trail emitter, then overlap it with unselected letters. Two different selections can produce the same flattened pixels. | Partial. [Unit deltas](../sdk.md#57-motionmodifier) move letters. They supply neither isolated ink nor a separate trail output. A trail from the complete title is a weaker result. |
| [PR042](https://digitalanarchy.com/beauty-box-video/) | Automatic masking must follow skin as the light changes beside a similarly colored wall. | Partial. A picked range demonstrates selective smoothing. The automatic estimator and moving mask still need evidence. No particular model is assumed. |
| [PR063](https://fxfactory.com/help/wipology/69E7B329-F896-4391-A5A6-C010EDCC0393.localized/49461AA3-F7C6-4A01-9AA1-C789B9D2BC39.localized/) | Change only the video track used as the wiping object. Both cut sources are identical to the prior render. | Partial. Two transition ports and a stored graphic cannot see that change. The third track needs the binding in trace 6. |
| [PR065](https://pixelan.com/sm25/smh/atv001.htm) | Align two opaque copies, grade only the upper one and scale its premultiplied color and alpha by the reveal mask. | Full. The [host compositor](../apps/filmcraft.md#picture-stages) sees both tracks. The effect needs only its own input. It never calls the grading plugin. |
| [PR070](https://fxfactory.com/info/nodes/) | Rotate connected labels through a depth crossover inside a private projection. | Full. A generator can compute line endpoints and visibility from local geometry. The vendor’s native AE camera claim adds no Premiere scene requirement. |

For PR065 a quarter reveal of opaque red over opaque blue gives (0.25, 0, 0.75, 1).
If both copies instead have alpha 0.5, a fully open upper copy gives alpha 0.75 under source-over.
This setup cannot promise an alpha-preserving grade on translucent originals. Check the base
copy’s alignment and keep just one audio stream.

## Editing revisions

The [38 editing checks](pr-editing.md) revise five grades from review 02.
[PR017](pr-editing.md#a-reviewable-ripple) fits the linked extraction contract including
explicit refusal when the review would miss another track. [PR020 and PR023](pr-editing.md#titles-sound-cues-and-delivery)
fit local templates and a configured effect paired with one sound. Foreign pack execution
is outside both tasks. PR024 loses inline styling and can lose a cue during frame snapping.
PR030 needs the current title duration after trim. The latter two move to partial.

[Review 09](scene-inputs.md#crop-and-rolling-shutter) moves PR044 to partial.
The Job knows the active span at analysis. The render plan still needs to
distinguish a changed crop from a valid source measurement after a trim.

## Traces that change the design verdict

### 1. PR015 and PR018 · A synchronized recording can still produce a bad edit

[AutoPod](https://www.autopod.fm/) describes multiple microphones and camera arrangements. Begin with a 24 fps sequence and 48 kHz mono recorders. A clap 2,105 samples late requires correction by 2,105 samples. Snapping the picture by one frame accounts for 2,000. Preserve 105 samples of remaining correction with its sign. A second clap 2,205 samples late indicates drift. Reject a constant-offset claim for that take.

Pin source, stream, channel, occurrence and time map for each approved window. A Job stores private evidence. Stage `clip.synchronize` with a fixed reference and signed offsets. For a synchronized sequence use [picture-only switches on distinct segments](pr-editing.md#the-audio-must-survive-the-angle-change). A single clip-bound analysis cannot read the other microphones. Revoke one stream before review and require no writes. Compare the uninterrupted audio with the switched sequence. Exceed the 1,000-step draft limit with individual switches and require a refusal or explicit smaller review.

[PluralEyes drift repair](https://help.maxon.net/rg/en-us/Content/html/Pluraleyes-troubleshoot-the-sync.html) produces
replacement audio. With the two claps 60 reference seconds apart, the recorder spans 2,880,100
samples against 2,880,000. A constant offset leaves 100 samples of error. A uniform drift model
would map recorder intervals by 28,800/28,801. Verify a third clap before trusting that model.
Adopting corrected media requires its own identity and relink review.

### 2. PR017 and PR076 · A missing transcript word does not establish silence

[AutoCut's padding controls](https://knowledge.autocut.com/en/article/what-are-the-autocut-silences-settings-c1d975/) and [PrimCut's take selection](https://www.primcut.app/) lead to different edits. Verify pause candidates against actual sound. Pin each rejected take to its occurrence and word revision. A held or reversed instance may lack an ordinary word mapping. Ask for a decision on ambiguous content. Never cut all copies of a repeated phrase by text equality.

Snap padded silence inward and selected speech outward using native frame indices. With half-open removal spans [10,14), [13,17) and [17,20), D132 produces one ten-frame removal. A synced cue at 25 moves to 15 once. An absolute marker remains at 25. Present `timeline.extract` with original coordinates and every linked consequence. A sync-only track crossing the span, an invalidated transition or a stale review must prevent publication unless explicitly resolved. One list edit consumes one step but its byte cost still matters.

[PrimCut’s local workflow](https://www.primcut.app/blog/remove-bad-takes-premiere-pro) duplicates
the sequence before trimming. FilmCraft can review extraction on a private draft, but a draft
does not leave two editable sequences. Withhold that result until a checked copy maps every
occurrence, nested reference and override. A human-approved cut list cannot authorize changes
to the original in its place.

### 3. PR019 and PR025 · The cue text can be correct while the delivery fails

[Captioneer](https://www.captioneer.com/) motivates a word-to-graphic transformation. Keep transcript revision, speaker, source interval and graphic instance separate. Preserve protected intro and outro ranges. After a manual emphasis edit, only propose regeneration where the source and instance still agree. The design lacks a three-way conflict resolver for overridden titles.

[EZTitles' safe-area checker](https://eztitles.com/Webhelp/Plugins/AdobePremierePro/check_safe_area.htm) recalculates findings as global properties change. Supply identical cues with different outline widths near a safe edge, then change the font globally. A text-box check can pass both while one outline is clipped after final scaling. Require a projection of final styled ink bounds keyed to the output settings and a fresh check after correction. This is independent of successful import or burn.

### 4. PR031, PR034 and PR035 · What a preview actually proves

For [Sapphire Builder](https://borisfx.com/products/sapphire/), bind the same glow twice under different node identities. Publish only the second threshold. Store the child graph and lane map together under D129. For the fixed recipe use a [typed parent choice](authoring.md#which-surface-the-artist-opens) mapped to the stable node ID. Override it only in the bound Placement preview. Keep the normal final output selected in the saved recipe. [FilmCraft §5](../apps/filmcraft.md#5-ui-integration) enumerates Placement, Entry and Stack. Verify a direct Child offer separately before relying on it. Reorder and reopen, animate the published lane, then compare just the changed child and final writer output. Reject cycles and detached targets. For [Looks](https://help.maxon.net/rg/en-us/Content/html/14-MBL-tool-chain.html), represent two predefined tool orders as one parameter. Exposure before a nonlinear shoulder and exposure after it should disagree on the same ramp.

D78 and SDK §5.12 let a mounted view display `ui.preview` with typed parameter overrides. The display gives the plugin no pixels and needs no `media.read`. Numbers extracted from picture require a separate route. Cancel must discard tentative changes. Comparing multiple new graph topologies with identical slider values would need separate validated graph drafts. None of these rows claims that gallery.

[Universe's Spectralicious transition](https://help.maxon.net/uni/en-us/Content/html/spectralicious-transition.html) also needs both source generations and saved randomized choices. Use the FilmCraft §4 fixture with four frames beginning at 22. Outgoing source frames are 26–29 and incoming 6–9. Progress runs 0, ¼, ½, ¾. At 26 only B remains. A [palette offset](sapphire-cuts.md#other-transition-workflows) extends the required handles. Restrict B's In to 7 and refuse before changing history. For a plain blend control, opaque red and 50% alpha blue at midpoint yield premultiplied (0.5, 0, 0.25, 0.75). An opaque result exposes a compositing error even if timing passed.

### 5. PR041, PR044 and PR033 · Frame access, saved analysis and remote plates

Use [Neat Video's profile workflow](https://www.neatvideo.com/features) with a genuinely flat patch and a detailed control. A 1920 × 1080 RGBA32F frame is 33,177,600 bytes. Read one frame per `OwnFrames` page in the Job. The five temporal neighbors including center are separately requested by the Processor at render, never passed as a single 165,888,000-byte analysis page. A 3840 × 2160 frame alone is 132,710,400 bytes, beyond the default 64 MiB page. Reject that read. A scaled proxy is unsuitable evidence for a full-resolution noise profile.

D61 ties reuse to verified content, stream, mapping, covered source range and rendition. Replace bytes halfway through the original without changing its size. A stale profile must not pass. Trim a stabilizer and preserve still-covered motion samples but solve the crop again. D82 gives [Mocha-style removal](https://borisfx.com/products/mocha-pro/) up to 32 local samples within ±10 seconds plus four distant anchors. [Save a patch or refuse](scene-inputs.md#a-solve-that-survives-editing) when five simultaneous distant reads are necessary. A placement value is limited to 16 MiB and named blobs share a default 1 GiB package budget per document. Store tracks or features instead of indefinitely accumulating pictures.

### 6. PR046, PR049 and PR057 · A source time and a source identity are different promises

For [Twixtor](https://revisionfx.com/products/twixtor/premiere-pro/) provide frames at 0, 40 and 100 ms. A mapped request at 70 ms uses the last two presentations at fraction 0.5. A nominal 25 fps index would supply the wrong fraction. Test a reversed occurrence, a held picture with advancing effect keys, and a missing upper sample. D131 resolves the map once and rejects a missing required bracket. Duration, pitch and linked sound require an editorial change of their own.

[RE:Match Pro’s stereo mode](https://revisionfx.com/products/rematch/premiere-pro/) needs a synchronized second view. [Lenscare](https://www.frischluft.com/lenscare/) needs depth for its spatially varying blur. FilmCraft advertises clip and track references for `layers@1`, but SDK §5.1.5 accepts `NodeRef<kind::Layer>`. Require a typed host projection resolving clip or track, stage, time, occurrence, dimensions and grant before claiming that route. A reference supplied as an independent clip still requires `media.read`. An EXR decoder selecting a named plane does not expose a live auxiliary channel to arbitrary effects. Change only the hidden reference and require a cache miss, then revoke its grant and reject dependent output.

### 7. PR077–081 · Model admission and a live audio block

[DialogueEnhance](https://fxfactory.com/info/dialogueenhance/) motivates a local chain of noise estimation, EQ and compression. Arm a preallocated processor with measured latency. Mix a delayed dry branch back in and test onset alignment, automation at a block boundary and the final tail. At 48 kHz a 480-sample period lasts 10 ms. With that period the CPU stop threshold is 20 ms. A wall-clock deadline miss and a CPU trap have different consequences.

[dxRevive](https://fxfactory.com/info/dxrevive/) targets missing speech components. [DeRoom](https://fxfactory.com/info/deroom/) separates reflections from direct sound. D120 and D123 prohibit model-service calls inside `audio.effect`, including offline export blocks. A separately authorized Job can prepare source-timed results only for a qualified local graph. Test a split at the overlap boundary, a slipped clip with uncovered samples and a canceled analysis. A dry live substitute must never become accepted final output. Verify CrumplePop plug-in identity against [Boris FX's Adobe support page](https://support.borisfx.com/hc/en-us/articles/14456302361485-My-CrumplePop-plugins-are-not-appearing-in-Adobe-Premiere-or-Audition) separately from the standalone products advertised alongside it.

[Clear](https://antinodeaudio.com/clear) exposes three live gains in one insert. Separate
output buses are unnecessary. Preparing three mono float components at 48 kHz costs 576,000
bytes per second. Even with no other data, 32 minutes takes 1,105,920,000 bytes, beyond
the 1 GiB package allowance in a document. Reject that representation before a partial save.
A compact mask would need its own reconstruction and seek proof.

### 8. PR082–088 · An encoder is only one part of delivery

[PlumePack](https://www.autokroma.com/PlumePack/) motivates a source used in two nested spans with different handles. Rebind each use into an independent destination project. The 4 MiB limit on each range read does not limit source length. Replace the original between reads and fail on the changed stamp. Cutting through a predicted frame may require earlier reference frames. Re-encoding or retaining the entire source loses packet-preserving trim.

For [BRAW Studio](https://www.autokroma.com/BRAW_Studio/User_Guide) invalidate proxies, thumbnails and analysis when a development setting changes. The named decoder remains unqualified. For [AfterCodecs](https://www.autokroma.com/AfterCodecs/Main_Features/) pin the render preset separately from the target format, source revision, selected span and saved destination. Feed presentation-ordered picture and sound. Independently decode an output containing alpha and a delayed audio marker. Prove D191 by replacing the encoder input with a stale frame while leaving the effect callback successful. Publication must fail. Revoke the destination after broker handoff and before the first move. No sidecar or incomplete movie may escape an all-or-none run.

For PR085 put a signal on track one and its exact negative on track two at equal gain.
The sum is indistinguishable from two silent tracks. A [joined exporter input](../apps/filmcraft.md#media-streams-and-delivery)
cannot recover stems from that mix. Require distinct identified feeds or decline the track request
before encoding. [Bound streams](../permissions.md) need no extra `media.read` grant. Reading
separate ranges does. Queue editing, saved location access and publication remain independent.

### 9. PR089–100 · A local substitute changes the user task

[Soundstripe](https://www.soundstripe.com/adobe-premiere) preserves edits when replacing watermarked audio. A manually supplied master permits a separately reviewed relink against expected identity, stream order and all uses. It cannot authorize purchase. [LucidLink](https://support.lucidlink.com/hc/en-us/articles/31125292192909-LucidLink-Panel-for-Premiere-Pro) distinguishes a pin from evictable range caching. A read grant on an existing file cannot inspect or change either service state. [Runway](https://help.runwayml.com/hc/en-us/articles/55121421123987-Using-Runway-Plugins-in-Adobe-Premiere-Pro) and [Topaz](https://docs.topazlabs.com/topaz-video/topaz-panel) involve an external account, a chargeable operation and a returned derivative. O12 leaves network, local-service and device phases closed under D67, even for optional declarations. Refuse before resolving a remote destination, reading media for transfer or spending credits. If that owner decision ever changes, qualify recipient, cancellation, retry, duplicate charging, returned media identity and user review separately.

Keep the refusal tests specific. [IPV](https://help.ipv.com/docs/how-to-import-assets-into-an-adobe-project)
lets an editor override the configured proxy choice for a Premiere subclip. A local master does
not establish that choice. For PR097 a 20-second interior range with 5% handles at each end
spans 22 seconds and can still be evicted. For PR100 the source monitor’s range switch is
independent of automatic placement above a timeline selection. A returned asset in a bin
would establish neither the intended edit nor a 4K result on an HD sequence.

## What would change the results

First prove a bounded image route all the way to an independently decoded FilmCraft file. Next resolve the typed second-input mismatch and full-resolution analysis paging. Those checks distinguish a valid clip effect from a pipeline that silently chooses another source or scale. For editing tools, prove a reviewed ripple with nested occurrences and a locked linked track. For delivery, test master settings, stream identity and output consumption under interruption. The [20 blocked tasks across both editors](media.md#all-twenty-blocked-workflows) distinguish missing format support from service, hardware and bridge restrictions.
