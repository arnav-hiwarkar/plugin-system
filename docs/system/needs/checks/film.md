# Check of `needs/film.md`

12 December 2026 · Review of research, not a plan of record · Part of `docs/system/needs/checks/`, under
[the spine](../../00-spine.md) · Checks [FilmCraft under editorial load](../film.md)

Nothing in the design is built. Line numbers are those of the chapters on this date.

## 1 Verdict on the research file

1. Trust its reading of the design. Of 50 citations I opened, none is wrong, eight are weak and five miss a section.
2. Trust its product facts for verdicts. Of 23 claims checked, none is flatly wrong, two are unsupported, three
   need a correction and three could not be checked. No verdict rests on the unsupported ones.
3. All nine of its reconciliation items are real: eight contradictions and one faulty example. I confirm six more.
4. Its verdicts are a little too harsh on Blocked and one Buildable is too kind. I change four of thirty.
5. It applies "Blocked" unevenly. Continuum is a Loss because its filters work. Mocha is Blocked although its
   tracker, masks and insert work. I use one rule for both.
6. Its gap list mixes three things: missing contracts, contradictions between chapters, and FilmCraft features
   that have nothing to do with plugins. Only the first two are work for this design.
7. Most proposed changes are larger than needed. G-FLM-01, 02, 03 and 11 each have a smaller fix in text the
   design already has.
8. "Owner decision required" is on all 17 gaps. I find it justified on six.
9. It missed the hardest limit for camera raw: the native helper profile forbids what vendor decoders do.
10. Its fixtures in section 5 are correct. I rechecked every number in them by hand.

## 2 Product facts checked

Read on 12 December 2026. I read search-result extracts of the pages below, not the full pages, unless noted.
Queries held only product and vendor names. "File" is where the claim sits in `film.md`.

| # | Claim in the file | File | Verdict | Source |
|---|---|---|---|---|
| 1 | Adobe names over 90 former Film Impact effects and transitions in Premiere 26 | §2, P03 | Confirmed with a correction: the 90 arrived in 25.5 (September 2025); 26.0 only dropped the names | S1, S2 |
| 2 | Premiere warns and repeats edge frames when handles run out | P03 | Confirmed | S3 |
| 3 | Frame.io V4 panel ships in Premiere 25.6 and later; the older Comments panel differs | §2, P17 | Confirmed | S4 |
| 4 | Neat Video radius 2 asks for five frames | P06 | Confirmed as arithmetic (radius 1 is three frames). Maximum radius is 5 by a third party only | S5 |
| 5 | Neat Video quick start "changes radius from two to one" | P06 | Unsupported: not in the extracts I could read | S6 |
| 6 | Dehancer Pro: over 60 film profiles, over 130 camera profiles, DWG, ACES, Cineon, GPU needs by platform | P09 | Confirmed | S7, S8 |
| 7 | Syncaila: 20-day trial, Final Cut XML 7 and X, AAF | P13 | Confirmed from reseller and listing pages; vendor guide not opened | S9 |
| 8 | PluralEyes is in limited maintenance | §2 | Confirmed: since 1 February 2023 | S10 |
| 9 | AfterCodecs: MP4 and MOV, H.264, H.265, ProRes, HAP; one user, two computers not at once | P19 | Confirmed | S11 |
| 10 | PlumePack free mode below 60 GB | P24 | Confirmed with an omission: the vendor also states a 500 GB monthly cap and marked output files | S12 |
| 11 | AutoPod: up to ten cameras and ten microphones | P29 | Confirmed | S13 |
| 12 | Mister Horse: over 500,000 editors, over 500 text presets, renamed from Premiere Composer | §2, P22 | Confirmed | S14, S15 |
| 13 | Spectralicious Transition: 23 animation styles, six-point colour map from A and B | P04 | Confirmed | S16 |
| 14 | Transcriber: several Whisper sizes; text, timecoded RTF, SRT and a Final Cut timeline | P30 | Confirmed (Large, Medium, Small). Folder batches not confirmed on the current page | S17 |
| 15 | Final Cut validates CEA-608, iTT and SRT differently; iTT forbids overlaps | P30 | Confirmed (iTT overlap rule excepts Japanese) | S18 |
| 16 | BRAW Studio uses the camera maker's decoder; sidecars override metadata | P18 | Confirmed for sidecars. But see fact A below | S19 |
| 17 | Influx: several audio streams, each multichannel; MKV overlap with Premiere 25.2 | P28 | Confirmed: 25.2 added native H.264 in MKV | S20, S21 |
| 18 | Twixtor 8.3.0 fixes a Premiere razor fault | P07 | Could not check: 8.3.0 exists, the item was not in the extract | S22 |
| 19 | Mercalli: match settings, apply first, no speed changes or transitions; CMOS repair in the standalone | P12 | Confirmed | S23 |
| 20 | Captioneer uses the first subtitle track | P14 | Could not check: vendor docs not reachable by search | — |
| 21 | Particle Illusion can import STL models | P01 | Unsupported: vendor material names C4D and OBJ | S24 |
| 22 | EZTitles requirements stop at CC 2019; EZT, PAC, EBU STL, RTF, SRT inputs | P27 | Could not check | — |
| 23 | CrumplePop AudioDenoise is AI noise suppression; insert latency unknown | P21 | Confirmed. The vendor adds that the 2025 plugins run in real time, locally | S25 |

