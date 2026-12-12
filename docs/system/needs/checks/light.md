# Independent check of the Lightroom and photo-library study

## 1. Verdict on the research file

1. Use [the study](../light.md) for workflow ideas. Recalculate its coverage before planning a release.
2. This checks the 12 December 2026 design against the study at `be32fe5`. No implementation is implied.
3. The strongest evidence concerns the gap between one photo, a shoot and a whole library.
4. Excire itself budgets about 800 MB of extra space for 100,000 images. That changes the storage test.
5. Checkpoints exist. They do not replenish a job or carry file grants into another session.
6. The nine catalog operations are real but individually negotiated. Some essential argument types are outlines.
7. Export already has pixel stages and a host destination. The missing links concern policy and delivery.
8. Update isolation is explicit. The unresolved storage promise is in the SDK.
9. Keyword Master and TPG LR Backup need different build sheets. The proposed Fader port fails above full strength.
10. Treat the revised verdicts as design judgments. Product speed, private models and parity remain unproved.

## 2. Product facts checked

Each row gives a line in `needs/light.md`. Each linked source in §7 has the same read date, **2026-12-12**.
I opened the vendors' pages or manuals. I distinguish historical behavior from current product requirements.
“Unsupported” means the cited primary material did not establish the claim. It does not mean the opposite is true.

