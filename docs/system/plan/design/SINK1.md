# SINK1 · Output routes in the three editors

> **Integrator note (Fable, 15 December 2026).** Task SINK1, returned by 08:16 UTC. A census of output routes in the
> three editors: [SINK1.tsv](SINK1.tsv), 272 rows. 80 routes have no specific qualification rule and 119 can deliver a
> wrong result on a traced branch. [D47](D47-output-routes.md) designs against it. Source reading only; not
> independently reviewed. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is
> in the [queue](QUEUE.md).

15 December 2026 · Task SINK1 · Sol Medium, not reviewed; source reading only.
Checkout HEAD pins: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`.

## Counts

A row is a consumer handoff or a branch with its own qualification. A frame can cross several rows.
The entry line is inside the taking function. Document landings include derived edits in place. Typed buffer includes
structured native models and derived values. A proposed handoff rule counts as coverage within its stated scope,
including source scope and structural preservation. A generic promise or a review request leaves the route uncovered.
Attribution identifies the earliest handoff citation found in the supplied material. SINK1 marks newly recorded rows.

| Editor | Route count | Screen count | File count | Clipboard count | Cache count | Document count | Process count | Device count | Bound count | Uncovered count |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| EffectCraft | 96 | 9 | 33 | 1 | 25 | 12 | 14 | 2 | 67 | 29 |
| FilmCraft | 74 | 14 | 29 | 0 | 13 | 9 | 5 | 4 | 53 | 21 |
| PhotoCraft | 102 | 9 | 44 | 3 | 7 | 32 | 4 | 3 | 72 | 30 |
| Total | 272 | 32 | 106 | 4 | 45 | 53 | 23 | 9 | 192 | 80 |

| Editor | Earlier-buffer count | Unfiltered count | Empty count | Error count | Unknown count | Plain-boundary count |
|---|---:|---:|---:|---:|---:|---:|
| EffectCraft | 35 | 18 | 2 | 1 | 40 | 72 |
| FilmCraft | 10 | 31 | 0 | 0 | 33 | 51 |
| PhotoCraft | 23 | 0 | 0 | 1 | 78 | 56 |
| Total | 68 | 49 | 2 | 2 | 151 | 179 |

## Uncovered routes

| Editor | Routes with no handoff binding |
|---|---|
| EffectCraft | Timeline interchange: timeline · Timeline interchange: picture sidecars · Watch Folder queue · MCP Contact Sheet reply · MCP Contact Sheet file · Pre-render: import and replace · Browser worker frame disk put · Browser worker layer disk put · Browser worker layer prefetch · Audio playback device · Audio scrub device · Source audio conform cache |
|  | Queue audio-only WAV/AIFF · Movie audio mux · Content-Aware Fill intermediate PNGs · Blender camera solve script · Legacy effect helper exchange · Legacy effect helper peer reply · Browser render download / ZIP · Home recent-project thumbnail · Autosave project / recovery data · Crash recovery open · Collect Files: referenced renders · Queue post-render import |
|  | Browser AudioWorklet · Create Camera from solved track · Video Preview window · Watch Folder status · Browser worker fill file |
| FilmCraft | Program monitor warm playback stand-in · Normalize Mix Track · AAF/OMF processed clip WAV · AAF/OMF video mixdown · Project Manager: copy previews · MCP app-mode Render Frame · MCP headless Render Frame · Automation window screenshot · Export mode preview · Browser AudioWorklet · Browser download / virtual writer · Embedded web host file handoff |
|  | Browser recovery snapshot · Browser recovery adoption · Export Captions · Transcript cache · Automation window screenshot file · Audio loudness prepass: temp PCM store · Audio loudness prepass: temp PCM reuse · Program RAM frame cache · Nested sequence waveform |
| PhotoCraft | File Export As · File Export As: preview · File Export As: multiple scales · Layer Export As (command) · Layer Export As (dialog) · Quick Export Layer PNG (UI) · Convert to Layers: retain Filters · Convert to Layers: preserve children · Paste copied smart layer · Filter dialog preview · Copy or drag layer to another document · Duplicate Layer to New Document |
|  | Autosave snapshot · Crash recovery restore · Automation render preview · Automation render preview to file · Automation Save / Export · Automation screenshot reply · Automation screenshot file · CLI convert · CLI run then save · CLI batch · Print portal staged PDF · Print portal spool handoff |
|  | Package relinked document · Flatten All Layer Effects · MCP app-mode Preview · Export As area precompose · Print dialog thumbnail · Merge Group |

Highest consequence among the uncovered routes:

- PhotoCraft File Export As can flatten the scratch document before encoder preflight could inspect its live filter.
- PhotoCraft Layer Export As has separate UI and command writers. The command can resize an isolated scratch copy.
- EffectCraft timeline interchange can publish edits and other sidecars even as an isolated picture render fails.
- EffectCraft Import and Replace can turn a pass-through queue picture into ordinary footage and rewrite its uses.
- FilmCraft AAF/OMF video mixdown has a separate rendered writer. The structural gate does not bind its pixels.

## Wrong buffers reachable on failure

Count 119 includes reachable fallback and stale-reuse branches. An earlier buffer can be a preceding effect stage
or a warm render. Unfiltered means the required effect is skipped while other processing can run. Empty covers
transparent samples or absent derived data on a miss. Unknown includes source-only and unresolved conditional cases.

| Editor | Outcome | Routes |
|---|---|---|
| EffectCraft | earlier buffer | Composition viewer CPU · Scopes · Take Snapshot · Locked viewer / stand-in · Desktop frame cache insert · Save Frame As PNG · Queue Save Frame As · Copy Frame · Create Proxy: movie bake · Queue movie: CPU/host conversion · Queue picture sequence · Queue GIF |
|  |  | Queue Skip Existing · Layered PSD export · Layered EXR export · Disk frame re-key · Read composition proxy · Control render.frame reply · Control render.frame PNG file · Control screenshot reply · Control screenshot file · Disk layer cache insert · Save Current Preview · Saved track / solve result reuse |
|  |  | Timeline interchange: picture sidecars · Watch Folder queue · Pre-render: import and replace · PhotoCraft flattened footage · PhotoCraft individual layer footage · PhotoCraft as Composition · Queue post-render import · MCP screenshot reply · Native queue overflow file · Video Preview window · Composition viewer RAM result |
| FilmCraft | earlier buffer | Program monitor warm playback stand-in · Trim A/B monitors · Read rendered video preview · Read rendered audio preview · Project Manager: copy previews · MCP app-mode Render Frame · Automation window screenshot · Export mode preview · Automation window screenshot file · Program RAM frame cache |
| PhotoCraft | earlier buffer | Canvas CPU · Canvas GPU · Native save: smart cache · Native save: thumbnail · Native save: composite preview · Native save: full composite · PSD/PSB smart layer pixels · OpenRaster layer PNGs · OpenRaster merged image · OpenRaster thumbnail · Flatten Image · Rasterize Smart Object |
|  |  | Convert to Profile: rasterize placed · Smart layer refresh · Smart Filter stage cache · Nested linked PSD or native source · Flatten All Layer Effects · Export As area precompose · Print dialog thumbnail · Composition prefix cache put · Composition prefix cache hit · Stamp selected layers · Merge Group |
| EffectCraft | unfiltered | Browser viewer frame reply · Lottie / dotLottie export · CLI render / queue · CLI render-frame · MCP headless render.frame reply · MCP headless render.frame to file · MCP Contact Sheet reply · MCP Contact Sheet file · Browser worker frame disk put · Browser worker layer disk put · Audio playback device · Audio scrub device |
|  |  | Queue audio-only WAV/AIFF · Movie audio mux · Browser render download / ZIP · Browser AudioWorklet · Custom render-queue sink · Browser queue returned file |
| FilmCraft | unfiltered | Program monitor CPU frame · Source Monitor: nested / generated · Source still · Export Frame / Program still · CLI still · Multicam grid · Apply Match from clip and reference · HDR scopes · Write rendered video preview · Write rendered audio preview · Export movie: CPU conversion · Export numbered frames |
|  |  | Export GIF · Export MXF file set · CLI movie/queue export · Playback audio device · Scrub audio device · Source audio device · Audio-only export · Essential Sound loudness / analysis · Normalize Mix Track · AAF/OMF processed clip WAV · AAF/OMF video mixdown · MCP headless Render Frame |
|  |  | Source monitor scrub device · Browser AudioWorklet · Audio loudness prepass: temp PCM store · Audio loudness prepass: temp PCM reuse · MP3 audio export · Quicktime or MP4 audio mux · Nested sequence waveform |
| EffectCraft | empty | Expression sampleImage result · Auto-trace |

EffectCraft's legacy slot returns `before` on error (`crates/effects/src/plugin.rs:724`). A later successful call
clears the diagnostic. FilmCraft's unknown native effect arm skips it (`crates/render/src/effects.rs:508`), and DSP
mappings omit unavailable inserts. PhotoCraft's smart-filter loop takes its incoming stage when a plugin rerun returns
`None`. Direct destructive Apply returns an error. Rasterize can also fall through to empty smart content on a cache
miss. PSD/PSB drops an unsupported filter descriptor with a warning. The cache or mask unmix supplies the layer pixels.

## Plain bytes and files

These handoffs require qualification through serialization or file reuse, including boundaries immediately downstream
of a typed input. A reader and a writer count separately. The receipt design is proposed. The row notes name the gaps.

| Editor | Plain boundaries |
|---|---|
| EffectCraft | Desktop frame cache hit · Desktop frame cache insert · Frame cache packed read · Frame cache packed write · Browser viewer frame reply · Save Frame As PNG · Queue Save Frame As · Copy Frame · Create Proxy: movie bake · Set Proxy After Render · Queue movie: CPU/host conversion · Queue H.264: direct GPU YUV |
|  | Queue picture sequence · Queue GIF · Queue WebM · Queue Skip Existing · Layered PSD export · Layered EXR export · Lottie / dotLottie export · Save as Template poster · Essential Graphics poster · Content-Aware Fill adopted layer · Idle-time frame persistence · Disk frame re-key |
|  | Read composition proxy · Control render.frame reply · Control render.frame PNG file · Control screenshot reply · Control screenshot file · Browser render queue offload · Browser analysis worker replies · Disk layer cache insert · Disk layer cache lookup · CLI render / queue · CLI render-frame · MCP headless render.frame reply |
|  | MCP headless render.frame to file · Save Current Preview · AEP export · Timeline interchange: timeline · Timeline interchange: picture sidecars · Watch Folder queue · MCP Contact Sheet reply · MCP Contact Sheet file · Pre-render: import and replace · Browser worker frame disk put · Browser worker layer disk put · Browser worker layer prefetch |
|  | Queue audio-only WAV/AIFF · Movie audio mux · Content-Aware Fill intermediate PNGs · Blender camera solve script · Legacy effect helper exchange · Legacy effect helper peer reply · Browser render download / ZIP · Home recent-project thumbnail · Autosave project / recovery data · Crash recovery open · Collect Files: referenced renders · PhotoCraft flattened footage |
|  | PhotoCraft individual layer footage · PhotoCraft as Composition · Desktop half-float disk frame read · Desktop half-float disk frame write · Queue post-render import · Browser AudioWorklet · Custom render-queue sink · MCP screenshot reply · Native queue overflow file · Watch Folder status · Browser queue returned file · Browser worker fill file |
| FilmCraft | Source still · Export Frame / Program still · CLI still · SDR scopes · Read rendered video preview · Write rendered audio preview · Read rendered audio preview · Create Proxy · Attach Proxy · Export movie: CPU conversion · Export movie: GPU float · Export movie: direct GPU RGBA8 |
|  | H.264 prepared plane substitution · Export caption sidecar · Export numbered frames · Export GIF · Export MXF file set · CLI movie/queue export · Audio-only export · AAF/OMF processed clip WAV · AAF/OMF video mixdown · AAF interchange payload · OMF interchange payload · FCP7 XML / FCPXML |
|  | EDL / per-track EDL · OTIO export · Native selection project · Save as Template · ALE source log · Project Manager: copy previews · MCP app-mode Render Frame · MCP headless Render Frame · Automation window screenshot · PhotoCraft footage · Browser AudioWorklet · Browser download / virtual writer |
|  | Embedded web host file handoff · Browser recovery snapshot · Browser recovery adoption · Desktop recovery journal · Desktop recovery candidate · Restore as Copy · Export Captions · Transcript cache · Read source proxy · Automation window screenshot file · Audio loudness prepass: temp PCM store · Audio loudness prepass: temp PCM reuse |
|  | MP3 audio export · Quicktime or MP4 audio mux · Program RAM frame cache |
| PhotoCraft | Native save: smart cache · Native save: thumbnail · Native save: composite preview · Native save: full composite · Flat image export · Streamed PNG · PSD/PSB smart layer pixels · PSD/PSB smart filter descriptor · Layered TIFF · OpenRaster layer PNGs · OpenRaster merged image · OpenRaster thumbnail |
|  | PDF export · Batch and droplets · Image Processor · Export Data Sets as Files · Layers to Files · Artboards to Files · Artboards to Files: web-format encoder · Artboards to PDF · Quick Export · Save for Web · Share · Generate Image Assets |
|  | Render Video: GIF · Render Video: image sequence · Export Color Lookup Tables · Copy Merged · OS clipboard image mirror · Export Smart Object Contents · Package linked media · File Export As · File Export As: preview · File Export As: multiple scales · Layer Export As (command) · Layer Export As (dialog) |
|  | Quick Export Layer PNG (UI) · Autosave snapshot · Crash recovery restore · Nested linked PSD or native source · Automation render preview · Automation render preview to file · Automation Save / Export · Automation screenshot reply · Automation screenshot file · CLI convert · CLI run then save · CLI batch |
|  | Print to PDF · Print portal staged PDF · Print portal spool handoff · Package relinked document · MCP app-mode Preview · Save PSD/PSB streamed model · Headless automation Render Video · PDF print spool |

## Suspected or partly traced

- FilmCraft Transmit Multi-Camera View and External Video Output have stored settings. No device handoff was found.
- PhotoCraft drag to an open document is anchored. No outbound OS drag-image or promised-file writer was found.
- EffectCraft bridge contact sheets can return PNG. The backend refuses a bridge file write. No other entry was found.
- PhotoCraft Color Lookup Tables has a writer anchor. Smart-surface contribution to its lattice remains unresolved.
- App-owned handoffs are included. Platform encoders, printer backends and shared callbacks were traced to their app
  boundaries where dependency implementation or platform-specific behavior stays open.

## Repeat the search

Run `rg --files` for `export`, `encode`, `clipboard`, `drag`, `thumbnail`, `proxy`, `preview`, `cache`, `autosave`,
`recovery`, `print`, `share`, `automation`, `cli`, `capture`, `screenshot`, `render_queue`, `interchange`, `recording`,
`audio`, `control`, `services`, and `watch_folder`. Inspect `apps/` and `crates/` in each pinned checkout.
Run `rg -n -i` for `fs::write`, `File::create`, `write_all`, `encode_png`, `write_png`, `data:image`,
`write_clipboard`, `set_image`, `download_blob`, `request_screenshot`, `ScreenCapture`, `drag.?out`, `render_frame`,
`write_render`, `save_with_renderer`, `flatten`, `put_frame_f16`, `playback_mix`, `scrub_mix`, `copy_preview`,
`screenshot_reply`, `on_write`, `post_message`, `transmit`, `decklink`, `syphon`, `spout`, and `external monitor`.
Use `-g '*.rs' -g '!**/tests/**' -g '!**/*test*.rs' -g '!**/xtask/**'` for the broad pass, then check adjacent
Rust and browser JS. Follow command registrations and callbacks to consumers. Inspect cache writes and hits separately.
Look for `None`, `before`, pass-through, warm-hit and omit paths. Match against D04, D06, D07, D08, D21, D33, D34,
R06b, R07, R08b, R19c and R38. No artifact was rendered and no tests or builds ran.

## Census against type

A source census gives regression fixtures and a map for the pinned builds. Closure requires a type and API boundary.
The reviews missed whole sinks. This sweep still found a second video window, browser audio and portal staging.
Construct a qualified result only after checking the expected producer set, demand and current authority. Require it
at publication, adoption and cache APIs. Carry sealed receipts through readback, encoding and file persistence and
verify them again at ingress. Give raw writers to those checked adapters. Private work can hold unqualified buffers.