Two facts the file does not state, and that change a gap:

- **A · Blackmagic RAW decode is multi-threaded and GPU accelerated** (Metal, CUDA, OpenCL), by the maker's own
  page (S19). The file's blanket line "CPU versus GPU implementation are unknown" is wrong for this product. Our
  native helper allows neither a thread pool nor a GPU (section 5, G-FLM-19).
- **B · Whisper sizes.** The model card lists 39 M, 74 M, 244 M, 769 M and 1,550 M parameters (S26). Transcriber
  ships Small and larger. Small is about 0.9 GiB as f32. `compute.md:1023` starts at 128 MiB of weights. This
  supports the Blocked verdict on P30 more firmly than the file does.

Arithmetic in section 5 of the file, rechecked: 254,016,000,000 / 705,600,000 = 360; source frames 26–29 and
6–9; premultiplied (0.5, 0, 0.25, 0.75); 1601.6 samples per frame, 48,048 at frame 30, 12 samples of drift;
126.5625 MiB per 4K float frame; 406 cd/m². All correct.

## 3 Design citations checked

### 3.1 The six points I was asked to settle

| Point | Finding | Evidence |
|---|---|---|
| Analysis data after trims, splits, speed changes, relinks (G-FLM-01) | **Confirmed, and worse than stated.** No chapter says what happens to placement data on split, trim, slip, retime or relink. `clip@1` promises data that follows splits, but only for audio clips. | `kinds.md:1861` "Random access to the whole clip's source audio … per-clip placement data that follows splits, moves and copies". `persistence.md:910` "Split clones node bags to both split nodes" covers node bags, not placement data. `apps/filmcraft.md:455–456` "On split retain the left identity and remap the right … Recalculate instance-local state" names no rule for the blob |
| Transitions: which frames each side supplies, handles | **Confirmed.** F §4 is exact and complete. K §2.2 disagrees twice (section 6, X1 and X2). | `apps/filmcraft.md:262–280`, table at `285–292`; `kinds.md:486–488, 496–497` |
| Codec and importer for camera raw | **Confirmed gap, understated.** One stream per `open`; no demux role; no decoder options; frames must fit guest memory; native profile excludes vendor decoders. | `kinds.md:1222–1228, 1232–1237`; `engine.md:957–958, 967`; `native.md:33–34, 895–899` |
| Long analysis ending in one atomic edit | **Confirmed.** The budget fails before the draft limit does, and a changed document discards the result. | `permissions.md:1047–1050`; `document-api.md:547–551`; `engine.md:1174, 1338` |
| Placement-data permission mismatch | **Confirmed.** Three chapters say `document.edit`; sdk.md says none. No decision settles it. | `sdk.md:1590, 2047, 2870–2871` against `permissions.md:146–147`, `document-api.md:536–537`, `persistence.md:192` |
| sdk.md §11(h) keeps drift across unavailable frames | **Confirmed.** Two more defects sit in the same example. | `sdk.md:2843–2851`; see below |

**§11(h) in detail.** `sdk.md:2844` runs the flow only `if let ReadState::Ready(frame) = frame`. `sdk.md:2851`
then does `offsets.push(drift)` for every index, ready or not. A `Missing` or `Pending` frame therefore stores the
last drift as if it were measured, and the job returns `JobOutcome::Done` (`2856`), not `Partial`. Two further
defects: frames are read at `FrameSize::Longest(960)` (`2843`) but the effect applies the offsets as layer pixels
times `cx.scale()` (`2814`), so a 3840-wide source is corrected by a quarter of its shake; and `TrackData.start`
is `span.start` (`2854`), so any later trim of the In point or slip shifts every sample. The third is G-FLM-01 in
eleven lines of our own reference code.

**The analysis budget.** A job has 4,096 host calls in total and 256 per unit (`permissions.md:1041, 1050`).
Batch items count one by one and progress is an operation (`engine.md:1174, 1338`). The §11(h) loop makes three
calls per frame: frame, flow, progress. It stops near frame 1,365, which is 57 seconds at 24 fps. "Larger
offline" doubles time, not calls (`permissions.md:1068–1070`). The file names the number but not this consequence.

### 3.2 Citations behind the gaps