| ID | Study lines | Product and claim | Verdict | Evidence |
|---|---|---|---|---|
| P01 | 43–44 | Classic stacks exact duplicates | Confirmed | [Adobe][dup] compares image data across folders. Names, metadata and catalog edits can differ. Do not substitute a whole-file hash. |
| P02 | 706–708 | Classic can tether four named camera makes | Confirmed | [Adobe][tether] lists supported Canon, Fujifilm, Nikon and Sony models. |
| P03 | 706–708 | Live view for all four makes | Unsupported | [Adobe][tether] names Canon and Nikon in the live-view introduction, then lists four makes in setup. Check individual models. |
| P04 | 103–105 | Negative Lab Pro uses border white balance | Confirmed | [Guide][nlp] gives an auto option when the border is absent or too bright. |
| P05 | 105–106 | A percentage excludes the edges from conversion | Confirmed | [Guide][nlp] explains the buffer relative to the crop. |
| P06 | 107–109 | The workflow uses installed raw profiles | Confirmed | [Guide][nlp] checks a specific profile before converting scanner DNGs. Linear RGB alone does not establish equivalence. |
| P07 | 136–138 | Mogrify adds borders, text and watermarks at export | Confirmed | [Author][mog] lists inner and outer borders and annotations. |
| P08 | 138–139 | It optimizes JPEGs to a maximum file size | Confirmed | [Author][mog] promises the size bound. The search algorithm and speed are unverified. |
| P09 | 74,141 | Download is version 5.10 | Outdated | [Author][mog] offers 5.12 and lists ImageMagick 7 for PC users. |
| P10 | 141 | It is donationware | Confirmed | [Author][mog] limits the trial to ten images per export. |
| P11 | 165–168 | MarkMyPics saves per-photo placements for later Lightroom exports | Unsupported | [Vendor address][mark] could not be opened. [This similarly named tool][other] applies one setting to a browser batch. It is insufficient evidence. |
| P12 | 191–193 | Metadata Wrangler removes selected metadata and thumbnails | Confirmed | [Author][wr] also supports replacing selected fields from catalog data. |
| P13 | 192–193 | It works as a filter on exports and Publish Services | Confirmed | [Author][wr] explains enabling it for each service and retaining separate settings. |
| P14 | 218–222 | SmugMug synchronizes folders and galleries and offers photo sync | Confirmed | [Help][sm] distinguishes the hierarchy from photo matching and allows individual gallery sync. |
| P15 | 220 | A modification automatically replaces the published photo on the next publish | Wrong | [Help][sm] distinguishes republishing information from replacing the image and describes explicitly marking for upload. |
| P16 | 222 | Remote deletion offers local removal or republishing | Confirmed | [Help][sm] documents both choices. Deletion in the opposite direction waits for publish. |
| P17 | 223–224 | Pixieset sync pulls structure only | Confirmed | [Help][pix] excludes photo additions and removals from Sync Now. |
| P18 | 252–254 | Collection Publisher mirrors a collection hierarchy on disk | Confirmed | [Author][cp] distinguishes its sibling that mirrors folders. |
| P19 | 254,1251 | Publishing reconciles removals too | Confirmed | [Author][cp] includes removed images when refreshing the tree. This says nothing about arbitrary file deletion. |
| P20 | 281–284 | Geoencoding adds altitude from tracklogs | Confirmed | [Author][geo] also lists speed and bearing. |
| P21 | 282–284 | Reverse lookup and online map viewing | Confirmed | [Author][geo] documents Google and OpenStreetMap, a Google key and external map sites. |
| P22 | 309–312 | Topaz has a RAW menu route preserving DNG | Confirmed | [Current guide][top] reserves RAW Denoise for that route. Distinguish Topaz Photo from legacy Photo AI. |
| P23 | 311–313 | Edit In converts to TIFF and loses RAW Denoise | Confirmed | [Guide][top] also limits the Lightroom integration to Classic. |
| P24 | 313–317,1243 | Photo AI has network activation and GPU constraints | Confirmed | [Legacy requirements][gpu] specify six-month activation and list 6 GB dedicated GPUs on Windows. Some features recommend 8 GB. These are device requirements, not weight sizes. |
| P25 | 341–343 | PureRAW fetches modules by camera and lens | Confirmed | [Manual][dx] prompts on first use or new equipment. [Overview][dxmod] explains matching. |
| P26 | 343 | Results can go to a selected collection | Confirmed | [Manual][dx] offers default, existing and new collections. |
| P27 | 344–345 | macOS 14 is a current minimum | Outdated | [Version 6 requirements][dxsys] specify 15.7 and Windows 10 22H2 or 11 24H2. The older review concerns version 5. |
| P28 | 344,1245 | PureRAW recommends accelerators | Confirmed | [Requirements][dxsys] also list minimum options for DeepPRIME 3/XD3 on Windows including 6 GB RTX 2000 and 8 GB Arc. |
| P29 | 373–375 | Nik uses a rendered copy for camera RAW | Confirmed | [Workflow][nik] documents TIFF or JPEG and return to the catalog. |
| P30 | 375–376 | Reopening the same TIFF restores edits as a matter of course | Wrong | [Reversible workflow][nik] requires opting in at save, a compatible module and reopening through the same module. The file includes two images plus settings. |
| P31 | 403–405 | Photomatix exports brackets and reimports the result | Confirmed | [HDRsoft][hdr] also allows a single image. |
| P32 | 405–406 | A separate plugin merges multiple bracket sets with presets | Confirmed | [Batch guide][hdrb] supports stacks or a fixed bracket count, with 40 presets and custom choices. |
| P33 | 433–436 | Helicon has three distinct stacking methods | Confirmed | [Manual pp. 9–10][hel] describes weighted, depth and pyramid processing. |
| P34 | 436–437 | Retouch can copy from aligned sources | Confirmed | [Manual p. 2][hel] lists the brush and RAW-to-DNG mode. It does not require retaining every decoded frame in RAM. |
| P35 | 436–437 | Helicon returns the saved image to Classic | Confirmed | [Manual p. 31][hel] ties automatic import to closing the editor. A file change alone is a poor completion signal. |
| P36 | 464–467 | Enfuse combines exposure and focus sets | Confirmed | [Author][enf] shows reimport and lists another use for night exposures. |
| P37 | 467 | Enfuse is donationware | Confirmed | [Author][enf] offers additional functionality on donation. |
| P38 | 493–496 | LRTimelapse marks keyframes with ratings and has a sync script | Confirmed | [Workflow][lrt] specifies four stars and explains preserving internal adjustments. |
| P39 | 496–499 | Deflicker uses developed previews over multiple passes | Confirmed | [Workflow][lrt] lets users choose a region and skips already corrected frames. Three full reads per photo is a stress case. |
| P40 | 526–531 | Excire runs searches locally, including faces, prompts and duplicates | Confirmed | [Vendor][exc] also describes catalog keyword writes and a search panel. |
| P41 | 534–535 | The estimated 200–400 MB index for 100,000 photos | Unsupported | [System requirements][exc] give about 800 MB additional space for signatures. The paper estimates vectors alone. Neither number measures a particular implementation here. |
| P42 | 558–562 | LrGeniusAI supports cloud, server and built-in local inference | Confirmed | [FAQ][gen] lists Ollama, built-in engines and cloud providers. The background backend runs separately. |
| P43 | 561–562 | LrGeniusAI writes keywords, title, caption and alt text | Confirmed | [FAQ][gen] describes catalog edits and their effect on edit date. |
| P44 | 589–591 | Aftershoot groups duplicates and flags blur and closed eyes | Confirmed | [Guide][as] distinguishes assisted sorting from automatic selection. |
| P45 | 591–594 | Stars and colors appear in Lightroom and an editing profile can be chosen | Confirmed | [Workflow][ase] shows an import route too. Manual reread is not universal. |
| P46 | 622–623 | A personal Imagen profile can start at 2,000 edits | Confirmed | [Help][im] specifies 2,000. [Training guide][imt] calls for a consistent style and matching metadata. |
| P47 | 624 | Imagen billing is described as per-photo with credits | Wrong | [Plans][imp] also include a flat-rate unlimited option. The description fits Pay-as-you-go only. |
| P48 | 624 | The trial guarantees 1,000 photos | Unsupported | [Trial guide][imfree] describes a remaining edit count and two culling projects without a universal edit count. |
| P49 | 650–653 | Teekesselchen matches EXIF and marks without deleting | Confirmed | [Author][tee] states both. This does not verify the other product's price. |
| P50 | 676–679 | Controlled Vocabulary supplies hierarchical text for keyword import | Confirmed | [Instructions][cv] describe import and export flags for older Classic versions. The reported 10,000-line failure is unverified. |
| P51 | 679–680 | Keyword Master is a live local tree-search panel | Wrong | [Author's quick guide][km] shows a menu dialog, web search, paste, cleanup and keyword creation. It does not describe that panel. |
| P52 | 704–706 | Smart Shooter transfers captures directly into the catalog | Confirmed | [Manual][ss] starts a service and supports the tether bar. It advises enabling only one tether plugin at once. |
| P53 | 736–737 | Mastin distributes film-inspired develop presets | Confirmed | [Product][mast] lists six instant-film looks. Mobile sync and installer behavior are separate claims. |
| P54 | 761–764 | RNI Pro uses adjustable profiles and sells for USD 192 | Confirmed | [Vendor][rni] shows the Pro price and adjustable strength. |
| P55 | 761–762 | Every RNI profile contains a camera profile, engine settings and a LUT | Unsupported | [Vendor][rni] describes color profiles and their effects without specifying that internal structure. |
| P56 | 789–792 | SmartAlbums builds layouts and follows edits to image files | Confirmed | [Product][sa] shows spread creation and cloud proofing. [Help][sae] confirms automatic updates. |
| P57 | 817–818 | TPG LR Backup copies backups to multiple destinations and rotates generations | Unsupported | [Author][tpg] documents configuration archives, compression and startup automation. LC045 in the TSV also describes compression. |
| P58 | 819–820 | Lightroom's own scheduled backup covers the catalog alone | Confirmed | [Adobe][back] requires separate photo backups. |
| P59 | 849–850 | TourBox provides a floating panel and tone-curve controls | Confirmed | [Vendor][tb] shows movable controls and adjustment by knob. |
| P60 | 878–880 | The Fader can exceed full strength with immediate feedback | Confirmed | [Archived guide][fade] gives 150% and snapshot support. This is historical evidence. |
| P61 | 903–904 | darktable bundles scripts from 5.6 | Confirmed | [5.6 manual][dt] distinguishes earlier separate installs. |
| P62 | 906–907 | Capture One sends originals or generates adjusted copies | Confirmed | [Help][co] distinguishes Open With from Edit With and documents import as a new variant. |

**Count.** 50 confirmed, 4 wrong, 6 unsupported and 2 outdated across 62 checks. P41 tests the proposed
allowance as a sizing assumption. The study correctly labels its vector estimate as its own.
I could not verify proprietary graphs, runtimes, sales rankings, the MIDI feedback implementation or the
current MarkMyPics workflow. A vendor's hardware floor cannot establish its per-inference operator list.

## 3. Design citations checked

Locations below are relative to `docs/system/`. §7 expands the file keys. Each quoted fragment comes from
the indicated line or range. D numbers refer to the lead decisions. D51 controls SDK spelling.
K:21–22 says “the app chapter wins for that app” on differing host lists. A slot still needs the actual
contract. D27 and A:1107 require that each advertised operation work. No live offer was tested.

### Capability claims

Each C row tests one reading of the study. The G rows below test all 22 ranked citations separately.
“Missed” identifies an overlooked route or restriction. It need not rescue the entire product.

| ID | Study lines | Claim | Grade | Controlling text and finding |
|---|---|---|---|---|
| C01 | 119,959 | Input slot before tone | Confirmed | L:161–167 “input point” before geometry, then tone map. K:413–419 “LC develop slots”. |
| C02 | 121 | Per-channel graph tools | Confirmed | C:338,341 “straight-channel linear lookup” and “four f32 rows”. |
| C03 | 121 | A histogram probe necessarily changes preview vs export | Wrong citation | K:268–275,295 “same plan on the same path”. Input quality may differ. D8 imposes no necessary divergence. |
| C04 | 122,960 | Freeze the analysis on a placement | Confirmed | D32 and M:536–539 “committed value becomes a declared Processor input”. Write requires edit authority. |
| C05 | 123 | Point handle and generated controls | Confirmed | U:182,297–298 “drawn by the host”, L:232–234 “Declared handles”. |
| C06 | 124 | Missing stages bypass and block all exports | Weak | L:253 “until the user chooses” conflicts with R:502–507 “Rendition or block”. See §6. |
| C07 | 150,971 | Export can change the grid | Confirmed | D12, K:1849 “only by export-only slots”, C:128–129 “different output grid”. |
| C08 | 151 | Picked logo | Confirmed | U:205 “broker handle record”, P:167 “reads of its captured bytes”. |
| C09 | 152 | Host text rendering | Confirmed | C:1004 “shape” and “raster” with fonts and glyph work bounded. |
| C10 | 152 | Repeated JPEG quality search guaranteed by service | Weak | C:1001,1011–1014 “encode_image(x, spec)” and “bounded bytes only”. No quality range or pass budget guarantee. |
| C11 | 153 | Processor cannot query the catalog | Confirmed | K:264–265 “No phase may make a host call.” Bound values still work. |
| C12 | 154,207 | Export page for each independent filter | Weak | U:772 “One per exporter”. L:239 mentions stage options without defining separate filter pages. |
| C13 | 178–182 | Per-photo value on a node | Confirmed | L:133 “namespaced by entry”, M:478 “set_data”, R:902–907 “gate derives the namespace”. Sibling entry access is separate. |
| C14 | 203–206 | Exporter always gets metadata and a host policy | Weak | L:329 “metadata policy” is an example. K:1191 “one of, as the slot defines” gives no field list or policy schema. |
| C15 | 204 | No extra grant for the export dialog destination | Confirmed | K:1206–1207 “user's pick”. Distinguish a job's separate folder grant at P:53–55. |
| C16 | 236,268 | Exporter batch receipts | Confirmed | K:1203 “many outputs, receipts”, K:1873 “per-item receipt”. |
| C17 | 240,980 | Future account UI | Confirmed | P:891–901 “authorization code and PKCE S256”, “explicit account rebind”. No user-key operation specified. |
| C18 | 268 | A job publishing after edit gets file outcomes | Confirmed | D26 and M:529–534 “receipt per file”. Undo covers the document. |
| C19 | 270,1067 | Store a catalog-derived ledger in private settings | Wrong citation | P:679–681 “cannot persist arbitrary bytes in general settings”. Quota is only one constraint. |
| C20 | 275 | No directory deletion proves no single-file removal | Wrong citation | P:170 “directory deletion” is narrower. The positive operation list P:165–169 omits unlink. Overwrite exists at P:647–649. |
| C21 | 296 | Metadata patch | Confirmed | L:126 “Per-field expected values”. The GPS schema and batched distinct assignments remain unspecified. |
| C22 | 297,576 | Editable paged table | Confirmed | U:438,445 “editable cells”, “Pages are 128 rows”. |
| C23 | 325 | Bounded host inference | Confirmed | C:1016–1027 “one self-contained” ONNX file per model, eleven operator types, “512 operators”, “8 billion multiply-adds” per invocation. |
| C24 | 325,1053–1054 | A helper lacks any GPU-assisted path | Missed | N:548–556 “validated host kernels, package WGSL”. No direct device. N:28–34 allows a custom CPU runtime without its own thread pool. |
| C25 | 326,964 | Import and stack a derivative | Confirmed | L:134,289 “staged file, verification, stack with sources, receipt”. The failure boundary needs clarification below. |
| C26 | 386,993 | Full-window view | Confirmed | D35–36 and U:808–810 “once the shared full-window frame exists”. This is conditional. |
| C27 | 389 | Add a mask component | Confirmed | L:132 “Includes a plugin component placement”. D46 permits coverage alone. |
| C28 | 417 | Job plus live tone stage | Confirmed | K:1923 “job” merge and “raster.effect” tone map. L:209–210 “ordered multi-image leases”. |
| C29 | 419–420 | Group by capture time with the listed grants | Wrong citation | L:111 “capture time” is a property. P:104,160–161 “Metadata queries use `document.read`.” Add that grant. |
| C30 | 449 | Two-image motion estimation | Confirmed | C:1007 “flow(a,b,spec)” and S:2846 “services().flow”. This is no guarantee of focus alignment quality. |
| C31 | 486 | 500 MP output exceeds file cap | Weak | P:644 “2 GiB per file” applies to staged bytes. 3 GB is uncompressed RGB16. Encoding can change that size. |
| C32 | 511,999 | Video encoding service | Confirmed | C:1003 “encode_video(frames, spec)” preserves timestamps. A specific codec and sequence feed still require an offer. |
| C33 | 512 | Rating write | Confirmed | M:1015 “rating: Option<Rating>”. An absent rating is representable. |
| C34 | 545 | Using membership on the search read path | Wrong citation | M:1011–1014 “impl Edit” contains “membership”. Use collections and the projected item references. |
| C35 | 546 | Thumbnail grid | Confirmed | U:386,439–445 “node or asset reference”, “paged tiles”, “Thumbnail”. |
| C36 | 607 | Batch labels and flags | Confirmed | L:127 “set_flag”, “set_label”, “Batches”. |
| C37 | 613 | A custom crop view has to paint every image itself | Missed | U:385,560 “source crop” and U:613–618 “ImageHandle”. M:1219 allows region and scale. The host can draw a bounded crop. |
| C38 | 665 | Roughly 200 calls suffice to scan and group 100,000 items | Weak | M:385–392 “ends earlier at the response byte limit”. P:566 caps “65,536 issues”. Key projections and handle reuse matter. |
| C39 | 665 | Create native smart album | Confirmed | L:130 “Smart albums with typed rules”. Specific matching predicates still need an offer. |
| C40 | 692 | Host keyword nodes have parents and synonyms | Confirmed | L:115 “name, parent, synonyms”. No export flag printed there. |
| C41 | 719–722 | File arrival automatically imports the photo | Weak | L:64,287 “files arrived” and a loop prevention test. No import completion, deduplication or stable photo payload is promised. |
| C42 | 746–753 | Partial develop presets | Confirmed | K:1780 “host feature”, R:866 “changes included lanes”, L:75 “Develop”. |
| C43 | 773–778 | Embedded LUT | Confirmed | K:1781 “embedded on use”, L:76 “Profile browser as a LUT profile”. |
| C44 | 804 | Exporter can submit an arbitrary spread graph | Wrong citation | C:990–993 “Session code uses `cx.services()`”. K:1194–1198 offers bytes or a typed family plan. Neither defines this graph call. |
| C45 | 805–806 | Committed-change notifications and typed drag | Confirmed | M:437–440 “invalidations only”, U:515–519 “typed payloads”. Re-query on reset. |
| C46 | 832,836 | Backup plan as evidence of capability | Weak | L:352 “needs an exposed host backup command”. P:498 “project open/save” is refused. This is a prerequisite. |
| C47 | 864 | Relative develop edit | Confirmed | L:123 “absolute or relative”. No mapping from a controller tick to a specific field is defined. |
| C48 | 889–892 | Command slider preview and single commit | Confirmed | K:1871 “Cancel restores”, M:553–557 “replacement preview from that base”. |
| C49 | 896–897 | Read just-applied settings inside a draft | Wrong citation | M:507 “Reads on `Doc` still see the original snapshot.” Preview is a rendering token. |
| C50 | 917–925 | Source-visible script interpreter in five other hosts | Confirmed | K:1874 “consent shows the script source”, S:3083 “after the core”. |
| C51 | 946 | LightCraft can ship a macro asset | Wrong citation | K:1793 “All 22” yields to L:90 “asset.macro” under “Not hosted” by K:21–22. |
| C52 | 1000 | Delete check | Confirmed | L:287 “A delete veto blocks every delete entry point”. K:1619–1622 reserves irreversible action for the host. Specify required vs advisory policy. |

### Evidence for every ranked gap

Numbers are the suffixes of G-LGT in study lines 1008–1029. The grade addresses the factual premise.
Section 5 evaluates the remedies, including cases where a gap survives a failed citation.

| G | Grade | Text and scope |
|---|---|---|
| 01 | Confirmed | P:1048–1050 “one job budget”, K:1528 “one final transaction”, R:378 “single artifact”. See the limits below. |
| 02 | Confirmed | P:832–838 “Unavailable”, 846–853 “trusted host data”, 881–883 “10 per minute per entry” and “256 KiB”. |
| 03 | Weak | C:1022–1026 “Reject other attributes or operations” and constrained tiling. N:28 “custom CPU runtime” remains. No vendor graph proves universal failure. |
| 04 | Weak | M:998–1025 “Apply recipe revisions” and “declared fields” are real constraints. The claim that everything needs an app operation overlooks common properties. |
| 05 | Wrong citation | K:1198 “entry never holds the destination”. L:55 already has “Post-processing stage”. Composition of encoded outputs is missing. |
| 06 | Missed | S:2169 “64 MiB quota”, S:3191–3192 “owner's call”. R:892–893 “fresh map” expressly covers updates. |
| 07 | Confirmed | K:2176 “launching programs”, L:149 “photo.editExternal” refused. L:183 still renders the host's own copy. |
| 08 | Missed | M:1216–1217 “`files` gates original bytes through a captured picker input”. K:1850 mentions “mosaic planes”. No catalog-to-mosaic contract. |
| 09 | Missed | P:575 “Current document session only”, 647 “Overwrite requires a trusted preview”. Missing repeat authority, tree creation and removal. |
| 10 | Weak | K:1545 “host service calls, not a plan node”, C:1007 “CPU/GPU”. No general job graph, but no compulsory all-Wasm merge either. |
| 11 | Confirmed | K:262–265 “placement data and any probe answers”, L:55 “not saved in the catalogue”. No automatic photo-field binding there. |
| 12 | Confirmed | C:403–404 “statistics” is a graph reduction. C:996–1009 offers no many-item session equivalent. |
| 13 | Wrong citation | P:196 “device.send”, 927 “per direction”. Input alone grants no output. A separate send scope exists. |
| 14 | Confirmed | P:835 “loopback and local IPC”, 915–918 “paired or OS-authenticated peer” and unchanged default limits. |
| 15 | Weak | U:473–474 “region and scale” for stack preview and “zoom and pan” for clips. K:1851 omits LC. Item binding is the narrow gap. |
| 16 | Weak | K:2174 “start the host flow and read its result state”. No concrete entitlement operation, expiry or meter. A paid download can work without an in-app check. |
| 17 | Missed | L:203 “records the package id and digest”, 280 “preset apply carry the stage”. R:862–864 “named empty slots” leaves bundled resource binding open. |
| 18 | Weak | P:112–116 “same rule to derived values”, 137–141 “target coverage and edit types”. No distinct consent for sensitive writes or private inference on pixels. |
| 19 | Confirmed | P:923 “initially for MIDI and control surfaces”. No camera grant or device stream. |
| 20 | Missed | L:79 “Keyword vocabularies” wins over K:1791 “Word lists, term rules, hyphenation”. No hierarchy import contract. |
| 21 | Confirmed | P:209 “64 MiB of decoded data”, M:1249 “Bounded pixels or samples”. No large value transport by reference. |
| 22 | Confirmed | K:1564 “typed payload”, S:1624 “Exported”, L:64 “after export”. None prints a result schema. |

**Citation count.** Of 52 C rows, 34 are confirmed, 8 weak, 8 wrong and 2 missed. Of 22 G rows, 9 are
confirmed, 6 weak, 2 wrong and 5 missed. Together that is 24 weak or wrong out of 74 citation tests.
The following drill-downs explain those grades and do not add to the denominator.

### What batching actually buys

| Scope | Exact words or cells | Consequence |
|---|---|---|
| P §13:1041, E §10.2:1184 | “256 MiB”, “30 s / 60 s per unit”, “64 MiB per chunk / 256 per unit” (P) | Working memory, work/elapsed, delivered output/calls. Output is distinct from a media input. |
| P §13:1046–1050 | “initial qualification defaults”, “at most 1,000 steps and 8 MiB”, “two jobs per installation, 10 minutes elapsed, 10 GiB cumulative output and 4,096 total host calls” | One aggregate covers finite units. Concurrent jobs are limited, not lifetime job count. |
| P §13:1068–1071, E §10.2:1188–1193 | “Larger offline doubles the entry's work and elapsed limits” with “unchanged aggregate caps” | App can lower defaults. Offered larger units require user choice. Neither party can raise framing limits. |
| P §6:632–645 | “512 MiB cap per file and 1 GiB per action”, “1,000 matching entries per enumeration”, “at most 100 files, 2 GiB per file and 10 GiB per batch” | Picked input, listing and reviewed output respectively. One root does not authorize unlimited batches. |
| K §1.7:204–205,213, §2.10:1528,1544–1553 | “Hard limits stay in” P §13, “one final transaction”, “checkpoints with `batch@1`”, “at least every 100 ms” | Cancellation checks are required. Offline progress at least every 500 ms consumes resources too. |
| K §3.2:1873 | “Item list, per-item receipt, resume from checkpoint, no prompts, grants given ahead, headless runner” | Resume is already part of the proposed contract. Prompt-free execution presumes prior grants. |
| E §10.1:1156–1157, §10.2:1174 | “Spans per call; per host call” = “64; 8”, “Items per batch” = “64”, “batch items counted one by one, refused ones included” | These are wire batches. A projected page is one read. Packaging 64 reads into one crossing costs 64 calls. |
| E §11.1:1295, §11.3:1338 | “4 per app; at most 2 jobs per installation”, “A job is one session-context call” | No specified transition from an exhausted unit to the next call. S:1570–1579 gives Done, DoneWith or Partial, with no checkpoint token. |
| M §12:1272–1275, §14:1334–1338 | “One transaction per destination”, “A retry reconciles receipts”, “No chunk publishes.” | A draft may travel in pieces. That cannot enlarge it or make multiple commits atomic. |

**Worked cases.** These are bounds, with no timing assumptions.

- 50,000 projected rows need at least 98 full-size pages. 100,000 need at least 196, or 782 at the
  default 128. Use `page` and `more`, since `collect_all` stops at 4,096 rows (M:385–392).
  A 196-call scan might fit a unit. At one new handle per row, P:566–568 exhausts a table before the
  end even if live rows are released. M:92–101 forbids serializing node handles as durable IDs.
- Two operations per image give at most 128 photos per unit and 2,048 per job before overhead.
  For 100,000 images that is at least 782 units and 49 job budgets. Neither 50 visible jobs nor 50
  approvals follows. A 600-second run reporting twice a second could spend about 1,200 calls on progress
  if each report uses an import (E:1338). Cancel checks need not be imports.
- Five 45 MP images at 16 bytes per pixel require at least 55 spans per pass with 64 MiB spans.
  Three passes mean 165 spans per set and 33,000 for 200 sets. For 100 frames it is 72 GB and 3,300
  spans over three passes. At eight bytes per pixel the paper's 30 and 1,800 are reasonable.
  E:914–918 labels `rgba16` for codecs. M:1223 defaults to 4 MiB chunks. Neither a fixed number
  of spans per call nor elapsed feasibility follows. Streaming can avoid holding all frames.
- For 3,000 distinct recipe patches, one step each needs at least three drafts. A semantic operation can
  represent a batch (M:621–622, L:126–129). The five drafts for 5,000 coordinates assume one step per
  distinct value. A host still charges expanded work. An 800-file delivery takes at least eight reviewed
  output batches and a 2,000-file delivery at least twenty, subject also to bytes.
- R:369–378 sets “16,384 frames and 64 MiB” across reachable documents in one artifact. L:6,249–250
  and R:1032 put recipes and versions in the catalog journal and snapshot. Budget a single catalog
  snapshot as one artifact until an explicit partition rule exists. Count placements, including copies,
  not photographs. Even 8,193 blobs of 8 KiB exceed the byte cap before counting frame payloads.

Thus bounded independent chunks are plausible today on paper. M:547–551 rechecks dependencies.
P:595–596,956–961 and A:755–756,762 prevent automatic restart on open, carryover on update and reuse
of stale handles. There is no specified durable continuation across admissions, grouped history across
commits or authority to continue publishing after close. Raise none of those limits by inference.

### D14 and the catalog family, operation by operation

M §7:612–626 requires at least one declared operation, with individual binding and testing. The shared
paging, authority, stale-revision and journal rules are substantive. M §7.12:998–1025 supplies the
following surface. “Partial” means an author still needs the omitted type or behavior to implement it.

| Operation and M line | Contract | Boundary |
|---|---|---|
| `items` 1005 | Partial. Filter a library projection to a page of stable items. An absent original need not hide metadata. | `ItemFilter`, field projection and the capture-key inventory are unspecified. Use M:321–333 common queries on L:111 for named fields. |
| `versions` 1006 | Partial. Four-state page with authored recipe identity and source revision. | No numeric recipe schema, current-version rule or interpolation. L:112 supplies version zero locally. |
| `collections` 1007 | Partial. Page of collections with stable IDs and references. | No member paging, hierarchy traversal, smart-rule format or collection creation here. |
| `keywords` 1008 | Partial. Four-state page per item, IDs independent of labels. | No whole vocabulary, unused terms, synonym expansion or export rule. |
| `rating` 1009 | Usable typed read. Empty when unrated, distinct from missing and pending. | Bounds must come from an offered schema. No fixed star scale is printed. |
| `add_version` 1012 | Partial. Typed creation produces a draft-local version ID. | `VersionInit` is opaque in the text. No patch to an existing recipe or file import. |
| `membership` 1013 | Partial. Journaled edit to an existing collection, checked for scope and membership rules. | No definition of `MembershipPatch`, ordering, duplicate policy or edits to smart collections. |
| `set_keywords` 1014 | Partial. Journaled per-item keyword patch with ID checks. | No patch algebra, term creation or hierarchy merge. L:128 adds local creation on demand. |
| `set_rating` 1015 | Usable optional write with native undo. M:1590 calls for empty-rating and stale-edit tests. | No flag, color label or bulk API in this signature. |

D14 added a family with useful narrow contracts. It did not adopt L:119–154 wholesale. L:96–98 still asks
for it. M:709–717 separately proposes developed images and masks where offered. M:1208–1217 permits
managed asset import from authorized input. Neither promises enrollment as a photo. M:298–299 exposes
preset descriptors only. L:124 directly supports amount 0–1, so draft readback is unnecessary in that range.

### Export, storage and file boundaries

1. **Pixels and format.** L:55,59,170,175 already order pixel stages after resize and before encode.
   K:1220–1228 supplies a streaming codec. D21, K:1191–1208 and A:426–431 separate production of bytes
   or a typed writer plan from the host's destination. An exporter can specialize in delivery.
   No generic step takes an earlier exporter’s encoded output and pipes it into the next.
2. **Policy.** A fixed caption works. Per-photo text or a saved logo position needs declared input
   binding. A session can precompute parameters where the host exposes a placement. D32 does not
   create per-item placements on the export slot. A private encoder can select fields it emits.
   An export check can block. Neither can scrub another encoder's finished bytes. K:1564–1570,1619–1622
   supplies no such reply vocabulary. An after-export event arrives too late.
3. **Synchronization.** Reconcile local item/version, destination, rendering recipe, metadata digest and
   acknowledged remote ID. Only acknowledged work becomes current. Compare again after edits, undo,
   removal, reconnect or a reset (M:431–450). Treat unknown delivery as pending reconciliation.
   P:654–655 leaves committed edits in history after file failure. A pre-commit “published” flag lies.
   Change notifications cannot replace a durable ledger. A small document bag can hold some links.
4. **Storage.** P:26,666–682 keys preferences by digest, entry, app, profile, installation and variant.
   The limits are 1 MiB per value, 1,024 keys and 8 MiB per entry, 32 MiB per installation per app
   profile. Cache is evictable at 64 MiB per entry and 256 MiB per installation. S:2168–2172 separately
   promises private package storage. Even the proposed 64 MiB falls short of P41. A reviewed file
   export could save a large index for manual repicking. That is no transparent database or shared cache.
5. **Updates.** R:886–906,916–917 preserves old maps, including unavailable namespaces. New digests start
   empty unless the user approves a declared conversion. Bags allow 64 KiB per value, 128 keys per owner
   and namespace, 8 MiB per package per document, 32 MiB and 65,536 pairs per artifact. Private preferences
   cross proven same-source updates only by explicit validated copy (P:965–969). Derived data stays
   separate. Old placements keep exact pins until undoable upgrade (R:771–790). E:376–399 moves session
   state during a swap. That is distinct from granting the new digest access to old durable data.
6. **Handoff.** A user can export a reviewed rendition, open it elsewhere, then pick a completed file.
   P:165–170,618–629 admits a snapshot, M:1226–1229 a managed copy, and L:134,289 a verified derivative
   from a stage. There is no editor launch, return watcher or general conversion of a picked file to a
   trusted returned derivative. The host's own Edit External path is distinct. A typed sibling transfer
   cannot carry a path or live handle. At 16 bytes per pixel the entire 64 MiB permits 4,194,304 pixels
   before metadata. Encode-to-file and explicit import remain useful.
7. **RAW.** A selected item confers no original byte access (P:160–161). A separately picked original
   can be decoded by an importer or custom code. This avoids inventing an implicit originals grant.
   K:1850 lists three input points. L:187–190 supplies oriented scene-linear Rec.2020 floats.
   C:57–70 and E:914–918 give no sensor pattern, black levels or calibration contract. A RAW file,
   a sensor plane and developed pixels are three different inputs. No job inherits a raster extension.

### What to change in the proposed proof sequence

Use the second proof at study lines 1088–1090 to test two independently authored packages with a
host-controlled final check. Add a failing case where the second encoder reintroduces stripped fields.
Run the third proof across an unplugged drive and a catalog edit after staging. Replace the last proof's
single-undo assumption with an explicit test of 1,500 distinct patches and a documented refusal or split.
Test a 100,000-row read with and without handles before choosing a larger budget.

## 4. Verdicts retested

B means the central workflow fits the described offer. L means a useful version works with a named loss.
X means an essential part needs a new contract or a refused authority. I count a bounded implementation
if it still performs the product's defining action. File exchange by the user alone does not implement
a plugin integration. These are 28 study groups, not 28 independent vendors or 100 inventory rows.

| §3 | Product | Was | Now | Break attempt or rescue |
|---|---|---|---|---|
| 1 | Negative Lab Pro | B | L | Convert a roll and freeze statistics. A scanner DNG needing the matching input profile (P06) has no equivalent profile pack. The live plugin stage also loses the positive when bypassed. |
| 2 | LR/Mogrify | L | L | A static border and watermark work. A title per photo plus byte-target JPEG feeding a separate publisher has no agreed handoff. |
| 3 | MarkMyPics | L | L | Provisional on P11. Multiple marks can be composited. Stored positions on a photo cannot automatically drive an export-only pass. |
| 4 | Metadata Wrangler | L | L | Own an encoder and omit fields. Cannot apply the policy to arbitrary final output or inject permitted fields into an unrelated publish pipeline (P12–13). |
| 5 | SmugMug | X | X | A local gallery queue and reconciliation UI are possible. A synchronized folder does not acknowledge an upload or a remote deletion (P14–17). |
| 6 | Collection Publisher | L | L | Refresh selected files to reviewed destinations. No guest directory layout operation, unattended overwrite or reconciliation of removed copies across sessions. |
| 7 | Geoencoding | L | L | Match a picked log and stage GPS edits. External reverse lookup and maps remain unavailable. A packaged local gazetteer gives narrower coverage. |
| 8 | Topaz | X | X | A bounded local filter or a separately picked RAW is possible. Neither runs the vendor program nor supplies its RAW denoise and DNG return path. Model incompatibility alone is unproved. |
| 9 | PureRAW | X | X | A custom decoder and bundled correction tables help one camera. The host has no mosaic stage, module retrieval or vendor round trip. |
| 10 | Nik | L | L | Live looks and a separate point tool work. Reopening the vendor's reversible TIFF (P30) and directly editing dynamic points on a selected stage are lost. |
| 11 | Photomatix | L | L | A small bracket set can be tiled and stacked. Repeating full-quality alignment over a shoot lacks defined continuation. A `merge.hdr` candidate at L:154 has no parameter contract. |
| 12 | Helicon Focus | X | L | For a short, bounded stack, tile a sharpness-weighted blend, save transforms and brush strokes, then reread only the selected source region for retouch. Re-render to a new derivative. Large stacks, instant retouch and RAW-to-DNG parity remain unproved. |
| 13 | LR/Enfuse | L | L | Small exposure or focus fusion works. The outside alignment executable and uninterrupted large batch do not. No fixed one-set rule exists. |
| 14 | LRTimelapse | L | L | Rating and numeric ramps work in chunks. A second deflicker pass cannot read its just-staged recipe as developed pixels. Commit and refresh, losing a single undo. |
| 15 | Excire | X | X | Small local features or manual file shards are possible. No authorized persistent 800 MB signature store or automatic whole-library media scope. A manual keyword search loses the defining prompt search. |
| 16 | LrGeniusAI and AI Image Tagger | X | X | A small classifier can assign tags. It cannot substitute for prompt-driven captioning via the refused remote or local backend. No qualified equivalent model was identified. |
| 17 | Aftershoot | L | L | A small detector with review crops and rating writes is plausible. Learned personal profiles and guaranteed whole-shoot throughput are absent. C:1022 rejects training in host inference. |
| 18 | Imagen | X | X | Importing settings from a picked file is useful. It cannot submit training or editing jobs to the service. Per-photo calls and billing are not inherent requirements. |
| 19 | Teekesselchen and Duplicate Finder | B | L | Project EXIF keys and review a bounded duplicate set. A whole catalog scan retaining IDs for all groups fails the handle test. Many distinct keyword edits also exceed one draft. |
| 20 | Controlled Vocabulary and Keyword Master | L | L | Separate the products. Support reviewed paste and keyword creation locally. No automatic web search for P51 or precise hierarchical dictionary merge for P50. |
| 21 | Smart Shooter | L | L | A host-managed hot folder can trigger bounded work during the open session. The actual tether service, immediate end-to-end ingest guarantee and camera controls are missing. |
| 22 | Mastin Labs | B | B | Could not break the scoped partial-setting pack. Apply unrelated lanes, remove the pack and retain copied values. Mobile distribution and decorative frames are outside this test. |
| 23 | RNI | L | L | A host LUT or an amount-controlled effect approximates a look. Neither demonstrates the vendor's native profile-browser behavior or verified package reference resolution. |
| 24 | SmartAlbums | L | L | A bounded layout editor can stream a custom raster output in strips. A 7,200 × 3,600 float spread alone needs about 396 MiB. No general exporter graph or online proofing. |
| 25 | TPG LR Backup | L | X | Compressing one manually picked backup is possible. It neither collects host configuration nor automates startup backup. L:352 depends on a missing command. |
| 26 | MIDI2LR | X | X | Keyboard shortcuts cover discrete commands. No core input grants, continuous knob stream or feedback session. Output itself is designed for the later phase. |
| 27 | The Fader | B | L | L:124 covers 0–1. The 150% case (P60) needs actual preset values or a stronger host operation. M:507 rules out the proposed workaround. |
| 28 | darktable scripts and Capture One plugins | L | X | Compiled commands can mimic individual scripts. They do not enable user scripts in this host. Both external-editor launch and remote publish are refused. |

**Changes.** B → L three, L → X two, X → L one. B → X, L → B and X → B zero each.
Totals move from 4 B / 16 L / 8 X to **1 B / 18 L / 9 X**. The Helicon rescue depends on bounded
sources, renewed grants and a fresh job for the final result. It makes no performance promise.

Study lines 930–949 do partition the remaining 74 IDs. The claimed 50/18/6 split lacks an unambiguous
per-ID treatment of LC017 and LC060. Lines 77 and 936–949 also exclude then count LC097–100.
Do not add those counts to the group verdicts. The original table has seven owner flags.
Its count is internally consistent. Its interpretation of which changes need approval is too narrow.

## 5. Gaps confirmed, corrected, rejected and added

I used the owner test from `needs/README.md:50` and the repository rule for data caps. A new public
operation, user choice, quota, grant or changed delivery guarantee needs a decision. Applying a settled
decision, clarifying scope or testing an existing guarantee does not. Sizes below are comparative estimates.
All changes keep one gate, host scheduling, no in-process native code and no guest execution on open.
Network, loopback and devices remain unavailable in core at every level (P:832–842, spine §8).

### Disposition of the original proposals

| G | Finding and smallest compatible remedy | Decision |
|---|---|---|
| 01 | Real, too broad. Separate job continuation, transaction size, output approvals and artifact capacity. Reject unbounded time, automatic combined undo and per-photo quotas with no global ceiling. D26 and D48 still apply. | Yes |
| 02 | Real. A small request could carry a thumbnail. Large unattended sends cannot use the current policy. Reject package-defined trusted endpoints and silent retries. Keep host-owned descriptors and reviewed operations for a later phase (O1, K:2173). | Yes |
| 03 | Real limits, uncertain product fit. Test an authorized graph before adding operators. Keep work charged and tiling conditional. Do not make model downloads a second network path or give a helper the device. | Yes for widening |
| 04 | Partial. Specify projections and missing argument types before promoting host-specific edits. D31 keeps single-host contracts local. A generic opaque patch would defeat typed validation. | Yes for new operations |
| 05 | Real composition gap. Retain D21. Add a host policy and delivery input to existing slots. Keep the ledger separate from rendering and honor D26. D19 alone adds no policy vocabulary. | Yes |
| 06 | Real for large indexes. Reject package-ID-only access and the arbitrary 1 GiB default. Start with a measured, revocable, rebuildable index. Keep durable delivery receipts separately. | Yes |
| 07 | Real convenience and integration gap. Reuse the host editor action and a reviewed copy first. Reject guest-selected executables, arguments and ambient watches under K §7 and P:498. | Yes |
| 08 | Partial. Preserve the picker path. Require exact representation negotiation and decline mosaic requests until supported. Never widen every `media.read` grant to originals. | Yes for new scope or layout |
| 09 | Partial. Exact overwrite exists. Add reviewed host-managed mirror operations on recorded targets only. Never persist authority inside a catalog (P:592–596). Ingest needs a distinct read decision. | Yes |
| 10 | Partial. Begin with the existing ordered leases and pairwise service. A measured need can justify one host stack reduction. Reinterpreting `temporal@1` would change its semantics across hosts (K:48). | Yes for new operation |
| 11 | Real. Bind allowlisted per-item values to export parameters in the host. Validate principal, revision and D15 scope before rendering. No Processor callbacks. | Yes |
| 12 | Real for volume. Page reductions over approved evaluated media, budget each input. One unbounded call per library would evade work limits. Combine with 10. | Yes |
| 13 | Partial. Keep separate directional grants and finite sessions. Define relative mapping and gesture boundaries if the device phase opens. Do not silently reconnect. | Yes |
| 14 | Intentional deferral. A docked search panel can avoid a companion. A model server still needs pairing, payload review and a larger exchange. Do not couple release dates to 02. | Yes |
| 15 | Partial. Use a crop image and pointer tool now. An item source for Preview and an optional loupe interaction offer address different losses. | Yes |
| 16 | Narrow. Offline sales can happen outside the app. A signed boolean cannot meter usage. Defer host entitlements until required and keep all keys out of guest code (K:2174). | Yes |
| 17 | Partial. Keep existing stage carry. Specify bundled LUT resolution independently of camera transforms. Lens corrections do not fit a color LUT. Require a fixture before adding a global kind. | Yes |
| 18 | Partial. Field-derived reads already inherit restrictions. An inference-only flag misses CPU, shader and helper analysis. Define sensitive writes and retention for all paths. Do not promise detection of arbitrary private computations. | Yes |
| 19 | Intentional boundary. Keep camera control in the host. Define the event after successful import before considering any device class. | Yes for new event or hardware |
| 20 | Real schema gap. Keep the dictionary slot and specify a local vocabulary profile, merge on stable parent paths, collisions, cycles and export flags. Keyword Master is separate. | Yes |
| 21 | Real size loss. Explicit file export/import works. Never send a live file reference under P:210–212 and M:1252. A later host-streamed immutable value still needs both approvals and a decoded cap. | Yes |
| 22 | Real. Define receipt-only notification first. Avoid automatic file readback or after-the-fact redaction. Include canceled, unknown and skipped items. Merge with 05. | Yes |

### Missed failure cases to test

- **Consent and identity.** Select one photo, request the whole catalog's thumbnails, revoke during
  analysis and then reopen. P:153–161 requires explicit media binding. Neither whole-document metadata
  access nor `background` grants those pixels. After reopen the UI may offer Resume, with fresh handles.
- **Restart and scale.** Exercise 4,097 simultaneous handles, 65,537 issues, 1,001 distinct edits and
  101 outputs. Interrupt after a receipt but before checkpoint persistence. Reconcile by input digest,
  revision and destination before retry. Test both 16,385 tiny placements and fewer, larger ones.
- **Derivative consistency.** Fail publication after a successful document transaction, then undo and
  retry. L:134,289 must import verified managed bytes or show a recoverable pending link. A successful
  stack pointing to an absent file is unacceptable. Receipt reconciliation cannot depend on a live plugin.
- **Policy composition.** Chain a caption, resize, metadata removal, independent encoder and delivery.
  Test a thumbnail containing location, a later writer trying to restore it, and an unknown metadata
  container. Require final verification or refuse the sink. Never silently fall back to unfiltered delivery.
- **Presets.** Test a missing profile, unknown process version, 150% extrapolation, clipping and Cancel.
  The ordinary 0–1 amount needs no new permission. For unsupported fields prefer explicit refusal.
- **Backup and scripts.** Startup compression should operate on host snapshots after user action.
  Script support is a separate post-core product choice (O4). Ask for neither a generic process grant
  nor execution when opening a document.

### Ranked gaps I would keep

The ranking puts shared correctness before breadth. Original numbers show merges. An owner “No” row
covers clarification and tests only. Each row names the affected part of the product.

| Rank and ID | Gap | Products blocked or reduced | Smallest change | Chapter | Size | Owner |
|---|---|---|---|---|---|---|
| 1. L01 (01) | No defined continuation across finite admissions | Excire, Aftershoot, Photomatix, LRTimelapse | Extend batch receipts with a bounded cursor, dependencies, explicit resume, conflict and per-chunk undo rules. Reissue handles. | engine §11, kinds §2.10, SDK §5.14, permissions §13 | L | Yes |
| 2. L02 (05, 11, 22) | No composable export metadata and delivery contract | Wrangler, Mogrify, MarkMyPics, publish targets | Bind projected fields, order pixel passes, validate final metadata, supply sealed rendition to selected target and emit item receipts. | kinds §2.6, adapter §2.10, LightCraft §4 | L | Yes |
| 3. L03 (05, 06, 09) | Nothing keeps destination state current | Collection Publisher, SmugMug, Pixieset | Host ledger keyed by item/version and destination with separate pixel and metadata status, tombstones, retry and conflict resolution. | persistence §6, document API §§4–5 | M | Yes |
| 4. L04 (09, 19) | Repeat folder delivery and ingest lack safe authority | Folder mirrors, Smart Shooter, backup | Reconfirm host-owned roots. Review a relative tree, reconcile only owned files, signal verified imports with stable identity. Keep cameras host-owned. | permissions §§5–6, LightCraft §§2–3 | L | Yes |
| 5. L05 (06) | No agreed private store for library-scale analysis | Excire, culling and face indexes | Resolve SDK quotas, measure 100,000 signatures, partition by library and authority, protect conversions and allow clear/rebuild. | permissions §§6,10, SDK §8.5 | L | Yes |
| 6. L06 (01, 04) | Large projections may exhaust handles or exceed media scope | Duplicate finders, Excire, Aftershoot | Offer explicit scoped media sets and page-local leases with host rebinding. Demonstrate scans beyond 65,536 issues. | document API §§2–3, permissions §§2,5 | M | Yes |
| 7. L07 (04) | Catalog payloads and edit semantics are incomplete | Duplicates, keyword tools, Imagen, LRTimelapse | Specify the nine operations and publish local metadata and recipe schemas. Test missing originals and stale patches. | document API §7.12, LightCraft §3 | M | Yes |
| 8. L08 (new) | Derivative import can outlive a failed publication | HDR, focus stacks, external edits | Back the derivative with verified managed bytes and reconcile a separate output receipt under D26. | LightCraft §§3,7, document API §§5,10 | M | No |
| 9. L09 (07, 21) | Full-resolution editor round trips lack a managed return | Topaz, DxO, Nik, Helicon, Capture One class | Offer a host-selected external edit with explicit mode, completion, validated return and separate import. Use manual file exchange for large sibling transfers first. | LightCraft §§3–4, permissions §§2,6 | L | Yes |
| 10. L10 (08) | RAW representation cannot be negotiated reliably | PureRAW, Topaz, negative scans | Advertise only supported points. Separately specify authorized picker-to-item matching and a sensor layout before offering mosaic input. | kinds §3.2, compute §2, LightCraft §4 | L | Yes |
| 11. L11 (01) | Catalog placement density is unqualified | Negative Lab Pro, Nik, stage packs | Define artifact accounting across versions, test boundary refusal and qualify a bounded partition scheme before changing caps. | persistence §§2,14 | M | Yes for caps |
| 12. L12 (10, 12) | No bounded reduction over many developed images | LRTimelapse, roll analysis, merges | Add paged ROI statistics over pinned versions. Measure pairwise alignment before generalizing graph access. | compute §9, document API §10 | M | Yes |
| 13. L13 (18) | Sensitive edits and derived face data lack a complete policy | Geocoding, Aftershoot, Excire | Add field-specific write review and use-bound retention for derived data across execution paths. | permissions §§2,6,12 | M | Yes |
| 14. L14 (03) | Inference excludes some large or unsupported models | AI denoise, prompt search, captioning | Qualify a representative model with measured costs. Add only demonstrated operations under finite budgets. | compute §9, native §6 | L | Yes for widening |
| 15. L15 (02, 14) | Remote delivery and local model services are deferred | SmugMug, Imagen, LrGeniusAI | Preserve refusal. Later qualify separately approved host transfers and paired local requests with bounded payloads and receipts. | permissions §9 | L | Yes |
| 16. L16 (17, new) | Preset content, resource binding and strength are underspecified | RNI, The Fader, film packs | Resolve packaged resources by digest. Offer tested numeric extrapolation and separate profile validation where needed. | persistence §9, SDK §4.6, LightCraft §3 | M | Yes |
| 17. L17 (15) | No arbitrary-item viewer or dynamic stage interaction in the loupe | Aftershoot, Nik, Helicon | Bind Preview to an authorized item. Offer existing interaction only where the loupe supports it. | UI §§3,5, LightCraft §5 | M | Yes |
| 18. L18 (20) | Vocabulary import lacks hierarchy semantics | Controlled Vocabulary | Validate a local dictionary profile and conflict-aware merge. | kinds §2.13, LightCraft §2 | S | Yes |
| 19. L19 (new) | Backup automation has no host snapshot operation | TPG LR Backup | Host selects non-secret configuration, compresses an immutable backup and returns a receipt. | LightCraft §3, permissions §4 | M | Yes |
| 20. L20 (13) | Device gestures lack a transaction boundary | MIDI2LR, TourBox | After device approval, map input to typed fields with a finite gesture, one undo and separately authorized feedback. | permissions §9, UI §5.5 | M | Yes |
| 21. L21 (new) | No user-script offer in this host | darktable-style automation | After O4, offer command scripts with source review and fixed grants. Keep external launch excluded. | kinds §3.2, SDK §12, LightCraft §2 | M | Yes |
| 22. L22 (16) | No specified offline entitlement result | Vendors requiring in-app licence checks | If needed, expose a host-verified entitlement result only. Leave billing outside the plugin. | kinds §7, permissions §10 | M | Yes |

## 6. Confirmed contradictions between chapters

### The study's fourteen reports

I count five direct conflicts in the studied offer or behavior (3–6 and 11), plus stale requests (12).
Other reports identify risks or omissions without establishing incompatible requirements.

| Study §6.1 | Ruling | Chapter text and resolution |
|---|---|---|
| 1 · RAW | Partial | K §3.2:1850 lists mosaic, camera linear and scene linear at a **declared** point. L §4:161–168,187–190 supplies only the last. C §2:63–70 lacks a mosaic layout. This is a missing profile, not a promise that each host offers every point. |
| 2 · Temporal | Unresolved offer | K §3.2:1842 names LC and reads the same bound input at other times, up to 64 samples. L §2:88–89 denies a timeline role for the filmstrip. It never denies all time-based media. No stack-as-time mapping follows. |
| 3 · Badges | Confirmed | L §2:72 assigns grid badges to `ui.overlay`. D33, K §2.6:1276–1280 and U §6.1:771, §6.2:796 give LC item badges to `ui.decorations`. Keep the overlay passive. |
| 4 · Nik points | Confirmed for editing | L §8:313 uses a control-point overlay. U §5.3:689 gives it “no hits, no capture and no keys”. Drawing is possible. Editable points require L §2:73's tool or U §2.9:297–302 handles. K:1851 omits LC. |
| 5 · Fields and dictionaries | Confirmed list mismatch | L §2:74,79 includes both. K §§2.12–13:1713–1715,1791 omits LC and describes inline text and lexical data. K:21–22 settles host intent. Searchable metadata and vocabulary schemas remain gaps. |
| 6 · Asset source | Confirmed | K §2.6:1129 “Every app except PC” and A §11:1284 include it. L §2:87 explicitly excludes it and wins here. Local sources would require no network (K:1137). |
| 7 · Originals | Conditional | L §8:322 says “originals”. P §2:160–161 denies original file bytes. M §10:1219–1222 allows actual source pixels without proxy substitution. The row only conflicts if it means file bytes. It cannot justify RAW processing as written. |
| 8 · Transfer | Overstated | L §8:342,351 names transfer without promising a size. P §2:209 caps it. M §11:1249 specifies bounded media. Larger full-resolution transfers fail. Smaller ones fit. |
| 9 · Enrollment | Refuted as a contradiction | L §2:64 and §7:287 do not require an enrollment to span restarts. P §5:575 permits a current-session watch. Persistent unattended ingest would require new authority. |
| 10 · L2 count | Unproved estimate | L §8:298,321–324,350 asserts workflows. D27 makes the offer decisive. No lower bound on all possible algorithms follows from these chapters. The missing data and compute proofs invalidate reliance on the count. |
| 11 · Shader | Confirmed and settled | K §2.1:291 and §3.2:1852 still assume core compute. D39 supersedes D34. Spine §5:239–242 and N §6:552 require `gpu-compute@1`. |
| 12 · Requests | Confirmed stale | L:384–398 requests 2 and 3 are settled by D16 and D15. Requests 1 and 4 also have decisions, D14 and D12. L:96–98 still counts eleven families against spine §6:263–268. |
| 13 · Storage | Refuted as stated | E §6.2:541–543 implements D47's shared session and per-entry gate. P §§6,10:668–682,965–969 and R §10:887–904 specify persistent ownership and conversion. See §3 for survival and the separate SDK conflict below. |
| 14 · Personal data | Incomplete coverage | D15 scopes reads. P §2:112–116 also covers rights and derived field values. P:137–142 scopes edits. Neither mandates a dedicated biometric inference line. Silence on a distinct action is no contradiction. |

### Additional conflicts and ambiguities that affect these build sheets

| Area | What conflicts | Consequence |
|---|---|---|
| Storage contract | S §8.5:2168–2172 gives per-user package settings and a permission-free 64 MiB store. P §§1,6:26,666–682 prescribes per-entry settings and isolated disposable cache, with no matching general store. S:3191–3192 leaves the quota open. | Align the public promise and gate. Even if `storage` is a third facility, its retention and update rules are missing. Do not use it as cross-entry access. |
| Placement writes | S §5.14:1590 identifies the write as `common::OwnData`. S §7.6:2047 gives that operation no grant. P §2:146–149, R §2:189–193 and M §5:536–539 require `document.edit`. | Require edit scope on writes. Reading a bound Processor input stays free. D51 settles spelling. |
| Missing stages | L §6:253 offers “export without missing stages”. R §4:499–507, §5:657–659 and §6:697–698,727–728 forbid waiving a block. | Permit a matching final rendition or an explicit authored bypass and recheck. No global override. |
| Group publication | K §2.6:1210–1212 and A §2.10:430–433 require atomic exporter groups. P §6:651–655 makes the publication unit one file. L §7:283 allows partial batch results. | Specify the group boundary and backend guarantees. Cancel before publication differs from cancel between groups. D26 separates edits and files. |
| Job execution | E §11.3:1338 calls a job one call. P §13:1041,1048–1050 and E §10.2:1184 budget finite units. S §5.14:1570–1579 defines no yield token for K §3.2:1873 checkpoint resume. | Missing unit-to-call mapping. Do not assume a job can reach the aggregate maximum or extend it. |
| Preset contents | S §4.6:510–511 says “parameters only”. R §9:858–871 allows opaque state and animation. L §4:201–204 carries stages. | D54 resolves source versus packed file format only. Define the host-recipe preset payload separately from the entry preset. |
| Other host lists | K §2.13:1790 omits LC for shaders, 1792–1793 gives all apps snippets and macros. L §2:81,90 does the reverse. | Follow the local slots. Source-visible scripting remains deferred under O4. |
| Overlay hits | K §2.8:1478 allows “hit regions for tooltips only”. U §5.3:689 says “no hits”. | Specify passive host hover separately from guest input. Neither permits dragging. |
| Preview binding | S §3.6:325 mentions a command or page. K §3.2:1871 restricts `preview@1` to commands and K §2.8:1451 lists only taps for pages. | Put the draft in a command. A page can host its UI without claiming an independent extension. |
| Hook deadline | K §§1.7,2.11:215,1629 gives checks two seconds. P §13:1042 and E §10.2:1185 give a Hook 50 ms work and 250 ms elapsed. | A two-second event window cannot be treated as guest time. Specify how many checks share the window. |
| Processor interaction | K §2.1:400–402 says no session code in a Processor entry. D42 and spine Appendix A:441–442 explicitly allow its `interact@1` part. | Preserve the session-only exception without enabling host calls during render. |

Two apparent conflicts already have answers. A §4.1:755–756 defers K:1560's open event until the next
admitted evaluation, consistent with D24. S:2090–2091 makes saved file references conditional on a live
grant. P:574–576,592–603 makes saved identity insufficient to restore a file or folder handle.

The SDK's placement-data spelling also supersedes the example at M:541–545 by D51. K:14–16 still uses
the old registration rule. These are known naming changes awaiting the revision pass, with no change
to the verdicts.

## 7. Sources

### Design key

All chapter citations use file lines in this review's checkout. D14, D15, D19, D21, D24, D26, D27,
D31–33, D39, D42, D47–48 and D51 take precedence where noted.

| Key | File |
|---|---|
| Study | [Lightroom research](../light.md) and [inventory](../../../redesign/apps/lightcraft.tsv) |
| D | [Decisions](../../decisions.md) and [spine](../../00-spine.md) |
| K | [Kinds and extension registry](../../kinds.md) |
| L | [LightCraft app plan](../../apps/lightcraft.md) |
| M | [Document API](../../document-api.md) |
| P | [Permissions](../../permissions.md) |
| E | [Engine](../../engine.md) |
| R | [Persistence](../../persistence.md) |
| S | [Author SDK](../../sdk.md) |
| C | [Compute](../../compute.md) |
| N | [Native helper](../../native.md) |
| U | [UI](../../ui.md) |
| A | [Adapter](../../adapter.md) |

### Product references

All product links in §2 resolve below. Read 2026-12-12, except the failed request marked in P11.
The archived Fader page and older vocabulary guide establish historical behavior only.

[dup]: https://helpx.adobe.com/lightroom-classic/desktop/organize-photos-in-lightroom-classic/find-and-manage-duplicate-photos.html
[tether]: https://helpx.adobe.com/lightroom-classic/desktop/import-photos/import-photos-tethered-camera.html
[nlp]: https://www.negativelabpro.com/guide/basics/
[mog]: https://photographers-toolbox.com/products/lrmogrify2.php
[mark]: https://markmy.pics/
[other]: https://markmypics.com/how-it-works
[wr]: https://regex.info/blog/lightroom-goodies/metadata-wrangler
[sm]: https://www.smugmughelp.com/hc/en-us/articles/18212816221332-Upload-from-Lightroom
[pix]: https://help.pixieset.com/hc/en-us/articles/115003504512
[cp]: https://regex.info/blog/lightroom-goodies/collection-publisher
[geo]: https://regex.info/blog/lightroom-goodies/gps
[top]: https://docs.topazlabs.com/topaz-photo/plugins/lightroom-classic
[gpu]: https://docs.topazlabs.com/photo-ai/system-requirements
[dx]: https://userguides.dxo.com/en/pureraw/workflow-as-a-lightroom-classic-plug-in
[dxmod]: https://userguides.dxo.com/en/pureraw/general-overview
[dxsys]: https://userguides.dxo.com/en/pureraw/settings
[nik]: https://userguides.dxo.com/en/nikcollection/workflow
[hdr]: https://hdrsoft.com/download/lrplugin.html
[hdrb]: https://www.hdrsoft.com/download/hdr-batch-lightroom-plugin.html
[hel]: https://www.heliconsoft.com/focus/help9/english/HeliconFocus.pdf
[enf]: https://photographers-toolbox.com/products/lrenfuse.php
[lrt]: https://lrtimelapse.com/workflow/visual-workflow/
[exc]: https://excire.com/en/excire-search/
[gen]: https://lrgenius.com/help/docs/faq/
[as]: https://support.aftershoot.com/en/articles/6508163-setting-your-ai-automated-culling-preferences-in-aftershoot
[ase]: https://support.aftershoot.com/en/articles/6673181-how-to-cull-and-edit-using-aftershoot
[im]: https://support.imagen-ai.com/hc/en-us/articles/6401097189905-How-many-photos-are-needed-to-build-a-profile
[imt]: https://support.imagen-ai.com/hc/en-us/articles/6069711141009-What-is-a-Personal-AI-Profile
[imp]: https://support.imagen-ai.com/hc/en-us/articles/4544978323857
[imfree]: https://support.imagen-ai.com/hc/en-us/articles/6398395326993-Imagen-trial-explained
[tee]: https://www.bungenstock.de/teekesselchen/
[cv]: https://controlledvocabulary.com/help/cvkc-lightroom.html
[km]: https://photographers-toolbox.com/products/keywordmaster.php?sec=quickguidelr3
[ss]: https://ssdocs.tethertools.com/lightroom_plug-in.html
[mast]: https://mastinlabs.com/products/instant-everyday-lightroom-desktop-presets
[rni]: https://reallyniceimages.com/products/rni-all-films-5-pro-for-adobe-lightroom
[sa]: https://pixellu.com/smartalbums/
[sae]: https://help.pixellu.com/article/800-smartalbums-image-editing-features
[tpg]: https://www.photographers-toolbox.com/products/mdawson/tpglrbackup/
[back]: https://helpx.adobe.com/lightroom-classic/desktop/manage-catalogs-and-files/back-catalog.html
[tb]: https://www.tourboxtech.com/photo-editing/tourbox-for-lightroom-classic/
[fade]: https://www.capturemonkey.com/thefader_old/
[dt]: https://docs.darktable.org/usermanual/5.6/en/lua/darktables-scripts/
[co]: https://support.captureone.com/hc/en-us/articles/36474788637725-How-Open-With-and-Edit-With-work-in-Capture-One
