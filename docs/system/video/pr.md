# Premiere Pro add-ons and FilmCraft

**100 products, 42 full routes on paper, 43 with a named loss and 15 blocked.** The [product ledger](pr.tsv) tests one defining workflow per product against the API 4 design in plugins-home at `fe0fa21`. The strongest dividing line is who has to provide the next input. FilmCraft can supply two frames at a cut. A second camera angle needs a stable, authorized projection. A subscription service needs an entire relationship the local design excludes.

## Selection and evidence

I treated prominence as an editorial selection. [Adobe's third-party directory](https://helpx.adobe.com/premiere/desktop/use-premiere-with-other-apps/plug-ins.html) gives Premiere-specific evidence for postproduction suites, filters, transitions and codecs. [FxFactory's Premiere listings](https://fxfactory.com/products/generators/premierepro/) and [audio catalogue](https://fxfactory.com/products/audio/premierepro/) identify separate products by host. [The Premiere Blog guide](https://adobepremiereblog.com/guides/best-premiere-plugins) recommends Universe, Sapphire, Continuum, Excalibur, BeatEdit and Twixtor. [FileFeedback's shortlist](https://www.filefeedback.com/best-premiere-pro-plugins) also names Looks, Beauty Box, Neat Video and Motion Array. [PrimCut's comparison](https://www.primcut.app/blog/best-premiere-pro-plugins) and [Voyager's survey](https://voyager.so/blog/ai-plugins-for-premiere-pro) help distinguish editing panels, hosted generation and separate applications. Affiliate links and vendor interests weaken those signals. None gives comparable install counts across the market.

I prioritized products appearing in several of those sources, then filled gaps with named Premiere products documented by their maker, particularly editing utilities, captions, speech restoration, production storage and delivery. For example, [iconik's published customer example](https://www.iconik.io/integrations/adobe-premiere-pro) describes editors working with proxies across different storage systems. That supports including asset management. The example says little about market share. PR numbers group workflows and carry no popularity order. Inclusion at the specialist end has lower confidence than cross-listed recommendations.

The 100 rows use **87 distinct source URLs opened in this pass**. The evidence field records page access. A catalogue entry can substantiate a product and host while leaving exact parameters, current version support or availability uncertain. Adobe's directory is the sole row URL for PR029, 039, 044–045, 054, 066–069 and 086–088. It mixes generations. Treat those as documented Premiere workflows with current support unconfirmed. PR007–009 share a [maker catalogue](https://knightsoftheeditingtable.com/) describing separate utilities. PR078 relies on an [editorial product listing](https://audiovideotools.com/supertone-clear). No binary, account, vendor development kit or implementation was exercised. Algorithms, limitations and tests in the last columns are proposed Craft work.

- Each suite contributes once. PR031 counts Sapphire once and evaluates a bounded Builder operation. PR032 includes the title and effects cases inside Continuum. PR033 is the separately available Mocha Pro product. PR015 combines the AutoPod pack. PR077 combines the CrumplePop inserts. PR020 uses the [current Animation Composer name](https://misterhorse.com/animation-composer-for-premiere), including its prior Premiere Composer identity.
- Panels must do something beyond supplying presets. Compare [Motion Bro's timing repair](https://motionbro.com/plugin/) and [AEJuice's editable versus rendered import](https://aejuice.com/blog/improve-render-speed-premiere-pro/). For PluralEyes only the [Premiere panel workflow](https://help.maxon.net/rg/en-us/Content/html/Pluraleyes-export-via-pluraleyes-4-panel.html) counts. [Maxon lists limited maintenance](https://www.maxon.net/en/product-detail/red-giant/pluraleyes). Treat it as a historical benchmark. PR023 is also based on [a dated review](https://premieregal.com/blog/2022/9/10/premiere-pro-fx-new-plugin-review).
- Excluded integrated Film Impact effects, [Premiere's included Frame.io panel](https://helpx.adobe.com/x-productkb/multi/install-activate-frameio.html), native transcript features, standalone XML round trips and repeated modules. PR100 is specifically the [Premiere extension that uses Topaz Cloud](https://docs.topazlabs.com/topaz-video/topaz-panel). A desktop upscaler alone would not qualify.

## Reading the verdicts

A full result means the named workflow has a coherent design path at the stated scale. It says nothing about proprietary algorithms, visual equality, other suite features, throughput or binary compatibility. Partial means a material step is lost or still needs a typed binding or qualified implementation. Blocked means the defining service, input or codec has no usable route. The test column describes observable future behavior, including refusals. No delivery gate has passed.

| IDs | Workflow | Full | Partial | Blocked |
|---|---|---:|---:|---:|
| PR001–018 | Editorial tools, timing and multicamera | 4 | 13 | 1 |
| PR019–030 | Captions, titles and asset panels | 5 | 7 | 0 |
| PR031–040 | Effect builders, grading and tracking | 8 | 2 | 0 |
| PR041–058 | Restoration, retiming and optics | 12 | 6 | 0 |
| PR059–073 | Graphics, transitions and finishing | 12 | 3 | 0 |
| PR074–076 | Pack import, search and take selection | 0 | 3 | 0 |
| PR077–081 | Speech restoration | 1 | 4 | 0 |
| PR082–088 | Collection, codecs and export | 0 | 5 | 2 |
| PR089–100 | Stock, shared storage and generation services | 0 | 0 | 12 |

Read the routes as Rust kit design descriptions. FilmCraft §§2–6 supply offers, clock resolution, project edits and output. The SDK §§5 and 7 define the callable surface. The permissions, limits, compute and document chapters constrain each call. Earlier FC inventory rows helped identify cases. The selected PR workflows have independent scopes and grades. All picture proofs use interpretable linear premultiplied inputs, a specified working space, a known time mapping and an admitted resource budget. Use 1080p or smaller for whole-frame analysis unless explicitly qualified. A processor's bound input grants no general project browsing rights.

## Traces that change the design verdict

### 1. PR015 and PR018 · A synchronized recording can still produce a bad edit

[AutoPod](https://www.autopod.fm/) describes multiple microphones and camera arrangements. Begin with a 24 fps sequence and 48 kHz mono recorders. A clap 2,105 samples late requires correction by 2,105 samples. Snapping the picture by one frame accounts for 2,000. Preserve 105 samples of remaining correction with its sign. A second clap 2,205 samples late indicates drift. Reject a constant-offset claim for that take.

Pin source, stream, channel, occurrence and time map for each approved window. A Job stores private evidence. Stage `clip.synchronize` with a fixed reference and signed offsets, then use `multicam.switchAngle` for picture alone. A single clip-bound analysis cannot read the other microphones. Revoke one stream before review and require no writes. Compare the uninterrupted audio with the switched sequence. Exceed the 1,000-step draft limit with individual switches and require a refusal or explicit smaller review.

### 2. PR017 and PR076 · A missing transcript word does not establish silence

[AutoCut's feature list](https://knowledge.autocut.com/en/article/what-are-the-10-features-available-in-autocut-ajr5se/) and [PrimCut's take selection](https://www.primcut.app/) lead to different edits. Verify pause candidates against actual sound. Pin each rejected take to its occurrence and word revision. A held or reversed instance may lack an ordinary word mapping. Ask for a decision on ambiguous content. Never cut all copies of a repeated phrase by text equality.

Snap padded silence inward and selected speech outward using native frame indices. With half-open removal spans [10,14), [13,17) and [17,20), D132 produces one ten-frame removal. A synced cue at 25 moves to 15 once. An absolute marker remains at 25. Present `timeline.extract` with original coordinates and every linked consequence. A sync-only track crossing the span, an invalidated transition or a stale review must prevent publication unless explicitly resolved. One list edit consumes one step but its byte cost still matters.

### 3. PR019 and PR025 · The cue text can be correct while the delivery fails

[Captioneer](https://www.captioneer.com/) motivates a word-to-graphic transformation. Keep transcript revision, speaker, source interval and graphic instance separate. Preserve protected intro and outro ranges. After a manual emphasis edit, only propose regeneration where the source and instance still agree. The design lacks a three-way conflict resolver for overridden titles.

[EZTitles' safe-area checker](https://eztitles.com/Webhelp/Plugins/AdobePremierePro/check_safe_area.htm) recalculates findings as global properties change. Supply identical cues with different outline widths near a safe edge, then change the font globally. A text-box check can pass both while one outline is clipped after final scaling. Require a projection of final styled ink bounds keyed to the output settings and a fresh check after correction. This is independent of successful import or burn.

### 4. PR031, PR034 and PR035 · What a preview actually proves

For [Sapphire Builder](https://borisfx.com/products/sapphire/), bind the same glow twice under different node identities. Publish only the second threshold. Store the child graph and lane map together under D129. Show the active child on its bound page. Reorder and reopen, animate the published lane, then compare just the changed child and final writer output. Reject cycles and detached targets. For [Looks](https://help.maxon.net/rg/en-us/Content/html/14-MBL-tool-chain.html), represent two predefined tool orders as one parameter. Exposure before a nonlinear shoulder and exposure after it should disagree on the same ramp.

D78 and SDK §5.12 let a mounted view display `ui.preview` with typed parameter overrides. The display gives the plugin no pixels and needs no `media.read`. Numbers extracted from picture require a separate route. Cancel must discard tentative changes. Comparing multiple new graph topologies with identical slider values would need separate validated graph drafts. Neither full row claims that gallery.

[Universe's Spectralicious transition](https://help.maxon.net/uni/en-us/Content/html/spectralicious-transition.html) also needs both source generations and saved randomized choices. Use the FilmCraft §4 fixture with four frames beginning at 22. Outgoing source frames are 26–29 and incoming 6–9. Progress runs 0, ¼, ½, ¾. At 26 only B remains. Restrict B's In to 7 and refuse before changing history. For a plain blend control, opaque red and 50% alpha blue at midpoint yield premultiplied (0.5, 0, 0.25, 0.75). An opaque result exposes a compositing error even if timing passed.

### 5. PR041, PR044 and PR033 · Frame access, saved analysis and remote plates

Use [Neat Video's profile workflow](https://www.neatvideo.com/features) with a genuinely flat patch and a detailed control. A 1920 × 1080 RGBA32F frame is 33,177,600 bytes. Read one frame per `OwnFrames` page in the Job. The five temporal neighbors including center are separately requested by the Processor at render, never passed as a single 165,888,000-byte analysis page. A 3840 × 2160 frame alone is 132,710,400 bytes, beyond the default 64 MiB page. Reject that read. A scaled proxy is unsuitable evidence for a full-resolution noise profile.

D61 ties reuse to verified content, stream, mapping, covered source range and rendition. Replace bytes halfway through the original without changing its size. A stale profile must not pass. Trim a stabilizer and preserve still-covered motion samples but solve the crop again. D82 gives [Mocha-style removal](https://borisfx.com/products/mocha-pro/) up to 32 local samples within ±10 seconds plus four distant anchors. Require a separate derived result or refuse a fifth necessary distant plate. A placement value is limited to 16 MiB and named blobs share a default 1 GiB package budget per document. Store tracks or features instead of indefinitely accumulating pictures.

### 6. PR046, PR049 and PR057 · A source time and a source identity are different promises

For [Twixtor](https://revisionfx.com/products/twixtor/premiere-pro/) provide frames at 0, 40 and 100 ms. A mapped request at 70 ms uses the last two presentations at fraction 0.5. A nominal 25 fps index would supply the wrong fraction. Test a reversed occurrence, a held picture with advancing effect keys, and a missing upper sample. D131 resolves the map once and rejects a missing required bracket. Duration, pitch and linked sound require an editorial change of their own.

[RE:Match](https://revisionfx.com/products/rematch/premiere-pro/) needs a synchronized second view. [Lenscare](https://www.frischluft.com/lenscare/) needs depth for its spatially varying blur. FilmCraft advertises clip and track references for `layers@1`, but SDK §5.1.5 accepts `NodeRef<kind::Layer>`. Require a typed host projection resolving clip or track, stage, time, occurrence, dimensions and grant before claiming that route. A reference supplied as an independent clip still requires `media.read`. An EXR decoder selecting a named plane does not expose a live auxiliary channel to arbitrary effects. Change only the hidden reference and require a cache miss, then revoke its grant and reject dependent output.

### 7. PR077–081 · Model admission and a live audio block

[DialogueEnhance](https://fxfactory.com/info/dialogueenhance/) motivates a local chain of noise estimation, EQ and compression. Arm a preallocated processor with measured latency. Mix a delayed dry branch back in and test onset alignment, automation at a block boundary and the final tail. At 48 kHz a 480-sample period lasts 10 ms. With that period the CPU stop threshold is 20 ms. A wall-clock deadline miss and a CPU trap have different consequences.

[dxRevive](https://fxfactory.com/info/dxrevive/) targets missing speech components. [DeRoom](https://fxfactory.com/info/deroom/) separates reflections from direct sound. D120 and D123 prohibit model-service calls inside `audio.effect`, including offline export blocks. A separately authorized Job can prepare source-timed results only for a qualified local graph. Test a split at the overlap boundary, a slipped clip with uncovered samples and a canceled analysis. A dry live substitute must never become accepted final output. Verify CrumplePop plug-in identity against [Boris FX's Adobe support page](https://support.borisfx.com/hc/en-us/articles/14456302361485-My-CrumplePop-plugins-are-not-appearing-in-Adobe-Premiere-or-Audition) separately from the standalone products advertised alongside it.

### 8. PR082–088 · An encoder is only one part of delivery

[PlumePack](https://www.autokroma.com/PlumePack) motivates a source used in two nested spans with different handles. Rebind each use into an independent destination project. The 4 MiB limit on each range read does not limit source length. Replace the original between reads and fail on the changed stamp. Cutting through a predicted frame may require earlier reference frames. Re-encoding or retaining the entire source loses packet-preserving trim.

For [BRAW Studio](https://www.autokroma.com/BRAW_Studio/User_Guide) invalidate proxies, thumbnails and analysis when a development setting changes. The named decoder remains unqualified. For [AfterCodecs](https://www.autokroma.com/AfterCodecs) pin the render preset separately from the target format, source revision, selected span and saved destination. Feed presentation-ordered picture and sound. Independently decode an output containing alpha and a delayed audio marker. Prove D191 by replacing the encoder input with a stale frame while leaving the effect callback successful. Publication must fail. Revoke the destination after broker handoff and before the first move. No sidecar or incomplete movie may escape an all-or-none run.

### 9. PR089–100 · A local substitute changes the user task

[Soundstripe](https://www.soundstripe.com/adobe-premiere) preserves edits when replacing watermarked audio. A manually supplied master permits a separately reviewed relink against expected identity, stream order and all uses. It cannot authorize purchase. [LucidLink](https://support.lucidlink.com/hc/en-us/articles/31125292192909-LucidLink-Panel-for-Premiere-Pro) distinguishes a pin from evictable range caching. A read grant on an existing file cannot inspect or change either service state. [Runway](https://help.runwayml.com/hc/en-us/articles/55121421123987-Using-Runway-Plugins-in-Adobe-Premiere-Pro) and [Topaz](https://docs.topazlabs.com/topaz-video/topaz-panel) involve an external account, a chargeable operation and a returned derivative. O12 leaves network, local-service and device phases closed under D67, even for optional declarations. Refuse before resolving a remote destination, reading media for transfer or spending credits. If that owner decision ever changes, qualify recipient, cancellation, retry, duplicate charging, returned media identity and user review separately.

## What would change the results

First prove a bounded image route all the way to an independently decoded FilmCraft file. Next resolve the typed second-input mismatch and full-resolution analysis paging. Those checks distinguish a valid clip effect from a pipeline that silently chooses another source or scale. For editing tools, prove a reviewed ripple with nested occurrences and a locked linked track. For delivery, test master settings, stream identity and output consumption under interruption. The 12 external integrations turn on a product decision, so adding more panel widgets cannot improve their grades.