| Gap | Cited | Verdict | Note |
|---|---|---|---|
| 01 | K §3.2 `clip@1`, D32, S §§2,11 | Confirmed, one clause missed | `clip@1` already states the rule wanted, for audio only |
| 01 | (not cited) S §4 renditions | **Missed** | `persistence.md:578–585` defines a dependency fingerprint with media digests and time mapping, and "stale for final delivery". The same stamp fits placement data |
| 02 | P §6 caps | Confirmed | `permissions.md:632` 512 MiB and 1 GiB; `643–644` 100 files, 2 GiB, 10 GiB |
| 02 | K §2.6 "supplies streams" | Weak | `kinds.md:1250` promises byte-range reads; `permissions.md:625` snapshots every picked input. The two are never reconciled |
| 03 | P §13 | Confirmed | `permissions.md:1047–1050` |
| 03 | (not cited) F §3 host range resolution | **Missed** | `apps/filmcraft.md:188–190` already has the host merge and apply a range list in one pass |
| 04 | K §2.2, F §4 | Confirmed | Section 6, X1 |
| 05 | D21, K §2.6 | Confirmed | `open` returns one `StreamInfo`; exporter input is "one of" frames or samples (`kinds.md:1191`) |
| 06 | C §9, D9 | Confirmed | `compute.md:1020–1023`; `kinds.md:870–871` |
| 07 | K §2.13, F §6 | Confirmed | `kinds.md:1786`; `apps/filmcraft.md:460` |
| 08 | P §9 | Confirmed | `permissions.md:832–835, 881–883` |
| 09 | K §2.6, S §6, F §4 | Confirmed | Section 6, X7 |
| 10 | F §§3,4, K §2.6, native §§1,7 | Weak | Misses `raw@1` (`kinds.md:1850`) and the native limits of §9 |
| 11 | C §2, K §3.2, F §4 | Confirmed | `compute.md:151–152` carries `field`; `apps/filmcraft.md:215` resolves it before the stack |
| 12 | P §6, D §10 | Confirmed, one fact missed | FilmCraft has a native watch: `apps/filmcraft.md:81, 553` |
| 13 | F §§2,4, C §§2,5 | Weak | `apps/filmcraft.md:325, 527–529` already schedule auxiliary planes |
| 14 | K §3.2 `nest@1`, S §§2,3 | Confirmed | `kinds.md:1855` gives "exposed parameters" two words and no identity rule |
| 15 | D §§4,8, U §6 | Confirmed | `document-api.md:299` refuses enumeration by design |
| 16 | F §3 | Confirmed | A FilmCraft command gap, not a plugin contract |
| 17 | P §§2,6 | Confirmed, contradiction missed | Section 6, X12 |

### 3.3 "Our design provides this" claims

| # | Claim in the file | Verdict | Evidence |
|---|---|---|---|
| 1 | `temporal@1` caps at 64, compute starts at 32 within ±10 s, smaller wins (P10) | Confirmed | `kinds.md:1842`; `compute.md:297, 302` |
| 2 | 16 MiB placement blob cannot be a plate store (P10) | Confirmed | `kinds.md:196`; `persistence.md:189` |
| 3 | `asset.shader` gives a transition with no session code (P03) | Confirmed | `kinds.md:1790` |
| 4 | Probes give histogram and thumbnail (P11) | Confirmed | `kinds.md:268–275` |
| 5 | `outputs@1` carries a matte as coverage (P10) | Confirmed | `kinds.md:1848` |
| 6 | Audio insert uses linked DSP, no host call (P21) | Confirmed | `kinds.md:858–862, 870–871`; `compute.md:934–936` |
| 7 | Latency compensated at parallel joins (P21) | Confirmed | `apps/filmcraft.md:405`; `kinds.md:936` |
| 8 | Clip audio effect runs after gain, before volume (matrix) | Confirmed | `apps/filmcraft.md:398` |
| 9 | Mask applies once, before Motion and opacity (matrix) | Confirmed | `apps/filmcraft.md:219–221` |
| 10 | Empty side, missing handle and pending decode are three states (matrix) | Confirmed | `compute.md:163–164`; `document-api.md:701–704` |
| 11 | Split keeps the left id (P07) | Confirmed | `document-api.md:696`; `apps/filmcraft.md:455` |
| 12 | "S §11 for fresh right-hand IDs" (P07) | Weak | §11 is copy and drag; split has one step and one test line, `persistence.md:942, 1123` |
| 13 | `job` with `clip@1` reads source PCM (P13, P29) | Confirmed | `kinds.md:1544, 1861` |
| 14 | `clip.synchronize` and `multicam.switchAngle` exist (P13, P29) | Confirmed | `apps/filmcraft.md:170–171` |
| 15 | A whole-shot job retains a small result (matrix) | Weak | True for 57 s of 24 fps under default limits (3.1) |
| 16 | `taps@1` needs `media.read` (P05, P09, P20) | Confirmed | `kinds.md:1876`; `ui.md:616–617, 1246` |
| 17 | Preview widget shows preset variants (P04) | Weak | `ui.md:473`: one placement, "a turn on parameter change". No parameter override |
| 18 | `lut_safe` limits LUT baking (P08, P09) | Confirmed | `kinds.md:531–532, 541–542` |
| 19 | Importer needs no grant for the picked file (P27, P28) | Confirmed | `kinds.md:1177–1178` |
| 20 | Codec covers seek, reorder, layout, flush, bounded rings (P28) | Confirmed | `kinds.md:1220–1228` |
| 21 | Vendor CPU code may use Native under native §§1,6,7 (P18) | Weak | `native.md:29` allows a memory-API codec; `33–34` and `895–899` exclude thread pools, GPU and more than one CPU |
| 22 | `hook.timer` needs `background`; folder list and read need `files` (P23) | Confirmed | `kinds.md:1608`; `permissions.md:165–169` |
| 23 | Non-secret links in node data (P17) | Confirmed | `persistence.md:883–905` |
| 24 | Network refused now (P17) | Confirmed | `permissions.md:832–835` |
| 25 | `element.object` on a graphic clip at L3 (P26) | Confirmed | `apps/filmcraft.md:83` |
| 26 | `draw@1` needed for depth draws (P26) | Confirmed | `kinds.md:1853`: offered by EffectCraft only |
| 27 | `inference@1` on a job with `asset.model` (P30) | Confirmed | `kinds.md:1544–1545, 1854` |
| 28 | Transition fallback is a marked hard cut (P03) | Confirmed | `persistence.md:509, 591–592` |
| 29 | Controls animate where offered, D43 (matrix) | Weak | `anim@1` is absent from `kinds.md` §3.2, as the file says |
| 30 | 64 MiB span ceiling forces tiled 4K reads (§8) | Confirmed | `permissions.md:1036`; `document-api.md:1223` |

