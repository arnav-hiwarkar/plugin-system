# Media, inference and services

[AE tasks](ae.tsv) · [Premiere tasks](pr.tsv) · [Capability map](capabilities.md) · [Review record](reviews.md#results)

**Ask what crosses the boundary.** A file reader can parse a selected animation.
A playback decoder must also get the right packet after every seek. An editor can render
a local template without acquiring its source pack. A model can run offline while a
second step sends the transcript away. Four grades change among the 63 tasks
checked here. They cover all 57 rows mapped to `codec`, `writer`, `model` or `service`
plus AE074, AE083, AE087, PR042, PR074 and PR080. The tests below are proposed controls.
See [scratch results](reviews.md#10--media-inference-and-services) separately.
API 4 at `fe0fa21` and the delivery gates stay unchanged.

## Four grade changes

| ID | Change | What decides the grade |
|---|---|---|
| AE087 | Partial → Full | [Maxon Studio](https://help.maxon.net/mxs/en-us/Content/html/Edit_Page.html) fills all placeholders on a supported template. Browse local templates, choose two uses of one master, fill both exposed media slots and edit the title on only one use. Lock its second slot and require zero changes. |
| AE092 | Full → Partial | [Influx](#from-bytes-to-pictures) needs direct playback of an imported container. The SDK supplies a header reader and packet rings. It leaves the connection between them unspecified for plugin-owned demux. |
| AE093 | Partial → Full | [Bodymovin](https://aescripts.com/bodymovin/) supports a subset of shapes and trim operations. A scoped command can read the authored data and write JSON. No queue projection is needed for the tested paths and easing. |
| PR074 | Partial → Full | [AEJuice](https://aejuice.com/blog/improve-render-speed-premiere-pro/) offers a rendered alternative for some graphics. Losing controls on that branch and disabling unavailable choices are both expected. Keep a text override on one of two graphic instances. Reject a previously valid video choice after the pack changes. |

Use [typed slots and overrides](../document-api.md#71-motion) for AE087. Bind an admitted
media ID to each (nested layer, control) pair after `can_override`. Check both master and
instance revisions. Do not relink the source globally. At EffectCraft `c365cc90aa69`,
`crates/project/src/item.rs:27` uses a u64 ID. The conversion to f64 in
`crates/engine/src/cmd/essential.rs:658` merges 2⁵³ and 2⁵³+1. Preserve both exactly or
reject before conversion. This stress case assumes no particular allocator reach.

For PR074 offer a native `asset.template` with per-clip overrides. The [typed shelf](../kinds.md#assetsource1)
has no video drop. For a local pre-render resolve a separately granted file, use
`tx.add_asset` and [insert the clip](../document-api.md#72-timeline) on the reviewed track.
Reject a stale file or locked target before committing. AE086 stays partial because
[pack acquisition](https://aejuice.com/product/booster-pack/) also requires a download.
Neither grade assumes foreign template execution.

## From bytes to pictures

The [clean kit baseline](../../redesign/BASELINES.md) at `7c9c70be34e1` contains
`ext-core` and `ext-store`. Neither supplies the proposed codec runtime.

Use the [importer](../kinds.md#ioimporter1) for picked bytes and a reviewed private import
draft. Choose by declared format, magic or explicit user choice. Parse inside guarded Wasm
in the editor. Validate lengths, offsets and expanded bounds before allocation. A referenced
sibling file needs its own grant. Never run a script from the file. The [native alternative](../native.md)
is withheld on every target. It would require a qualified desktop helper with a linked
memory-only implementation, verified dependencies and the same bounded buffers. A native
grant cannot launch an encoder, load a foreign plugin, open a path, contact a companion,
activate a licence online or reach a hardware encoder.

**The missing handoff.** [FilmCraft](../apps/filmcraft.md#media-streams-and-delivery) assigns
demux to the codec. [SDK §5.11](../sdk.md#511-providers) gives `CodecOpen::Decode` a bounded
reader. Then `seek` returns a `SeekPoint`, `decode` consumes `Packets`, and `NeedInput`
doesn't say which file bytes to supply. Buffer work has no host calls. A known host
demuxer can supply packets for a supported subset. A plugin parsing an unfamiliar
container cannot assume that arrangement. An importer index by itself cannot feed a ring.

**Proposed adapter work, subject to API review.** For an indexed source let the importer
seal a paged packet map against the authorized source generation, parser identity and
options. Bind each stream ID and time base to checked byte spans, decode and presentation
times, duration and a decodable predecessor. The kit verifies each end with checked addition,
charges the index and outstanding pages, and fills the selected stream's rings off the render
thread with reads of at most 4 MiB. Split reads may assemble one bounded packet. Reject a
packet larger than the admitted slot. Retire old requests on seek, reset codec state, then
decode forward. A pending read can resume only under the same source and seek generation.
Reject unindexed or data-dependent refill until separately specified. This grants no file
operation to a running decoder.

| ID | Distinguishing test for the adapter |
|---|---|
| AE092 | Bind [Matroska](https://www.autokroma.com/Influx/) and the chosen reader to EffectCraft footage (`project/src/footage.rs:201` under `crates/`). Start audio two ticks late. Split one packet across byte 4,194,304. Use presentation ticks 0,2,5,9,10,13 and decode indices 0,3,1,2,5,4. Seek 10→2→13 from a valid predecessor. Reject a late page from seek one even at the same file stamp. |
| PR084 | [Autokroma](https://www.autokroma.com/Influx/Requirements) warns of Premiere importer conflicts and first-stream padding or truncation. Pin selection per source. Keep a shorter first stream and a longer second one separately identifiable after reversing file order. Reject ambiguous IDs. FilmCraft `05825bc05f5a` lists audio in file order at `crates/media/src/lib.rs:170–193`. |
| PR082 | [PlumePack](https://www.autokroma.com/blog/PlumePack-Options-Explained) warns of black leading B pictures. Use two nonblack ones and two nested uses with different handles. Reopen with originals removed and compare dependency bytes and first visible frames. Report whole-file copies and [detached proxies](https://www.autokroma.com/blog/PlumePack-Limitations-Known-Issues) separately. |
| PR086 | [Adobe](https://helpx.adobe.com/premiere/desktop/use-premiere-with-other-apps/plug-ins.html) lists GXF import. The [Lite table, p. 6](https://www.drastic.tv/images/documentation/mediareactor_lite_adobe.pdf#page=6) marks a licensable MOV DNxHD pair read/write. This does not establish both in one edition. Admit each direction separately. Refuse a reference movie pointing at an unapproved file. |
| PR088 | For the [bundled EXR case](pr-evidence.md#product-ledger) import two equal beauty frames with different depth and start timecode. Select depth separately. One named layer decoded to picture cannot preserve all unnamed or unselected channels through export. |

### What the writer receives

AE095 keeps full credit for **one software MOV profile**. [AfterCodecs](https://www.autokroma.com/AfterCodecs/) lists
compressed MOV. Use a software ProRes 422 profile and stereo PCM as our proposed test pair.
Use RGB output and verify the encoded profile. EffectCraft `c365cc90aa69`,
`crates/export/src/encode.rs:235–278,382–384`, promotes RGBA to 4444 and emits one
immediate ProRes packet per picture with zero composition offset and an empty flush.
Supply the approved picture and mix via [`Streams`](../sdk.md#511-providers).
Require the matching host container for `Output::Mux`. Inject a delayed last packet
and require the exporter to submit it before returning. Only a separate
[codec](../kinds.md#iocodec1) exercise tests a full one-slot ring, resumption without
replaying input, unequal presentation and decode timestamps and directional drain.

At 30000/1001 fps, five frames span 8,008 sample frames at 48 kHz. Floor absolute
boundaries for this fixture. The counts are 1601,1602,1601,1602,1602. Rounding each
duration to 1602 adds two. Put opposite impulses at left 0 and right 8007. Give pictures
2–5 distinct labels and matching PCM cues at 1601, 3203, 4804 and 6406. Require
[writer coverage](../adapter.md#what-reached-the-writer) before handoff. Decode the
movie independently. Repartitioning packets must preserve alignment. Swap just two
interior cues and require failure even with both endpoints and the total intact.

PR085 stays partial. [Premiere export](https://www.autokroma.com/AfterCodecs/Premiere_Pro)
distinguishes multichannel mono from separate tracks. FilmCraft
`crates/export/src/registry.rs:10–17,35–45,64–82` exposes packet duration, composition
offset, priming and timed flush. Preserve these through the app adapter along with the
input track IDs. Require distinct approved feeds for stems. Two mono tracks and one stereo
track can have identical interleaved samples. Decode the track table as well as the audio.
Test alpha separately with a profile that carries it. Run the [queue command](../roadmap.md#cases-the-caller-must-exercise)
without a saved write grant and require zero new rows. Restore it and confirm the two
marker ranges. The [exporter](../kinds.md#ioexporter1) must work without guest
`files::Save`. The host owns the destination and publishes the stage.

| ID | Additional export or import check |
|---|---|
| AE093 | Read [contours, scopes and keys](../document-api.md#contents-controllers-and-pins) under document scope. Serialize two groups with equal endpoints but different easing. Verify the midpoint and edit one path after independent import. For lengths 2 and 6 at half trim, expect (1,3) per path or (2,2) together. Preserve grouping where representable or refuse before staging. |
| AE094 | [Static gradient stops](https://lottiefiles.com/plugins/after-effects) map to typed paint. Choose an animation by ID from a [multi-animation file](https://docs.lottiefiles.com/en/integrations/after-effects/03_import). Change one stop and swap a same-name bitmap. Reject the changed digest. A comp preview cannot verify playback of the delivered archive. |
| AE096 | For [GifGun](https://extrabite.io/products/gifgun/) check all cumulative centisecond delays within half a tick. Four delays of 5 cs then twenty of 4 cs end correctly but show frame five at 20 cs instead of 16⅔. Require explicit retiming or decline 120 distinct frames in a second with positive integer delays. |
| AE097, AE099 | Change a [work-area preset](https://support.dataclay.com/templater/content/how_to/output/rendering_versioned_video_in_a_batch_process.htm) after enqueue and rename a [label](https://aescripts.com/queuemaster/) to match another. Frozen output stays unchanged. Next enqueue must resolve both preset class and label identity before reserving a name. |
| AE011, AE079 | [Mesh motion](https://aescripts.com/lockdown/) uses the plugin's own sampled vertices. A [gallery](https://www.videocopilot.net/blog/2016/10/new-workflow-plug-in-fx-console-is-now-available/) needs a separately approved pixel capture. Remove frame two from a staged mesh set and deny a new capture. Neither route may fill its hole from the viewer. |
| AE074, AE075 | Parse a picked [WebVTT](https://aescripts.com/pt_importsubtitles/) with a literal URL in cue text. Leave it inert. A [link import](https://aescripts.com/subtitle-pro/) cannot fetch that URL. Truncate the final timestamp and require a report before any layer is made. |
| PR005, PR009 | Write a [CSV](https://knightsoftheeditingtable.com/chronicler) through a scoped command. A log needs no rendered streams. Change the project folder under a [destination rule](https://knightsoftheeditingtable.com/compass). Require fresh resolution, never change global path defaults or follow an old name into another root. |
| PR024, PR025 | A parsed [caption](https://fxfactory.com/info/captionburner/) can pass interval validation yet lose inline style at burn. Apply [safe-area checking](https://eztitles.com/Webhelp/Plugins/AdobePremierePro/check_safe_area.htm) after changing only outline width. If final glyph bounds are unavailable, withhold clearance. |

## Models and local assets

Under [D123](../compute.md#model-validation-and-admission), qualify one graph per asset,
pin every edge including preprocessing and output units, and charge simultaneous live
storage. A 4 GiB pack ceiling says nothing about the 1 GiB per-tensor limit. One
4096 × 4096 × 17 f32 activation takes 1,140,850,688 bytes. Test rejection before
allocation. A tile plan must preserve the graph's actual dependencies. A missing model
is a failed dependency even if an all-zero mask would be a legitimate result.

| ID | Required result and counterexample |
|---|---|
| AE013, PR055 | [Portrait isolation](https://aescripts.com/goodbye-greenscreen/) without a clean plate and [main subject extraction](https://fxfactory.com/info/backgroundremover/) differ. Follow fine hair, then substitute a moving toy. Test matte opacity at the edge separately from selection of the intended subject. |
| AE014, PR056 | [Blace](https://docs.blaceplugins.com/blace-2.html) can put boxes in alpha. [Face Blur](https://fxfactory.com/info/faceblur/) tracks individual faces. Exchange two faces under occlusion. Covering both may satisfy indiscriminate blur but fails selected-only redaction. Flag ambiguity and withhold final delivery. |
| AE015 | [Video depth](https://docs.blaceplugins.com/depthscanner2.html) uses multiple frames. Keep a surface at 4 as the visible far endpoint changes from 8 to 16, near zero. Frame normalization changes ½ to ¼. Compare raw and fixed guide values after a seek. A separate whole-shot Job is our alternative. |
| AE038 | For [learned retiming](https://revisionfx.com/products/twixtor/) estimate flow from two images, then warp by the resolved fraction. A model needing a separate scalar time input cannot simply bind it as an image. Reuse the pair at ¼ and ¾. The outputs must differ. |
| AE044, AE045, AE046 | [In-place enhancement](https://revisionfx.com/products/rezup/), [10× enlargement](https://aescripts.com/scaleup) and [16× pixel count](https://aescripts.com/neural-enhancement-suite/) are distinct. From 160×90 expect 160×90, 1600×900 and, at equal aspect, 640×360 respectively. Change only the second model digest and disallow reuse of the old final result. |
| PR042, PR016 | [Automatic skin masking](https://digitalanarchy.com/beauty-box-video/) and [chapter detection](https://www.firecut.ai/) describe results. Neither establishes the graph. Vary the light without moving a face. Move the topic change while keeping every silence interval fixed. A static key and a silence detector respectively miss these cases. |
| PR075 | [Jumper](https://getjumper.io/) supports local search after setup. Bind both encoder pins and transforms to one vector space. Change one pin while preserving dimension. Invalidate the old index. Filter by grant and revision before top-k. At 512 f32 values, 131,072 rows fill the default 256 MiB index before metadata. |
| PR076 | [Local transcription](https://docs.primcut.app/features/rough-cut) can precede [hosted judgment](https://docs.primcut.app/getting-started/engines-and-api-keys) which sends transcript text via PrimCut to Anthropic. Deny that step even with audio upload disabled. Retain manual choice by word occurrence. Require a true duplicate before trimming. |
| PR077, PR078 | Prepare [rustle reduction](https://borisfx.com/products/crumplepop/) against the actual upstream audio. Changing insert order invalidates it. For [three live gains](https://antinodeaudio.com/clear), feeding new unprepared speech exposes the loss. Three stereo f32 stems at 48 kHz for 16 minutes need 1,105,920,000 bytes, beyond the default document allowance. |
| PR079, PR081 | Use band-limited speech for [missing-frequency repair](https://fxfactory.com/info/dxrevive/) and a direct impulse with a delayed copy for [room suppression](https://fxfactory.com/info/deroom/). Check overlap across a split and refuse a slip outside prepared coverage. A smoother noise floor proves neither. |
| PR080 | [DialogueEnhance](https://www.accentize.com/products/DialogueEnhanceUserManual.pdf#page=1) uses machine learning. Full applies to the scoped estimator, EQ and compressor, implementable as compiled DSP. Change spectral tilt at fixed RMS, then level at fixed tilt. Verify independent responses and dry-path alignment. No learned equivalence or loudness module is claimed. |

**Kit and hosts.** [Raster inference](../sdk.md#515-extensions-other-times-other-layers-sound-nesting-models-files)
returns images. Use a declared [session Job](../sdk.md#local-model-service) for counted detections,
typed tensors or indexing. The people-data declaration is session-only. A raster
entry cannot declare it. Use a reviewed Job result where required. Under
[D97](../permissions.md#6-files-and-private-data) retain sensitive results only in the scoped
cache or index. Reject face tracks in placement blobs, settings or Job cursors even with
`OwnData`. Test Clear followed by a seek. Release requires named review and destination
authority. A renderer cannot lazily reopen a private index. For a live, anonymous image mask
verify that the route needs no people records before offering it. FilmCraft's `clip@1` provides
bound audio analysis. Neither editor can call inference inside an audio block, even offline.

**EffectCraft adoption.** There is no live extent change. A [sealed raster](../sdk.md#79-pixels-in-session-code)
cannot serve directly as a [media input](../document-api.md#producing-and-adopting-pixels). In a Job
assemble verified tiles, encode a numbered sequence to a reviewed destination and wait for
settlement. Obtain input grants on the actual files, verify digests, explicit frame rate and
numeric order, then stage `tx.add_asset` under edit authority. Refuse missing or duplicate
indices. Cancel between publication and adoption. Files remain, the project stays unchanged.
Do not infer variable-rate timing from numbering.

**Asset access.** AE090 [supports offline packs](https://mtmograph.com/products/boombox). In the [cue workflow](https://boombox.mtmograph.com/screens/browse)
put a sound at frame 18 with cue 12. Move the playhead to 42 and insert a sound with cue 5.
Aligning to the playhead starts it at 37. Aligning to the first cue starts it at 25.
EffectCraft still lacks panel sound audition. A thumbnail cannot supply it.

## All twenty blocked workflows

Keep the refusal specific. Reject even optional closed-service declarations before lookup
under [D67 and O12](../decisions.md#left-for-the-owner). An offline feature file authorizes
no communication. In a local-only package, the allowed operation in the table must stand
alone. Test with a warm cache and an unavailable peer. A helper, URL action, watched file
or host command cannot relay the refused request.

| ID | Essential dependency | Distinguishing refusal |
|---|---|---|
| AE083 | [User-defined while loop](https://docs.mamoworld.com/automation-blocks/block-reference/loops/) | Reject the program before the first edit. D94 permits finite declared actions with typed conditions. |
| AE088 | [Live layer transfer](https://battleaxe.co/overlord/docs/illustrator) | Split a nested group with an empty parent. A [sealed static path](../document-api.md#static-vector-transfer) has neither the hierarchy nor control of another open app. Replay returns status only. |
| AE089 | [Federated stock search](https://mtmograph.com/products/wander) | Give two providers identical filenames. A cached hit cannot satisfy a new provider query. |
| AE091 | [Online geography](https://aescripts.com/geolayers/) | Pan outside local tiles. Refuse primary and alternate lookups. Keep the uncovered area visible. |
| AE098 | [Workers and monitoring](https://aescripts.com/bg-renderer/) | A queue event grants neither process control nor a remote callback. Deny each independently. |
| PR007 | [Image clipboard](https://knightsoftheeditingtable.com/arrow) | Refuse both copy and paste. A text grant cannot tunnel image bytes. PR008 remains partial because local bindings still work without its [external URL trigger](https://knightsoftheeditingtable.com/spell-book). |
| PR083 | [BRAW development](https://www.autokroma.com/BRAW_Studio/User_Guide/) | No qualified decoder for the named format. With a supported RAW control distinguish absent, denied and changed sidecars. Invalidate proxy, thumbnail and analysis after a master change. |
| PR087 | [Daniel2 and NVIDIA export](https://www.cinegy.com/news/cinegy-announces-new-daniel2-plug-in-for-adobe-creative-cloud) | Historical CPU support for Daniel2 does not qualify a decoder here. Even a successful software decode would leave the requested hardware export unavailable. |
| PR089 | [Subscription marketplace](https://motionarray.com/integrations/adobe/) | Keep a cached template usable on its own terms. Refuse a new account download. |
| PR090 | [Signed-in music](https://www.epidemicsound.com/plugins/adobe/) | A local excerpt cannot furnish an authorized selection from the remainder of a remote track. |
| PR091 | [Stock delivery](https://www.storyblocks.com/adobe-creative-cloud-plugin) | Change only requested resolution. A cached preview cannot create a full-resolution bin item. |
| PR092 | [Stem download](https://help.artlist.io/hc/en-us/articles/29671537279901-Using-the-Artlist-Library-extension) | An aligned mix preview conveys no isolated tracks. Leave track count unchanged. |
| PR093 | [Browser checkout and replacement](https://www.soundstripe.com/adobe-premiere) | Two trimmed preview uses stay untouched. A separately supplied master allows reviewed relink only. |
| PR094 | [Historical comp replacement](https://www.pond5.com/adobe) | [Support ended with CC 2017](https://www.pond5.com/help/en/articles/10086128-why-can-i-not-see-all-my-files-or-purchases-in-the-add-on). Matching dimensions alone cannot turn a comp into a purchased master. |
| PR095 | [Collection check-in](https://www.iconik.io/integrations/adobe-premiere-pro) | A saved local revision with the right name cannot advance a collection version. |
| PR096 | [Managed subclip](https://help.ipv.com/docs/how-to-import-assets-into-an-adobe-project) | Change the administrator's proxy profile while local bytes stay fixed. Refuse to claim that rendition or silently import the whole source. |
| PR097 | [Pin versus evictable cache](https://support.lucidlink.com/hc/en-us/articles/31125292192909-LucidLink-Panel-for-Premiere-Pro) | For a 20-second interior use, 5% handles at each end give 22 seconds. Local coverage says nothing about parent pin state or eviction. |
| PR098 | [Billed restyle](https://help.runwayml.com/hc/en-us/articles/55121421123987-Using-Runway-Plugins-in-Adobe-Premiere-Pro) | Switch workspaces. Reject before submission. The vendor says a submitted generation cannot be canceled. A local Cancel cannot recover credits. |
| PR099 | [Server-side sketch edit](https://higgsfield.ai/plugins/premiere-pro) | A local stroke permits neither upload of its underlying frame nor authenticated inference. |
| PR100 | [Cloud enhancement queue](https://docs.topazlabs.com/topaz-video/topaz-panel) | Keep HD sequence size, requested 4K and placement above the selected clip separate. A local desktop render or bin item proves no cloud return. |

**FilmCraft relink control.** At `05825bc05f5a`, `crates/engine/src/relink.rs:29,35–60`
samples the first and last MiB of a long file. In a 2,097,153-byte all-zero source,
changing byte 1,048,576 to any nonzero value keeps the same candidate identity.
Use the fast match only for discovery. Recheck the admitted digest, replacement stamp,
stream map, interpretation and every affected use before [relink](../document-api.md#producing-and-adopting-pixels).
Undo restores the original. Even a complete content match establishes no entitlement.