Totals over the 50 rows of 3.2 and 3.3: 40 confirmed, 8 weak, 0 wrong, 2 where the file missed the section that
matters. Three of the confirmed rows also miss a clause, a fact or a contradiction, which makes five misses.

## 4 Verdicts retested

### 4.1 Buildable and Buildable with loss: attempts to break

| Product | File | Attempt | Result |
|---|---|---|---|
| P05 Looks | Buildable | The look browser shows every preset applied to the user's own frame. `Preview` renders one placement with its committed or one staged state. Session code cannot run the entry's own kernels, so spatial stages cannot be drawn per thumbnail | **Broken → Loss** (preset grid on live footage; G-FLM-21) |
| P08 FilmConvert | Buildable | LUT export limited to the pointwise part; camera packs become package updates | Could not break |
| P09 Dehancer | Buildable | Profiles download on first run in the real product; here they ship in the package (512 MiB archive, `engine.md:200`). False-colour view fits a named output in `Preview` | Could not break |
| P11 Beauty Box | Buildable | Automatic skin mask from probes; a persistent sample is a parameter | Could not break. Face detection in the real product was not checked |
| P27 EZTitles | Buildable for SRT | Binary formats already excluded by the file | Could not break |
| P01, P02, P04 | Loss | Same preset-grid limit as P05 applies to the Universe Dashboard and the Sapphire preset browser | Stay Loss; add G-FLM-21 |
| P06 Neat Video | Loss | Profile job on one frame is one tiled read; radius 5 is 11 frames, under 32 | Stays Loss |
| P07 Twixtor | Loss | Clip duration change stays a host edit, as in the real host | Stays Loss |
| P12 Mercalli | Loss | A three-minute clip is 4,320 frames; the job stops near 1,365 | Stays Loss; add G-FLM-03 to its losses |
| P13, P15, P29 | Loss | Hour-long shows hit calls, minutes and steps together | Stay Loss |
| P14, P22, P26 | Loss | Nothing beyond G-FLM-07 | Stay Loss |
| P16 Excalibur | Loss | Redundant with the host palette for declared commands | Stays Loss |
| P20 LUT Manager | Loss | Folder grant ends when the document closes (`permissions.md:78, 575`) | Stays Loss; loss is larger than stated |
| P21 AudioDenoise | Loss | A small network can run inside `process` as plain module code with weights from `Block.data` (`kinds.md:904`) | Stays Loss; the loss is the host model service only, not neural inserts as such |
| P23 Watchtower | Loss | 1,000 entries per enumeration; grant not durable | Stays Loss |

### 4.2 Blocked: attempts to rescue

| Product | Attempt | Result |
|---|---|---|
| P03 Film Impact | Nothing is missing. F §4 fixes the frames and progress; sdk.md §5.2 gives `from`, `to`, `progress`. The plugin is a pure function of the three. What is open is which chapter is right about the last frame, and FilmCraft refuses Premiere's repeated-frame handles on purpose | **Rescued → Loss** (no repeated-frame handles; last-frame rule to be aligned) |
| P10 Mocha | Tracking, masks (`outputs@1`), insert and baked stabilise all fit. Remove can be a job that writes a derived clip, as HDR merge does (`kinds.md:1923`). By the rule the file uses for Continuum this is a Loss | **Rescued → Loss** (live Remove; recut validity; 57 s analysis) |
| P17 Frame.io | Needs network. The spine refuses it | Stays Blocked |
| P18 BRAW Studio | A clean-room Wasm decoder is not available for a closed format. The vendor route fails the native profile (fact A; `native.md:33–34, 895–899`) | Stays Blocked, for a sharper reason |
| P19 AfterCodecs | An exporter's input is "one of" frames or samples (`kinds.md:1191`), so one entry cannot write picture and sound. A codec-only route needs the host to mux a codec it does not know. Output stops at 2 GiB | Stays Blocked |
| P24 PlumePack | Plugin cannot write a relinked project copy; originals over 512 MiB cannot be read | Stays Blocked |
| P25 FieldsKit | If the user sets the clip's interpretation to progressive, a clip effect receives woven rows on the source grid before Motion. Rectangles use signed coordinates (`compute.md:108`), so row parity is known. Same-rate deinterlace then fits. Needs one FilmCraft rule: that interpretation delivers untouched rows at full scale | **Rescued → Loss, conditional** (no frame-per-field output, no preview at reduced scale) |
| P28 Influx | `decode` takes host-fed `Packets`, but the host cannot demux a container it does not read | Stays Blocked |
| P30 Transcriber | Operator set has no attention operators; weights exceed the cap 7 to 48 times (fact B). An own-kernel tiny model fits 256 MiB but is not the product | Stays Blocked |

### 4.3 Corrected verdict table

| Verdict | File | Corrected | Products after correction |
|---|---:|---:|---|
| Buildable | 5 | 4 | P08, P09, P11, P27 |
| Buildable with a named loss | 16 | 20 | P01–P07, P10, P12–P16, P20–P23, P25, P26, P29 |
| Blocked | 9 | 6 | P17, P18, P19, P24, P28, P30 |

Changed toward buildable: 3 (P03, P10, P25). Changed toward loss: 1 (P05). Unchanged: 26.
In the inventory table of §4 of the file, rows FC062, FC069, FC098 and FC073–075 and FC052 follow their teardowns.

## 5 Gaps: confirmed, corrected, rejected, added

### 5.1 The file's 17 gaps

| Gap | Real | Precise | Smallest change | Conflict with a decision or spine rule | Owner decision |
|---|---|---|---|---|---|
| 01 Analysis validity | Yes | Yes | No. A nine-field host reference is not needed. State the split, trim, slip, retime and relink rule for placement data; stamp it with the rendition fingerprint of `persistence.md:578–585`; key samples in source time | None | No. It follows spine rule 5 and trade-off 1 |
| 02 Long media | Partly | No. It joins two things | Split. Acquisition: one sentence that host-linked media served by range is not a picked snapshot. Output: raise or scope the 2 GiB and 10 GiB caps for the host export destination | None | Yes for the caps (data caps are the owner's) |
| 03 Long analysis and edits | Yes | No. It joins three things | Split. Calls: a paged frame read or a budget scaled by span. Steps: list-valued timeline operations, which F §3 already sketches. Revision: see G-FLM-20 | None | Yes for the caps only |
| 04 Transition sample | Yes | Yes | Smaller: one sentence in K §2.2. Do not add the rule to the offer until a host needs both ends visible | None | No. Chapter alignment by the lead |
| 05 Stream identity | Yes | Understated | First decide who demuxes, add stream ids to `open`, packets and frames, and let an exporter slot give frames and samples together | None | No |
| 06 Model workloads | Partly | No. Three unrelated cases | Keep only speech. The audio case is D9 working as designed. The flow case is a qualification item | Audio part conflicts with D9 if "fixed" | Yes for speech (a shipped model or host service) |
| 07 Template timing | Yes | Yes | As proposed | None | Yes. A new FilmCraft feature |
| 08 Remote review | Not a gap | — | No change. It is the network rule | Acting on it now breaks spine §8 | Already the owner's (as O1) |
| 09 Group publication | Partly | Mixed | Fix the contradiction X7 only. A portable project collection is a FilmCraft feature | D26 already separates the steps | Yes for the collection feature |
| 10 RAW source options | Yes | Yes | Decoder parameters on the media master, as encoders already have generated options; caches key on them | None | No |
| 11 Field pairs | Narrower | Yes | One rule in F §4 (see P25). A new field-pair input waits for a second product | None | No |
| 12 Folder index | Yes | Yes | As proposed, but the larger loss is the session-only folder grant | Durable folder rights touch `permissions.md` §6 | Yes |
| 13 Aux planes and depth draws | Partly | Mixed | Aux planes are FilmCraft build item 10, not a design gap. Decide only whether FilmCraft offers `draw@1` | None | No |
| 14 Nested control identity | Yes | Yes | As proposed | None | No |
| 15 Runtime command catalogue | By design | Yes | Host palette already lists declared commands. User-composed macros and activity events are features | Enumeration is refused by `document-api.md:299` | Yes |
| 16 Flatten and duplicate | Not a plugin gap | Yes | FilmCraft backlog | None | Yes, as features |
| 17 Clipboard image, reveal | Yes | Yes | As proposed; first resolve X12 | `permissions.md:170` forbids shell open | Yes |

Rejected as design gaps: 08, 16. Reclassified as FilmCraft features: 07 (kept, low), 15, 16. Narrowed: 06, 09, 11,
13. Merged: none of the 17 duplicate each other; 02, 03 and 06 each needed splitting instead.

### 5.2 Gaps the file missed

- **G-FLM-18 · Who may write placement data and read own frames.** Three chapters require `document.edit`
  (`permissions.md:146`, `document-api.md:536`, `persistence.md:192`). sdk.md gives `common::OwnData` and
  `media::OwnFrames` no permission (`sdk.md:2047`) and says "Nothing asks for a permission" (`2870`). The spine
  sides with sdk.md on frames only: `media.read` is for "items other than its own input" (`00-spine.md:302`).
  The same denoise profile job is given four permission sets: none (sdk.md), `media.read` (`kinds.md:1914`),
  read and edit without media (`apps/filmcraft.md:596`), and all three (`film.md` P06). This decides whether a
  denoiser shows the High-risk sentence "Change the open document".
- **G-FLM-19 · Decoder resource profile.** A Wasm codec's frames live in guest memory, one span at most 64 MiB,
  inside a 128 MiB instance that counts lent buffers (`engine.md:535–536, 957–958, 967, 1170`). The codec layouts are
  `rgba8` and `rgba16` only (`engine.md:917–918`). A 3840 × 2160 `rgba16` frame is 63.3 MiB; anything larger does
  not fit one span, and there is no planar or sensor layout. The native helper has one CPU, three tasks, 512 MiB,
  no thread pool and no GPU (`native.md:33–34, 892–899`). K §2.6 still promises "one 4K frame within the frame
  budget" (`kinds.md:1249`), and its own example registers a decoder named `braw` (`kinds.md:1241`). No path meets that
  for camera raw.
- **G-FLM-20 · A long job against a moving document.** The final transaction defaults to the exact revision and
  otherwise returns `Conflict`; "The user can run again" (`document-api.md:547–551`). Any edit made during a
  ten-minute analysis discards it, even an edit on another track.
- **G-FLM-21 · Preview with parameter overrides.** Preset browsers render each preset on the user's frame.
  `Preview` has no override (`ui.md:473`) and `preview@1` stages one draft.
- **G-FLM-22 · Missing transition side.** See X2. It decides whether Premiere-style repeated frames can ever be
  offered.

### 5.3 The gap list I stand behind

| Rank | Id | Statement | Products blocked or reduced | Proposed change | Owning chapter | Size | Owner decision |
|---:|---|---|---|---|---|---|---|
| 1 | G-FLM-01 | Placement data has no rule on split, trim, slip, retime or relink, and no staleness stamp | P01, P02, P06, P10, P12, FC017, FC065 | Copy the blob to both sides of a split, never rewrite bytes; stamp it at commit with the rendition fingerprint; expose stale and uncovered ranges to `plan` and the UI; key samples in source time; fix sdk.md §11(h) | persistence.md §2, kinds.md §1.6, sdk.md §5.14 | Medium | No |
| 2 | G-FLM-18 | Chapters disagree on the permission to write own placement data and read own frames | Every analysed effect | Decide once; align the three chapters or sdk.md; give the consent sentence | decisions.md, then permissions.md §2 and sdk.md §7.6 | Small | Yes |
| 3 | G-FLM-04 | K §2.2 puts progress 1 on the last frame; F §4 puts 3/4 there | P01–P04 | K §2.2: progress is (t − start) / duration over the half-open span; identity is tested at 0 and 1, not on a visible frame | kinds.md §2.2 | Small | No |
| 4 | G-FLM-22 | K §2.2 lets a slot freeze the last frame for a missing side; F §4 and C §2 forbid it | P03 | List the slot policies as reject, declared empty, or repeat with a visible mark; FilmCraft picks reject | kinds.md §2.2 | Small | Yes (whether repeat is ever offered) |
| 5 | G-FLM-03 | A job stops at 4,096 calls: 57 s of footage in our own example; a draft stops at 1,000 steps | P10, P12–P15, P29, P30 | Paged frame and sample reads that count once per page; list-valued timeline operations counted as one step | permissions.md §13, document-api.md §§7.2, 10 | Medium | Yes (caps) |
| 6 | G-FLM-20 | Any edit during a long job discards its result | Same as rank 5 | Admit a placement-data commit when that placement's fingerprint is unchanged | document-api.md §5 | Small | No |
| 7 | G-FLM-05 | One stream per decoder, no demux role, exporter gets picture or sound, not both | P18, P19, P28, FC083, FC085 | Name the demuxer; stream ids on `open`, packets and frames; an exporter slot input of frames with samples | kinds.md §2.6, sdk.md §5.11 | Large | No |
| 8 | G-FLM-19 | No runtime profile can decode camera raw at playback speed | P18, FC080 | Either a qualified decoder profile (workers, memory, frame-sized regions, planar layouts) or state that raw decode is transcode-to-proxy only in version 1 | native.md §9, engine.md §8, kinds.md §2.6 | Large | Yes |
| 9 | G-FLM-02 | Picked-input and output caps sit below ordinary media | P18, P19, P23, P24, P28 | Say that host-linked media read by range is not a picked snapshot; set output caps for the host export destination | permissions.md §6 | Medium | Yes (caps) |
| 10 | G-FLM-06 | No speech model fits the tensor service; K24 assumes one | P30, FC026 | Qualify a host speech job with timed segments, or mark K24 uncovered | compute.md §9, kinds.md §5 | Large | Yes |
| 11 | G-FLM-10 | A decoder has no saved source options and no dependent-proxy rule | P18 | Decoder parameters on the media master; proxies and caches key on them | kinds.md §2.6, apps/filmcraft.md §4 | Medium | No |
| 12 | G-FLM-14 | `nest@1` exposes parameters without a stable identity | P02 | Map by child placement, port and parameter id | kinds.md §3.2 | Medium | No |
| 13 | G-FLM-21 | A view cannot preview parameter variants on the user's frame | P01, P02, P04, P05, P20 | Bounded `Preview` variants with overrides at thumbnail scale | ui.md §3.5 | Medium | No |
| 14 | G-FLM-09 | Group publication promised in one chapter, refused in two | P19, P24 | Promise a group only where the backend can; else per-file receipts | kinds.md §2.6 | Small | No |
| 15 | G-FLM-12 | Folder grants end with the document and list 1,000 entries | P20, P23 | Host index for one approved root; decide durable roots | permissions.md §6 | Medium | Yes |
| 16 | G-FLM-17 | Image clipboard and reveal are promised by FilmCraft and refused by permissions | FC008–010 | Resolve X12, then a host image-paste action | permissions.md §2 | Medium | Yes |
| 17 | G-FLM-11 | No rule that a progressive interpretation delivers woven rows | P25 | One sentence in F §4 | apps/filmcraft.md §4 | Small | No |
| 18 | G-FLM-07 | Templates have no protected time ranges | P14, P22, P26 | As the file proposes | apps/filmcraft.md §3 | Medium | Yes |

Not on the list: G-FLM-08 (decided rule), 13 (build item), 15 and 16 (FilmCraft features).

## 6 Confirmed contradictions between chapters

Reported by the researcher, all confirmed:

| # | Files and sections | What each says |
|---|---|---|
| X1 | `kinds.md:496–497` §2.2 · `apps/filmcraft.md:275, 285–292` §4 | "progress is 0 at the first frame and 1 at the last" · progress (t − start) / duration, giving 0, 0.25, 0.5, 0.75; "Test the mathematical endpoint 1 separately" |
| X3 | `sdk.md:1590, 2047, 2870` §§5.14, 7.6, 11(h) · `permissions.md:146`, `document-api.md:536`, `persistence.md:192` | `common::OwnData` needs no permission · placement data is written "in a transaction with `document.edit`" |
| X4 | `sdk.md:1595` · `kinds.md:1914` §4 example 7 · `apps/filmcraft.md:596` §8 | Own frames need no permission · "`media.read` for the profile job" · FC037 grants read and edit, no media |
| X5 | `kinds.md:1227–1228, 1249` §2.6 · `sdk.md:561, 1490` §§5.0, 5.11 | Codec is in the compute context, class P for playback · codec is a Provider on `ProviderCx`, class O |
| X6 | `kinds.md:1170` · `sdk.md:1460–1461` | Importer chosen by `sniff(head, name)`, which runs code · chosen by manifest `.magic(bytes)` "without running it" |
| X7 | `kinds.md:1195, 1210` · `permissions.md:652–654`, D26 | "a file group the host moves into place"; "atomic publish of the group" · "The unit is one file"; separate outcomes |
| X8 | `apps/filmcraft.md:614` §8 FC088 · D9, `kinds.md:870–871` | "graph FFT" for a live `audio.effect` · an audio processor cannot call host services |
| X9 | `kinds.md:1975` §5 K24 · `compute.md:1020–1022` §9 | "speech recognition is the host service's model" · the service runs eleven operators on static f32 tensors |
| X10 | `kinds.md:1781` · `sdk.md:1715` | `asset.lut` is `.cube`, `.3dl` or `.csp` · `.cube` |
| X11 | `kinds.md:291, 1852` · D39, D43 | Core profile has "fragment and compute passes"; `anim@1` not in §3.2 · core is fragment only; `anim@1` is a registry extension. Already queued in decisions.md |

Found in this check:

| # | Files and sections | What each says |
|---|---|---|
| X2 | `kinds.md:486–488, 498` §2.2 · `apps/filmcraft.md:269–270` §4, `compute.md:164` §2 | A missing side is "transparent, or frozen last frame by slot policy" · "Never freeze, wrap, silently shorten"; "An unavailable handle fails" |
| X12 | `apps/filmcraft.md:554, 634–635` · `permissions.md:170, 178` §2 | FC008 uses an image clipboard snapshot, FC009 a host reveal action · "Start with plain text"; no "shell open" |
| X13 | `kinds.md:142, 1846–1847` · `apps/filmcraft.md:323–325` | The offer example and §3.2 show FilmCraft offering depth and motion planes and `scene@1` · "No general camera, light, depth, motion-vector or Cryptomatte input is present" |
| X15 | `permissions.md:1038` §13 · `kinds.md:1172, 1198` §2.6 | Provider budget is 1 s work, 5 s elapsed, 8 MiB · importers and exporters run in the job lane as offline work. Which row applies is not stated |
| X16 | `kinds.md:1232–1241` · `sdk.md:1486` | `Decoder` with `open`, `seek`, `decode`, `flush`, registered by `.decoder()` · one `Codec` trait with `encode` as well. D51 makes sdk.md win; kinds.md not yet aligned |
| X17 | `kinds.md:338, 397` · `sdk.md:825, 2805` | `plan(cx, plan) -> Result<PlanReply>`, inputs `Ab` with `a`, `b` · `plan(cx, inputs, g) -> Result<()>`, inputs `FromTo` with `from`, `to`. D51 makes sdk.md win; kinds.md and compute.md not yet aligned |

Not a contradiction: `kinds.md:1842` (64 samples) against `compute.md:302` (32 within ±10 s). `compute.md:297`
says the tighter of the two applies. The researcher read this correctly.

Possible, not confirmed: `sdk.md:2090–2091` says a stored `FileRef` "stays valid across sessions for as long as the
grant stands". `permissions.md:78, 575` end a folder grant with the document session. The qualifier keeps the two
consistent, but then the sentence promises nothing for folders. One of the two should say so.

## 7 Sources

All read on 12 December 2026 as search-result extracts unless marked. Vendor pages are primary; reseller and
review pages are marked (3rd).

| ID | Source |
|---|---|
| S1 | [Adobe blog: more than 90 new effects, transitions and animations](https://blog.adobe.com/en/publish/2025/09/09/introducing-more-than-90-new-effects-transitions-animations-in-premiere-pro) |
| S2 | [Adobe help: list of effects and transitions, names before 26.0](https://helpx.adobe.com/premiere/desktop/add-video-effects/effects-and-transitions-library/list-of-effects-and-transitions.html) |
| S3 | [Adobe help: clip handles settings](https://helpx.adobe.com/premiere/desktop/add-video-effects/apply-video-transitions/clip-handles-settings.html) |
| S4 | [Frame.io help: V4 panel overview, 25.6 and later](https://help.frame.io/en/articles/12833113-adobe-premiere-frame-io-v4-panel-overview-25-6-and-later) |
| S5 | [PremiumBeat: using Neat Video](https://www.premiumbeat.com/blog/using-neat-video) (3rd) |
| S6 | [Neat Video quick start guide for Premiere](https://www.neatvideo.com/support/quick-start-guide-pr) |
| S7 | [Dehancer Pro for Resolve](https://dehancer.com/shop/davinci_resolve/pro) |
| S8 | [Dehancer system requirements](https://dehancer.com/learn/article/system-requirements) |
| S9 | [Toolfarm: Syncaila](https://www.toolfarm.com/?p=22510) (3rd); [VideoHelp: Syncaila](https://www.videohelp.com/software/Syncaila) (3rd) |
| S10 | [Maxon support: PluralEyes limited maintenance mode](https://support.maxon.net/hc/en-us/articles/7389361453340) |
| S11 | [aescripts: AfterCodecs](https://aescripts.com/aftercodecs/) |
| S12 | [Autokroma: PlumePack 3.0 licences](https://www.autokroma.com/blog/PlumePack-V3-New-Licenses-And-Upgrades); [PlumePack user guide](https://www.autokroma.com/PlumePack/User_Guide) |
| S13 | [AutoPod](https://autopod.fm/) |
| S14 | [Mister Horse: Animation Composer for Premiere](https://misterhorse.com/animation-composer-for-premiere) |
| S15 | [Mister Horse: Text Presets for Premiere](https://misterhorse.com/products/text-presets-for-premiere/3308) |
| S16 | [Maxon help: Spectralicious Transition](https://help.maxon.net/rg/en-us/Content/html/spectralicious-transition.html) |
| S17 | [FxFactory: Transcriber](https://fxfactory.com/info/transcriber/) |
| S18 | [Apple Support: About Final Cut Pro caption validation](https://support.apple.com/en-ng/101629) |
| S19 | [Blackmagic Design: Blackmagic RAW specifications](https://www.blackmagicdesign.com/products/blackmagicraw/specs); [developer overview page](https://www.blackmagicdesign.com/developer/products/braw/overview) (product description only) |
| S20 | [aescripts: Influx](https://aescripts.com/influx/) |
| S21 | [Adobe community: support for H.264 in MKV, now released](https://community.adobe.com/t5/premiere-pro-beta-discussions/now-released-support-for-h-264-in-mkv/m-p/14986348/highlight/true) |
| S22 | [RE:Vision Effects: Twixtor release notes for Premiere Pro](https://revisionfx.com/products/twixtor/premiere-pro/release-notes/) |
| S23 | [proDAD FAQs](https://www.prodad.com/FAQs-29921,l-us.html?block=3) |
| S24 | [Boris FX: BCC Particle Illusion documentation](https://borisfx.com/documentation/continuum/bcc-particle-illusion/); [CG Channel: Particle Illusion Pro](https://www.cgchannel.com/2024/03/boris-fx-releases-particle-illusion-pro/) (3rd) |
| S25 | [Boris FX: AudioDenoise](https://borisfx.com/products/audiodenoise/); [Boris FX news: CrumplePop 2025](https://borisfx.com/news/crumplepop-2025-instant-audio-magic/) |
| S26 | [OpenAI Whisper model card](https://raw.githubusercontent.com/openai/whisper/main/model-card.md) |

**Not checked.** Every product claim outside the 23 rows. The full text of any page: I worked from extracts, so a
claim marked confirmed means the extract states it. Captioneer and EZTitles pages. The exact Twixtor 8.3.0
items. Whether the real FieldsKit asks for a progressive interpretation; the P25 rescue stands on our chapters
alone. `adapter.md`, `tooling.md`, `migration.md` and the other app chapters, which the file does not cite.
Nothing was built or run.
