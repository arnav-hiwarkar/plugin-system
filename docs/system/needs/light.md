# What Lightroom-class plugins need

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under [the spine](../00-spine.md)

This file tests the plugin-system design against the plugin ecosystem of Lightroom Classic, with Capture One,
darktable and photo-library tools where they show needs Lightroom's plugins do not. The host under test is
LightCraft ([apps/lightcraft.md](../apps/lightcraft.md)). Nothing in the design is built. Chapter references are to
files in `docs/system/`. "D" numbers are rows of [decisions.md](../decisions.md). Inventory ids (LC001 to LC100) are
rows of `docs/redesign/apps/lightcraft.tsv`.

## 1 Summary

1. I tore down 28 products covering every class in the scope: 4 are Buildable, 16 are Buildable with a named
   loss, 8 are Blocked.
2. The 8 blocked products are the ones photographers pay most for: AI denoise (Topaz Photo AI, DxO PureRAW), AI
   search (Excire Search), AI keywording with a language model, cloud AI editing (Imagen), publishing to a photo
   site (SmugMug class), focus stacking at real sizes (Helicon Focus) and control surfaces (MIDI2LR class).
3. I found 22 gaps (G-LGT-01 to G-LGT-22), ranked in section 6. Seven need an owner decision; the rest are
   contract work.
4. The largest gap is scale. A job is capped at 10 minutes and 4,096 host calls, a transaction at 1,000 steps, an
   output batch at 100 files. A delivery of 800 files is eight batches; a library index is 50,000 photos and hours.
5. The `catalog` family (D14) has five reads and four edits. It has no recipe, metadata, flag, label, stack or
   collection-create operation, so every catalogue plugin falls back to LightCraft-only operations.
6. Recipes-not-pixels works: a negative converter fits as a develop stage with frozen analysis in placement data.
7. Export has stages but no chain: one `io.exporter` is both the format and the destination, so a watermark, a
   metadata filter and a publish target from three packages cannot be combined.
8. Network and local services are refused, and the broker as designed (256 KiB per request, a review per request,
   host-written connectors) could not carry a photo upload even after it ships.
9. The inference service (128 MiB of weights, eleven operator types) and the native helper (no GPU, no thread pool)
   cannot run the models the AI products ship.
10. Of the 100 inventory rows, 26 are covered by teardowns and 74 are classified in section 4 (50 buildable, 18
    with a loss, 6 blocked). I recommend adding 16 rows for classes the inventory misses (section 2).

## 2 Inventory check

### 2.1 What the market uses today

Six "best plugins" lists for 2026 (S01 to S06) name the same products again and again: Nik Collection, Luminar
Neo, Topaz Photo AI, DxO PureRAW, Excire Search and Aftershoot, with The Fader and PhotoSafe as the small
utilities. None of the lists is a sales ranking, and three are published by vendors, so I treat them as a set of
candidates.

The host itself has moved. Lightroom Classic now detects exact duplicate files and stacks them (S36), ships an
Assisted Culling tool that sorts selects from rejects (S21), has built-in tethering for Canon, Fujifilm, Nikon and
Sony with live view (S45), and limits its built-in watermark to one per export pass (S57). Each built-in narrows
a plugin class without closing it: metadata-based duplicate finders, AI culling apps and multi-watermark tools all
still sell.

### 2.2 Classes and products the inventory misses

| # | Missing class or product | Why it matters | Source |
|---|---|---|---|
| 1 | AI culling apps (Aftershoot) | On every 2026 list; works beside the catalogue through ratings in metadata | S20, S21 |
| 2 | AI editing-profile services (Imagen, Aftershoot Edits) | Paid per photo; writes develop settings for whole shoots | S23, S24 |
| 3 | Publish service to a photo site (SmugMug official plugin) | Inventory has only one Flickr row, marked offline | S28, S29 |
| 4 | Client-gallery publish (Pixieset, PhotoShelter) | The delivery route for wedding and portrait work | S31, S32 |
| 5 | Self-hosted library publish (Immich publisher) | A publish service to the user's own server | S33 |
| 6 | Control surfaces (MIDI2LR, Loupedeck, TourBox Dynamic Panel) | No row at all; tests `devices` | S40 to S44 |
| 7 | Vendor tether plug-ins (Fujifilm) and host tethering (Capture One) | Camera control beyond folder ingest | S46, S47, S48 |
| 8 | Preset packs (Mastin Labs) | The most sold kind of add-on has no row | S50 |
| 9 | Profile packs (RNI All Films 5) | Profiles that hold a camera profile, settings and a LUT | S51, S52 |
| 10 | AI keywording with a language model (LrGeniusAI, AI Image Tagger) | Cloud or local model server; newer than Any Vision | S37, S38 |
| 11 | Luminar Neo as a round-trip editor | Named on several 2026 lists; its HDR extension replaced Aurora HDR | S01, S17 |
| 12 | Album design (Pixellu SmartAlbums) | Album tools read the same files and follow edits | S54 |
| 13 | Watermark tools (MarkMyPics) | Built-in is one watermark per export | S56, S57 |
| 14 | Keyword vocabularies (Controlled Vocabulary Keyword Catalog) | Data-only product for stock work | S58 |
| 15 | Capture One plugin classes (publish; edit with or open with) | A second host with only two plugin types | S60 |
| 16 | darktable Lua scripts | Scripts that add export targets and call outside tools | S61, S62 |

### 2.3 Rows that are obsolete or weak

| Row | Finding | Source |
|---|---|---|
| LC028 LR/Mogrify 2 | Still downloadable (version 5.10, donationware), but forum reports say it fails on recent macOS and needs an Intel build of its image tool on Apple silicon | S09, S10 |
| LC078, LC079 duplicate finders | Still useful for metadata matching; exact-file duplicates are now a host feature | S35, S36 |
| LC088 Photomatix batch | Current; the Aurora HDR alternative named in the scope is discontinued and replaced by an HDR extension of Luminar Neo | S16, S17 |
| LC097 to LC100 | Host built-ins used as references, not plugins; keep them out of buildability counts | inventory |
| LC072 Any Vision | Superseded in practice by language-model taggers (row 10 above) | S37, S38 |
| Loupedeck (not in inventory) | Vendor site carries an end-of-sales notice; treat MIDI2LR and TourBox as the live references | S42 |

### 2.4 What the other hosts show that Lightroom does not

Sources: S22 for Lightroom Classic, S47, S48 and S60 for Capture One, S61 and S62 for darktable, S33 for the
library publisher.

| Host | What its add-ons do | Consequence for LightCraft |
|---|---|---|
| Lightroom Classic | Lua scripts in the host process. In plain words a plugin may add menu commands, export and publish targets, export post-process steps, custom metadata fields, web gallery engines and dialogs; it may read and write catalogue records and develop settings, call the network and start other programs. It gets no docked panel and no pixels inside the develop pipeline | Every pixel product is a separate program reached through files. Our stage slots are more than this host gives |
| Capture One | Two plugin types: publish to a service, and edit with or open with another program. "Open with" sends the original, "edit with" sends a processed copy. Tethering, live view and camera settings are host features | Tethering belongs to the host; a plugin system needs a clean handoff rule more than a camera API |
| darktable | Lua scripts ship with the program since 5.6. They add export targets, video export through an outside encoder and helpers that manage outside executables. Pixel modules are built into the program | Users expect to write small scripts; `scripts@1` is not offered by LightCraft |
| Photo libraries (Immich publisher) | A publish target for a self-hosted server | A local-network destination is still `network` |

## 3 Teardowns

Each build sheet names entries by kind (spine Appendix A) and extensions (kinds.md §3.2). Compute paths: G graph,
S shader, K Wasm kernel, N native, I host inference. "App op" means an operation listed in
[apps/lightcraft.md §3](../apps/lightcraft.md), which is LightCraft-only.

### 3.1 Negative Lab Pro (LC082)

Sources: S08.

**Anatomy.** A plugin for camera-scanned and scanner-made film negatives. The user samples white balance from the
film border, crops, opens the plugin window from the plug-in menu, picks a source type and a colour model and
converts one frame or a roll. The plugin analyses each frame inside the crop, less a border buffer percentage, and
leaves the photo with ordinary develop settings that show a positive, so the result stays a raw edit. A second tab
tunes tone, colour balance and density. It ships camera profiles the user copies into the profile folder. Version 3
adds roll analysis (one analysis across a roll) and preset management. Its analysis is saved in the photo's
metadata so the plugin recognises the frame later. It does not work in Photoshop. Older pages price it at 99 USD.

**Needs.** Linear pixels before the tone curve; a histogram per channel inside a region; a sampled film-base
colour; per-photo saved analysis; batch over a roll of 36 to 40 frames with one shared analysis; presets; profiles;
custom per-photo fields (film stock, scanner); no network at conversion time.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `raster.effect` at the LightCraft input point (inversion and density); `job` with `batch@1` (roll analysis); `command` (convert selection); `asset.preset` (film looks); `element.field` (film stock) |
| Permissions | None for the stage. `media.read` (selected photos) and `document.edit` for the analysis job |
| Compute | G: per-channel curves and matrix are pointwise host kernels. Analysis in the job from bounded tiles. A probe (D8, kinds.md §2.1) can supply a histogram, but preview and export would then differ, so the analysis is frozen |
| Document API | App ops `patch_develop` (adds the stage), placement data write (D32, document-api.md §5). No family operation covers either |
| UI | Generated stage section (apps/lightcraft.md §5); one declared point handle for the film base (ui.md §2.9); `ui.panel` for the roll view |
| Saved state, fallback | Stage placement in the recipe with placement data; missing stage shows bypassed with a badge and blocks export (apps/lightcraft.md §6) |

**Verdict.** Buildable. The stage is a better fit than the original, because it sits before the tone controls and
the sliders then work the normal way round. The camera profiles are not needed: the input point is already
scene-linear. Small costs: G-LGT-04 (the recipe edit is an app op) and G-LGT-12 (roll statistics need many reads).
One hard limit: an artifact holds at most 16,384 placement records (persistence.md §2), so a catalogue cannot hold
more converted frames than that (G-LGT-01).

### 3.2 LR/Mogrify 2 (LC028)

Sources: S09, S10.

**Anatomy.** An export post-process step. In the export dialog the user turns on any of: outer and inner borders,
graphic watermarks, text annotations built from photo metadata, resizing, sharpening, colour profile conversion and
"compress to file size", which searches for the best JPEG no larger than a byte target and is slow. It runs after
the host has rendered each file and before the file reaches any export or publish target, so it works together with
other export plugins. It drives an outside image tool: bundled on macOS (Intel build), installed separately on
Windows. Version 5.10; donationware.

**Needs.** Rendered pixels per exported photo; the photo's metadata as text; fonts; a picked logo file; a changed
output size (borders add pixels); repeated encodes to hit a byte budget; composition with any target.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `raster.effect` in the export post-processing slot with `extent@1` (border changes the grid, D12); `io.exporter` for the byte-budget JPEG; `asset.preset` for saved setups |
| Permissions | None for fixed text and package logos. `files` for a picked logo (`FileRef`, ui.md §2.2) |
| Compute | G: composite, resample, host text shaping and rasterising (compute.md §9). Byte budget: `encode_image` service in a loop inside the exporter |
| Document API | None offered to a Processor (kinds.md §2.1: no host calls). The caption text therefore cannot come from the photo |
| UI | `ui.page` in the export page slot (ui.md §6.1); `Font` and `Colour` parameters |
| Saved state, fallback | Export preset; a missing export stage blocks that export |

**Verdict.** Buildable with a named loss: no per-photo text. A Processor receives only its parameters and bound
image, so a caption cannot name the photographer, title or date of each photo (G-LGT-11). The byte-budget encoder
cannot be combined with another package's destination (G-LGT-05).

### 3.3 MarkMyPics (watermark tool)

Sources: S56, S57.

**Anatomy.** A watermark plugin that works offline. It applies text or logo watermarks during export, more than
one per photo, and also lets the user place a signature photo by photo from the library, so the position is a
per-photo decision that later exports reuse. A directory lists it at 29 USD once or 4 USD a month, with a limited
free tier. I found no vendor page in search, so the details rest on one third-party listing.

**Needs.** As 3.2, plus a per-photo saved placement (position, size, which signature) that is not a develop edit,
and a way to place it by dragging on the photo.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `raster.effect` in the export slot; `tool.pointer` or declared handles to place the mark; `asset.template` or package images for signatures |
| Permissions | `files` for a picked logo; `document.edit` to save a per-photo placement |
| Compute | G |
| Document API | Per-photo placement has two homes: a stage in the recipe (then it shows in every output) or a plugin value on the photo (app op `set_plugin_value`), which an export-slot Processor cannot read |
| UI | Loupe overlay handles (apps/lightcraft.md §5); export page |
| Saved state, fallback | Plugin value per photo (persistence.md §10) |

**Verdict.** Buildable with a named loss: per-photo placement only as a develop stage. The clean form, an export
stage that reads a per-photo plugin value, needs G-LGT-11.

### 3.4 Metadata Wrangler (LC003)

Sources: S25, S27.

**Anatomy.** An export filter. In the export dialog the user chooses which metadata groups and single fields to
strip or keep (location, camera serial, lens, software, keywords, thumbnails) as each image is written. It is built
on a well-known metadata library and runs for any export or publish target the user has, including other plugins'.
Free, with registration by donation.

**Needs.** The final encoded file or its metadata set, after the host and any other plugin have finished; a rule
set saved as a preset; composition with every target; proof that a stripped field is absent from EXIF, IPTC and XMP.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | Planned as `io.exporter` wrapping host codecs with a metadata policy (apps/lightcraft.md §8); `asset.preset` for policies |
| Permissions | None for the picked destination; `document.read` naming location and contacts when the policy inspects them (D15) |
| Compute | Host encode |
| Document API | Projection of the photo's metadata into the exporter |
| UI | `ui.page` in the export page slot |
| Saved state, fallback | Export preset; block when missing |

**Verdict.** Buildable with a named loss: it works only as its own export format. It cannot filter what another
package's exporter writes, which is the product's whole point (G-LGT-05). The smallest fix is a host-applied
metadata policy that a hook supplies as a typed reply (D19).

### 3.5 SmugMug publish service (with Pixieset and Flickr as the same class)

Sources: S28 to S32.

**Anatomy.** The user signs in to the site once in the plugin's settings, then sees the site's folders and
galleries as publish collections in the library. Dragging photos into a collection marks them "to publish";
Publish renders and uploads them. A later edit marks a photo "modified" and the next publish replaces it. A sync
command pulls the gallery structure from the site; photos appear only where the catalogue already has the matching
files. Deletions on the site are detected and the user chooses to remove locally or publish again. Users report
that two-way sync is weak and that the plugin assumes the galleries are managed from the library. Pixieset's plugin
syncs structure only and warns that uninstalling loses the link between photos and galleries. Friedl's Flickr
plugin adds full publish support beyond the host's built-in one.

**Needs.** An account with host-held credentials; hundreds of uploads of 5 to 20 MB each, unattended, resumable;
remote ids and URLs per photo; a per-photo state (new, modified, published, to delete) that the host updates when
recipe or metadata change; collections owned by the service; remote reads (structure, comments); state that
survives plugin updates and catalogue moves.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `io.exporter` (destination) with `batch@1`; `job` (publish, sync structure); `hook.event` on catalogue change with `background` (mark modified); `ui.decorations` (state badges); `ui.panel` (collections); `ui.page` (settings) |
| Permissions | `network` (site hosts), `document.read`, `document.edit` (albums, plugin values), `background` |
| Compute | Host render and encode |
| Document API | App ops for albums and plugin values; no publish-state model anywhere |
| UI | Panel, badges, settings page; host account sheet (permissions.md §9) |
| Saved state, fallback | Ledger of remote ids; per-photo state |

**Verdict.** Blocked. `network` is refused until a later phase (permissions.md §9). When it ships, the broker still
cannot carry this product: a request is at most 256 KiB, each request needs its own review, there is no unattended
send, the rate is 10 a minute, and a connector descriptor is host data that a third party cannot supply
(G-LGT-02). The publish state has no home (G-LGT-05, G-LGT-06).

### 3.6 Collection Publisher (LC001; same class as LC002 and LC100)

Sources: S34.

**Anatomy.** A publish service whose target is a folder on a local or mounted drive. The user picks a root folder
and a set of collections; the plugin mirrors the collection tree as folders of exported files and keeps them
current: new photos are exported, edited ones re-exported, removed ones deleted from the mirror. Users point it at
a folder that a sync client uploads, which is the common route to cloud storage.

**Needs.** A destination root that stays granted across sessions; thousands of files; create, replace and delete
inside that root only; a ledger of what was written and from which revision; change detection; replay after an
unplugged drive.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `job` with `batch@1` (publish); `io.exporter` (tree layout); `hook.event` on catalogue change; `ui.decorations`; `ui.panel` |
| Permissions | `files` (folder grant: list, create), `document.read`, `background` |
| Compute | Host render and encode |
| Document API | Album tree read (common model); per-item receipts (kinds.md §3.2 `batch@1`); staged publication with an outcome per file (D26) |
| UI | Panel; job list |
| Saved state, fallback | Ledger in private settings (permissions.md §6: 8 MiB per entry) |

**Verdict.** Buildable with named losses. An output batch starts at 100 files (permissions.md §6), so a
2,000-photo mirror is twenty reviewed batches (G-LGT-01). A folder grant is worded "until you close this document"
(permissions.md §2), so the root must be picked again each session (G-LGT-09). Replacing a changed file needs a
trusted preview per target; deleting a removed file has no operation ("no directory deletion", permissions.md §2).

### 3.7 Geoencoding Support (LC009)

Sources: S26.

**Anatomy.** A location toolkit. The user loads a tracklog from a GPS logger or phone, sets a clock offset, and
the plugin writes coordinates and altitude to each selected photo by capture time. It also looks up place names
for coordinates from online services, copies locations between photos, and shows photos on online maps. It adds
features the host lacks, such as altitude from the tracklog.

**Needs.** A picked tracklog file; capture times of thousands of photos; writes of coordinates (a different value
per photo); online reverse geocoding and map display; a review before writing.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `command` (match tracklog) with `preview@1`; `job` with `batch@1` for large sets; `ui.panel` (review table) |
| Permissions | `files` (picked tracklog), `document.read` naming location (D15), `document.edit` |
| Compute | None |
| Document API | App op `patch_metadata`; the `catalog` family has no metadata operation |
| UI | `Table` with paged rows (ui.md §3.4) |
| Saved state, fallback | None; edits are native |

**Verdict.** Buildable with a named loss: no place-name lookup and no map, both of which need `network`
(G-LGT-02); LightCraft keeps its own place-name download as a refused host command. Writing location is a write of
a personal field, and D15 speaks only of reads (G-LGT-18). 5,000 different coordinates are five transactions
(G-LGT-01).

### 3.8 Topaz Photo AI (LC085)

Sources: S11.

**Anatomy.** A separate program with neural models for denoise, sharpen, upscale and face recovery. From the
library there are two routes. The plug-in menu command hands the raw file itself to the program, which denoises on
raw data and returns a DNG that lands next to the original in the catalogue. The "edit in" route sends a rendered
TIFF and skips raw denoise. The vendor tells users to run the raw route first and then continue developing the DNG.
The plugin exists for the Classic host only. I could not find model sizes or GPU requirements in public pages.

**Needs.** The original raw bytes (or mosaic data) of selected photos; large convolutional and transformer
networks on a GPU; a new full-resolution file added beside the original and stacked with it; batch over a shoot;
model downloads; a vendor account and licence check.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | Round trip: none possible (starting a program is not a kind, kinds.md §7; `photo.editExternal` is a refused app command, apps/lightcraft.md §3). Port: `job` with `inference@1` and `batch@1`, `asset.model`, `ui.page` |
| Permissions | `media.read`, `document.edit`; `files` if it must read the original; `native` for a helper |
| Compute | I: host inference is limited to one ONNX file, eleven operator types, 128 MiB of weights and 8 billion multiply-adds per call (compute.md §9). N: the helper has no GPU device (native.md §6) |
| Document API | App op `add_derivative`; `media.read` gives decoded media, not original bytes (permissions.md §2) |
| UI | `ui.page` in the `dialog` slot with the `Preview` widget (before and after) |
| Saved state, fallback | The result is a derivative file, so nothing breaks when the plugin is missing |

**Verdict.** Blocked. The round trip is refused (G-LGT-07). A port cannot run: by my estimate a plain 17-layer,
64-channel denoiser costs about 0.55 million multiply-adds per pixel, so one call covers a 120 × 120 pixel tile and
a 45 megapixel photo needs about 3,100 calls, against 4,096 host calls for a whole job (G-LGT-03, G-LGT-01).
Transformer models need operators the service does not list. Raw-domain input has no contract (G-LGT-08). There is
no licence mechanism (G-LGT-16).

### 3.9 DxO PureRAW (LC084)

Sources: S12.

**Anatomy.** A raw pre-processor. It demosaics, denoises with the vendor's neural method and applies lens
corrections from optics modules matched to the camera and lens, then writes a linear DNG (or TIFF or JPEG). Its
installer adds a library plugin. The user selects raw files, runs the plugin, picks a method and output options in
the program's window, and the results come back into the catalogue, optionally into a collection. The vendor
recommends a supported GPU and lists some GPUs as unsupported. A review gives the system floor as macOS 14 or
Windows 10 22H2.

**Needs.** Sensor mosaic data before demosaic; camera and lens identity; per-lens data modules fetched on demand;
GPU inference over 24 to 100 megapixel frames; a new DNG next to each original; import of that file; batch.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | Port: `raster.effect` with `raw@1` and `inference@1` at the input point, or a `job` writing derivatives; `asset.model`; no asset kind for lens modules |
| Permissions | `media.read`, `document.edit`, `files` (originals), `network` (module downloads) |
| Compute | I or N, as 3.8 |
| Document API | App op `add_derivative`; no import operation in the `catalog` family |
| UI | `ui.page` dialog with `Preview` |
| Saved state, fallback | Derivative file, or a stage that blocks export when missing |

**Verdict.** Blocked. `raw@1` promises mosaic planes (kinds.md §3.2) but LightCraft's input point is already
demosaiced scene-linear and compute.md gives `raw@1` no buffer layout (G-LGT-08). The model limits, the helper
without a GPU and the refused round trip are as 3.8 (G-LGT-03, G-LGT-07). Optics modules need downloads
(G-LGT-02) and a pack kind (G-LGT-17). The inventory row asks for `media.read` "originals", which that permission
does not give.

### 3.10 Nik Collection (LC090 to LC096)

Sources: S14.

**Anatomy.** Seven separate filter programs: analogue film looks, colour filters, noise reduction, HDR, sharpening,
black and white, and local colour and tone. The installer adds external-editor presets to the library. The user
picks "edit in" and a Nik program; the host renders a TIFF (or JPEG) copy with the current develop settings; the
program opens in its own window; the user stacks filters, places local adjustments on the photo and saves; the copy
updates in the catalogue beside the original. Opening the same TIFF again with "edit original" restores the filter
stack from a recipe saved in the file. The same programs run under Photoshop, PhotoLab and Affinity.

**Needs.** Full-resolution rendered pixels; a large window with before and after; a filter stack with presets; a
variable number of local adjustment points placed on the image; a re-editable recipe; a bracket set for the HDR
program; GPU filters.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `raster.effect` per filter at the scene or display point; a mask generator at the mask component point; `tool.pointer` (control-point tool); `ui.page` in the `workspace` slot (ui.md §6.2: offered once the shared full-window frame exists); `asset.preset`; `asset.lut`; `job` for the HDR merge (see 3.11) |
| Permissions | None for stages; `document.edit` for session parts that write placement data |
| Compute | G and S: blurs, curves, grain, structure filters are host kernels or fragment shaders (compute.md §4, §5) |
| Document API | App ops `patch_develop`, `add_mask`; placement data for the point list (D32) |
| UI | Generated stage sections; `Preview` widget; declared handles for fixed controls (ui.md §2.9) |
| Saved state, fallback | Stages in the recipe; export blocks when a stage is missing |

**Verdict.** Buildable with a named loss, and as a redesign: stages in the recipe replace the TIFF copy, which is
a gain. The loss is local adjustment points. A variable list of points needs session overlay code, and `interact@1`
is not offered by LightCraft (kinds.md §3.2). The points therefore live in a separate `tool.pointer` the user must
switch to, not on the selected stage (G-LGT-15). The app plan gives the points to a `ui.overlay`, which has no
hits (ui.md §5.3). The vendor's own programs cannot be reached (G-LGT-07).

### 3.11 Photomatix Pro and its batch plugin (LC088)

Sources: S16, S17.

**Anatomy.** The export plugin takes a selected bracket set, renders 16-bit TIFFs, opens the HDR program with
alignment, ghost removal and noise options, and the user picks a preset to tone-map or fuse. The saved result is
imported back and stacked. A separate batch plugin merges many bracket sets unattended with one preset; a bundle is
listed at 129 USD. The Aurora HDR alternative is discontinued; its maker now sells an HDR merge extension inside
another editor.

**Needs.** Three to nine full-resolution frames per set; alignment; ghost detection; a 32-bit merge; local tone
mapping with large-radius filters; a new image in the catalogue; grouping of a shoot into sets by capture time;
unattended batch over hundreds of sets.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `job` (merge) with `batch@1`; `ui.page` in the `dialog` slot; `raster.effect` (tone map, live on the merged image); `asset.preset`. This is composition row 16 of kinds.md §4 |
| Permissions | `media.read`, `document.edit` |
| Compute | K in the job (256 MiB working memory, 64 MiB per read span, permissions.md §13; document-api.md §10); G for the tone-map stage |
| Document API | App op `add_derivative`; common-model read of capture times for grouping |
| UI | Dialog with `Preview`; generated section for the tone-map stage |
| Saved state, fallback | Merged image is a derivative; tone map is a stage |

**Verdict.** Buildable with a named loss. One set fits: five 45 megapixel frames are about 30 read spans a pass.
The batch does not: 200 sets at three passes is about 18,000 reads against 4,096 host calls and ten minutes for a
job (G-LGT-01). The merge runs as Wasm on the CPU because no chapter lets a job run a host graph over several
images (G-LGT-10). The tone map as a live stage is better than the original.

### 3.12 Helicon Focus (LC087)

Sources: S15.

**Anatomy.** A focus-stacking program. The user selects a stack of frames shot at stepped focus, exports through
the plugin (TIFF by default, or raw in and DNG out), and the program opens with the stack. It aligns the frames
(focus steps change scale), then renders with one of three methods: weighted average, depth map or pyramid. The
user can retouch the result by brushing in pixels from any single source frame, then saves, and the file returns to
the catalogue. The returned DNG is already demosaiced.

**Needs.** Tens to hundreds of full-resolution frames; scale, shift and rotation alignment; a per-pixel sharpness
measure and depth map; pyramid blending; aligned source frames kept for the retouch brush; a new file; many cores
and much memory.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `job` (stack) with `batch@1`; `ui.page` in the `workspace` slot; `tool.pointer` (retouch brush) |
| Permissions | `media.read`, `document.edit` |
| Compute | K in the job; host `flow` service for alignment (compute.md §9) |
| Document API | App op `add_derivative` |
| UI | Workspace page; no host widget shows a set of photos with a brush source |
| Saved state, fallback | Derivative file |

**Verdict.** Blocked as this product. A 100-frame stack at 45 megapixels is about 36 GB of decoded pixels and
1,800 read spans over three passes, inside one ten-minute job with 256 MiB of working memory (G-LGT-01, G-LGT-10).
The retouch brush needs the aligned frames kept between the job and the tool, and the only store is a 64 MiB
evictable cache (G-LGT-06). The round trip to the real program is refused (G-LGT-07). Small stacks without
retouch are the case in 3.13.

### 3.13 LR/Enfuse (LC029), with a note on panoramas

Sources: S19.

**Anatomy.** A plugin that blends a bracket set or a small focus stack by exposure fusion: it weights each frame
per pixel by exposure, contrast and saturation and blends pyramids, with no HDR intermediate and no tone mapping.
It drives open-source command-line tools for alignment and fusion, can re-import the result and copy metadata to
it, and is donationware. This description is from general knowledge and the inventory; I did not re-read its page.

**Needs.** As 3.11 without the dialog: selected frames, alignment, a blend, a new file, batch by set.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `job` with `batch@1`; `command` (fuse selection); `asset.preset` |
| Permissions | `media.read`, `document.edit` |
| Compute | K in the job |
| Document API | App op `add_derivative`; stack operations are app ops |
| UI | Generated form for the command |
| Saved state, fallback | Derivative file |

**Verdict.** Buildable with a named loss: CPU only and one set per job at large sizes (G-LGT-10, G-LGT-01). A
live alternative would be a develop stage that reads the other frames of its stack. kinds.md §3.2 lists
`temporal@1` as offered by LightCraft, which has no time axis; if that row means "other frames of a stack or
sequence", it is the right tool and needs a definition. Panorama stitching is the same shape with a harder limit:
a 500 megapixel 16-bit result is about 3 GB, over the 2 GiB per-file output cap (permissions.md §6).

### 3.14 LRTimelapse (LC083)

Sources: S18.

**Anatomy.** A companion program plus library scripts and an export plugin, for day-to-night timelapse sequences
of hundreds to thousands of raw frames. The program reads the sequence, plots a brightness curve and marks a few
keyframes with star ratings. A wizard corrects the exposure jumps of a "holy grail" shoot from EXIF values. The
user reads the metadata into the library, develops only the keyframes, runs a sync script, saves metadata to
files, and returns to the program. It interpolates every develop setting between keyframes, renders developed
previews, and its visual deflicker computes a small exposure offset per frame from those previews, in several
passes. The user reads metadata again, exports the frames through the export plugin, and the program encodes the
video. Exchange is through XMP sidecar files at every step.

**Needs.** An ordered sequence; read and write of every numeric develop setting per frame, including gradients;
ratings as keyframe marks; mean brightness of a region of each developed frame, repeated after each correction;
a per-frame exposure offset; export of a numbered image sequence or a video; long unattended runs.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `ui.page` in the `workspace` slot (curve and keyframes); `command` (mark keyframes, interpolate); `job` with `batch@1` (interpolate, deflicker); `io.exporter` (sequence or video) |
| Permissions | `document.read`, `document.edit`, `media.read`, `files` (output) |
| Compute | K for curves; host `encode video` service (compute.md §9) |
| Document API | `catalog.set_rating` (document-api.md §7.12); app op `patch_develop` per frame; drafts of at most 1,000 steps (permissions.md §13) |
| UI | `Canvas` plot (ui.md §4); `TileGrid` of the sequence (ui.md §3.4) |
| Saved state, fallback | All edits are native recipe values; nothing depends on the plugin after it runs |

**Verdict.** Buildable with a named loss, and simpler than the original because no sidecar exchange is needed. The
losses are scale. A 3,000-frame sequence is three or more transactions and undo steps (G-LGT-01). Deflicker needs
a developed-preview statistic per frame per pass, about 9,000 reads for three passes against 4,096 calls per job;
a host statistics call would make it one call per pass (G-LGT-12). A numbered image sequence of 3,000 files is 30
output batches; a single video file avoids that if it stays under 2 GiB.

### 3.15 Excire Search (LC081)

Sources: S13.

**Anatomy.** An AI search add-on that runs fully on the user's machine. After install the user initialises the
catalogue: the plugin analyses every photo and builds its own database. Reviewers report several hours for a
catalogue of 70,000 photos, about an hour per 10,000. Then the user searches by keyword from its own taxonomy, by
example photo, by faces, by colour, or by a free-text prompt with a strictness setting and a result count. Results
arrive as a generated collection. The 2026 version adds a search panel that runs as a small separate program
beside the library, with duplicates and similar-photo search. It is sold as a perpetual licence at 229 USD.

**Needs.** Preview pixels of every photo in the library, once, and of each new import; an image encoder and a text
encoder; a stored vector per photo and a nearest-neighbour index (by my estimate 2 to 4 KB per photo, so 200 to
400 MB for 100,000 photos); hours of background work that resumes; results as a collection; keyword writes; face
attributes; a docked or floating search surface with thumbnails.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `job` with `batch@1` and `inference@1` (index); `hook.event` on import with `background`; `ui.panel` (search); `command` (find similar); `asset.model` |
| Permissions | `media.read`, `document.read` naming faces (D15), `document.edit`, `background` |
| Compute | I for encoders; K for the index |
| Document API | `catalog.items`, `catalog.membership` (document-api.md §7.12); creating the result collection is app op `create_album`; pages of at most 512 rows (document-api.md §3) |
| UI | `ui.panel` with `TileGrid`; ranked rows come from the plugin in 128-row pages with a `Thumbnail` node (ui.md §3.4) |
| Saved state, fallback | No store fits the index: 8 MiB of document data per package (persistence.md §10), 32 MiB of settings and a 256 MiB evictable cache per installation (permissions.md §6) |

**Verdict.** Blocked at library scale. The index has no durable home (G-LGT-06). One job covers about 2,000
photos at two calls each and ten minutes, so 100,000 photos is 50 admitted jobs (G-LGT-01). Text and image
encoders of this class are transformer models, outside the operator list and the 128 MiB weight cap (G-LGT-03).
The search panel as a companion program needs `local-service` (G-LGT-14).

### 3.16 LrGeniusAI and AI Image Tagger (language-model keywording)

Sources: S37, S38.

**Anatomy.** Plugins that caption and keyword photos with a vision-language model. The user selects photos; the
plugin renders a small JPEG of each and sends it with a prompt to a model: a cloud service with the user's own API
key, a model server running on the same machine, or, in the newest version of one of them, a model run inside the
plugin's own helper. The model returns a title, caption, alt text and keywords; the user reviews and the plugin
writes them to metadata. One is open source and sold on a pay page; the other documents local-server use.

**Needs.** A rendered JPEG per photo; an HTTPS request of a few hundred kilobytes per photo, unattended, for
hundreds of photos; a user-supplied API key; or a loopback connection to a local model server; or a multi-gigabyte
model in process; an editable prompt; writes to title, caption and keywords; a review table.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `job` with `batch@1`; `ui.page` (review) in the `dialog` slot; `command` |
| Permissions | `media.read`, `document.edit`, and `network` or `local-service` |
| Compute | Remote, or I |
| Document API | App op `patch_metadata`; `catalog.set_keywords` |
| UI | `Table` with editable cells |
| Saved state, fallback | Edits are native metadata |

**Verdict.** Blocked. `network` and `local-service` are refused in the core (permissions.md §9). The broker as
written caps a request at 256 KiB and wants a reviewed action per request, so a 300 KB image upload per photo with
no click per photo does not fit (G-LGT-02). The chapter describes OAuth accounts and says keys never enter a
guest; it does not describe a user-supplied API key. An in-process language model is far over 128 MiB (G-LGT-03).
A fixed-vocabulary tagger with a small convolutional model is buildable, and is a different product.

### 3.17 Aftershoot (AI culling, with AI editing profiles)

Sources: S20, S21.

**Anatomy.** A separate program. The user makes an album from the folders of a shoot. The program ingests the
files, groups near-duplicates, detects blur and closed eyes, picks the best frame of each group and assigns star
ratings and colour labels by the user's rules. The user checks the picks in its review screen with face
close-ups, then exports: ratings and labels go to the files' metadata, and the library must read metadata from
files to see them. Its editing feature learns a personal profile from the user's past edits in library catalogues
and writes develop settings for each new photo. One review says culling works offline.

**Needs.** Preview pixels of thousands of files; detectors for faces, eyes and sharpness; similarity grouping; a
fast full-screen review surface with zoomed face crops and single-key rating; rating, flag and label writes for
thousands of photos; a per-photo develop prediction; training on 2,000 or more past edits.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `job` with `batch@1` and `inference@1` (analyse); `ui.page` in the `workspace` slot (review); `command` per rating key with `asset.keymap`; `asset.model`; `ui.decorations` (pick badges) |
| Permissions | `media.read`, `document.read`, `document.edit` |
| Compute | I for small convolutional detectors, which fit the operator list; K for grouping |
| Document API | `catalog.set_rating` exists; flag and colour label are app ops `set_flag`, `set_label`; `patch_develop` for edits |
| UI | No host widget shows a library photo at a chosen zoom and region inside a plugin page: `Preview` is for placements and `FrameViewer` for clips (kinds.md §3.2) |
| Saved state, fallback | Ratings and edits are native; group data in plugin values per photo |

**Verdict.** Buildable with named losses. Culling works inside the library with no metadata round trip, in pieces
of about 2,000 photos per job (G-LGT-01). The review screen has to draw its own images from `media.read` until a
photo viewer widget exists (G-LGT-15). Training a personal profile is not inference and has no route. Face crops
are biometric data derived from pixels, which D15 does not cover (G-LGT-18).

### 3.18 Imagen (AI editing-profile service)

Sources: S23, S24.

**Anatomy.** A desktop program that works beside the library and a cloud service behind it. The user points it at
a catalogue and a shoot, picks an editing profile and sends the job; the service returns develop settings for each
photo, which arrive in the catalogue as ordinary editable settings. A personal profile is trained from the user's
own past edits; sources give 2,000 or 3,000 edited photos as the minimum. Final edits can be sent back to refine
the profile. Billing is per edited photo with credits, and the trial covers 1,000 photos. I could not confirm what
image data is uploaded.

**Needs.** An account and billing; upload of per-photo data for thousands of photos, unattended; download of
per-photo settings; writes of develop settings to thousands of photos; reads of thousands of past recipes; a
transfer that survives sleep and restarts.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `job` with `batch@1`; `ui.page` in the `dialog` slot; `command` |
| Permissions | `network`, `media.read`, `document.read`, `document.edit`, `background` |
| Compute | Remote |
| Document API | App op `patch_develop`; recipe reads from the common model |
| UI | Host account sheet (permissions.md §9); progress in the job list |
| Saved state, fallback | Results are native recipe values |

**Verdict.** Blocked. The product is a network service and `network` is refused. Under the broker as written,
3,000 photos at 10 requests a minute is five hours and 3,000 reviewed actions (G-LGT-02). A companion-program form
needs `local-service` (G-LGT-14). Nothing in the design lets a vendor meter or bill use (G-LGT-16).

### 3.19 Teekesselchen (LC078) and Duplicate Finder (LC079)

Sources: S35, S36.

**Anatomy.** Duplicate finders that compare catalogue metadata, not pixels. The user opens the plugin from the
library menu, chooses which capture fields must match, and runs it over the catalogue or a selection. Matches are
marked with a keyword and collected in a smart collection; nothing is deleted. One is open source and donationware;
the other is listed at 8.50 GBP. The host now finds exact duplicate files by itself.

**Needs.** Capture fields of every photo (50,000 to several hundred thousand rows); grouping by a key; a keyword
write on matches; a collection of the result; no pixels and no files.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `job` with `batch@1` (scan); `command` (start, with a generated form) |
| Permissions | `document.read`, `document.edit` |
| Compute | None |
| Document API | `catalog.items` in pages of up to 512 rows (document-api.md §3, §7.12): 100,000 photos is about 200 reads, inside a job's 4,096 calls; `catalog.set_keywords`; a smart album by app op `create_album` |
| UI | Generated form; job list |
| Saved state, fallback | A keyword and an album, both native |

**Verdict.** Buildable. It must be a job, not a command (128 host calls). The capture fields come from the
LightCraft common model, so the plugin is not portable to another `catalog` host (G-LGT-04).

### 3.20 Controlled Vocabulary Keyword Catalog and Keyword Master (LC032)

Sources: S49, S53, S58.

**Anatomy.** The first is a data product: a keyword hierarchy for stock and editorial work, shipped as a plain-text
file with one keyword per line, indented by tabs for the tree, with synonyms and non-exported category terms
marked. The user loads it through the host's keyword import, which appends to the existing list; a forum thread
reports a list of more than 10,000 lines failing when imported whole. The second is a panel plugin that searches
the keyword tree as the user types and assigns the chosen keywords to the selected photos.

**Needs.** A keyword tree with parent, synonyms and an export flag per node; a merge on import; search over 10,000
or more nodes on each keystroke; keyword writes to a selection; a read of the whole tree.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `asset.dictionary` (vocabulary); `ui.panel` and `command` (search and assign) |
| Permissions | None for the pack; `document.read`, `document.edit` for the panel |
| Compute | None |
| Document API | `catalog.keywords(item)` and `catalog.set_keywords` (document-api.md §7.12); the keyword tree is a LightCraft node type with parent and synonyms (apps/lightcraft.md §3), not a family read |
| UI | `ui.panel` with a virtual `Tree` or list (ui.md §3.4) |
| Saved state, fallback | Keywords are native |

**Verdict.** Buildable with a named loss. `asset.dictionary` holds word lists, term rules and hyphenation, and
its host list does not include LightCraft (kinds.md §2.13), so a vocabulary pack loses its hierarchy, synonyms and
export flags (G-LGT-20). The panel works on LightCraft-only reads (G-LGT-04).

### 3.21 Smart Shooter plug-in (LC089), with tethering in Capture One

Sources: S39, S45 to S48.

**Anatomy.** Smart Shooter is a separate tethering program that controls cameras. Its library plugin links the two:
each shot is transferred and imported into the catalogue as it is taken. A 2020 article gives 69.95 USD for the
plugin and notes that only one tether plugin can be active at a time. The library host itself tethers Canon,
Fujifilm, Nikon and Sony cameras with live view, and one camera maker sells its own tether plugin. In Capture One
tethering is a host feature: the user changes camera settings, focuses, watches live view with a focus meter and
fires the shutter from the program, and the controls vary by camera.

**Needs.** Ingest form: a watched folder, import of each new file within seconds, a develop preset on import, the
newest photo shown. Control form: a camera connection over USB or network, a live view stream, reads and writes of
camera settings, a shutter command.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | Ingest: `hook.event` on "files arrived in an enrolled folder" (apps/lightcraft.md §2) and `job`. Control: reserved `device.script` (kinds.md §3.2) |
| Permissions | `files` (enrolled folder), `background`, `document.edit`; `devices` for control |
| Compute | None |
| Document API | The host imports; the plugin applies a preset with app op `apply_preset` |
| UI | `ui.panel` (session name, counters); `ui.status` |
| Saved state, fallback | None |

**Verdict.** Buildable with a named loss: ingest only. The enrolled folder exists only in the app plan;
permissions.md §2 words a folder grant "until you close this document" and caps an enumeration at 1,000 entries
(G-LGT-09). Camera control is out: `devices` is refused in the core and its first classes are MIDI and control
surfaces only (permissions.md §9), so there is no camera class, no live view stream and no settings channel
(G-LGT-19). Following Capture One, tethering should be a host feature.

### 3.22 Mastin Labs preset pack

Sources: S50.

**Anatomy.** Paid packs of develop presets that imitate film stocks. An installer places the presets; the user
applies a stock preset, then small adjustment presets for tone and white balance. The same presets appear in the
vendor's raw converter and sync to the mobile app. Purchase is one-time, and LUT sets are sold separately.

**Needs.** A named, foldered set of partial develop-setting bundles; one-step install and removal; no code.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `asset.preset` targeting the host develop settings (kinds.md §2.13); `asset.lut` for the LUT sets |
| Permissions | None |
| Compute | None |
| Document API | None; the host applies presets through its edit path |
| UI | Host preset browser |
| Saved state, fallback | Values are copied on apply; removing the pack changes no photo (persistence.md §9) |

**Verdict.** Buildable at L0. Merge semantics cover partial presets (persistence.md §9). No chapter says whether a
develop preset can carry a plugin stage of the same package, which a pack with its own grain stage would need
(G-LGT-17).

### 3.23 RNI All Films 5 (profile and LUT pack)

Sources: S51, S52.

**Anatomy.** A film-look pack built on profiles, not only presets. Each profile bundles a camera profile, engine
settings and a LUT; the pack has about 150 profiles and more than 180 presets. Because the look is a profile, the
user keeps every slider free and fades the look with the profile amount control. Listed at 96 USD and 192 USD for
the two editions.

**Needs.** A look asset that combines a base camera rendering, a 3D LUT and an amount; a place in the profile
browser; presets that name a profile of the same pack; per-camera matching.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `asset.lut` (LightCraft shows LUTs in its profile browser, apps/lightcraft.md §2); `asset.preset` |
| Permissions | None |
| Compute | Host LUT |
| Document API | None |
| UI | Host profile browser |
| Saved state, fallback | LUT embedded on use (kinds.md §2.13) |

**Verdict.** Buildable with a named loss: LUT looks only. Appendix A has no asset kind for a camera profile, a
lens profile or an ICC profile, so the camera-specific half of each look has no carrier, although LightCraft
imports such profiles as data today (apps/lightcraft.md §1). A preset's reference to a LUT becomes an empty named
slot (persistence.md §9); the chapter does not say that a package preset resolves it to its own pack (G-LGT-17).

### 3.24 SmartAlbums (album and print layout)

Sources: S54.

**Anatomy.** A separate album builder. The user drops a folder of exported photos, chooses an album size from a
list of print labs, and the program fills spreads from layout templates; the user swaps layouts and photos by
dragging. It watches the source files and updates the spreads when a photo is edited in the library, and it can
filter by colour labels read from metadata. Output is spreads as images or PDF for the lab.

**Needs.** The photos of a collection with ratings and labels; print-size renditions (a 24 × 12 inch spread at 300
dpi is 7,200 × 3,600 pixels); spread templates with slots; a full-window layout surface with drag and drop; live
update when a recipe changes; a saved album design; export of up to about 100 spreads; a lab size list; upload.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `ui.page` in the `workspace` slot; `asset.template` (spread layouts); `job` and `io.exporter` (spreads); `command` |
| Permissions | `document.read`, `media.read`, `document.edit` (saved design), `files` (output) |
| Compute | G for compositing through the exporter; host image encode (compute.md §9) |
| Document API | Watch on committed changes (document-api.md §4); design saved as plugin data (persistence.md §10: 64 KiB per value, 8 MiB per package per document) |
| UI | `Canvas` with images (ui.md §4.6); drag and drop (ui.md §3.8) |
| Saved state, fallback | Plugin data; the design is unreadable without the plugin |

**Verdict.** Buildable with a named loss. The album is not a catalogue object: it is plugin data that no other
tool can see, and the `catalog` family has no typed collection to carry it (G-LGT-04). Lab upload and proofing
need `network` (G-LGT-02). A design in the catalogue removes the folder watching of the original.

### 3.25 TPG LR Backup (LC045) and backup by publish folder

Sources: S55.

**Anatomy.** The inventory describes a plugin that extends the host's catalogue backup: it copies the backup, and
settings folders, to further destinations and keeps a number of generations. I could not confirm its details by
search. The host's own backup covers the catalogue file only, not the photos or previews. Users also back up and
sync by pointing a publish service at a folder that a sync client uploads.

**Needs.** A trigger at exit or on a schedule; the catalogue file and settings as bytes (1 to tens of GB); writes
to a folder that stays granted; removal of old generations; optionally the original photo files.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `hook.timer` and `job` with `batch@1`; `command` |
| Permissions | `files`, `background` |
| Compute | None |
| Document API | None gives a plugin the catalogue as bytes; the app plan asks for an exposed host backup command (apps/lightcraft.md §8) |
| UI | `ui.status`; job list |
| Saved state, fallback | Ledger in private settings |

**Verdict.** Buildable with a named loss, and only once the host exposes a backup command: the plugin can then
ask for a backup into a granted folder and record it. It cannot copy originals (`media.read` gives no original
bytes, G-LGT-08), cannot exceed 10 GiB a job (G-LGT-01), cannot delete an old generation and must be re-granted
its folder each session (G-LGT-09).

### 3.26 MIDI2LR, with Loupedeck and TourBox (control surfaces)

Sources: S40 to S44.

**Anatomy.** MIDI2LR is a free, open-source pair: a small desktop program and a library plugin. The program
listens to any MIDI controller. The user maps each knob, fader or button to a develop parameter or a command by a
learn step, and saves the map as a profile that can change with the active module. Turning a knob changes the
selected photo's setting at once, many times a second. A pickup mode stops jumps when the physical position
differs from the value. Loupedeck is a console with its own software and a native plugin; its maker's site carries
an end-of-sales notice. TourBox adds a floating on-screen panel with a tone curve and colour wheels.

**Needs.** Device events at up to hundreds a second with low delay; a relative change to any develop parameter of
the selected photos, without focus; app commands (next photo, rate, flag, paste settings); values sent back to
motor faders and lights when the selection changes; one undo step per gesture, not per tick; a saved map per mode;
a link to a vendor's companion program.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | Reserved `device.script` (kinds.md §3.2, D16); `ui.page` (mapping); `command` |
| Permissions | `devices` (MIDI and control surfaces, 1,000 events a second, queue of 256, device picked per finite session, permissions.md §9); `document.edit` |
| Compute | None |
| Document API | App op `patch_develop` with relative patches; app commands (document-api.md §8) |
| UI | Mapping table; the on-screen panel is a `ui.panel` |
| Saved state, fallback | Map in private settings |

**Verdict.** Blocked until `devices` ships. After that three things are still missing: a rule that folds a stream
of device ticks into one undo step (ui.md §5.5 covers pointer drags only), an output grant for feedback (a MIDI
input grant conveys no output), and a device choice that lasts longer than one session (G-LGT-13). Companion
software needs `local-service` (G-LGT-14). The smaller design is a host control-surface map with learn, shipped as
data.

### 3.27 The Fader (LC077)

Sources: S59.

**Anatomy.** A small utility. The user opens it from the plug-in menu, picks a develop preset and drags one
slider; the plugin applies the preset at that strength, below or above full, with the photo updating as the slider
moves. This description is from the inventory and general knowledge.

**Needs.** The numeric fields of a preset; the photo's current recipe; a write of the blended values; a live
preview while dragging; one undo step; the same for a selection.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `command` with `preview@1` (kinds.md §3.2: all hosts) |
| Permissions | `document.read`, `document.edit` |
| Compute | None |
| Document API | App ops `apply_preset` and `patch_develop`; the draft is staged while the dialog is open and commits once (document-api.md §5) |
| UI | Generated form with one slider and a preset choice |
| Saved state, fallback | Native recipe values |

**Verdict.** Buildable. One open point: the common model outline has no preset node, so reading a user preset's
fields relies on applying it in the draft and reading the result (G-LGT-04).

### 3.28 darktable Lua scripts and Capture One plugins

Sources: S60 to S62.

**Anatomy.** darktable ships a script manager and a script collection with the program since version 5.6. A
script is a text file the user turns on. Scripts add export targets, encode a video from a sequence through an
outside encoder, manage paths to outside executables, and read and write tags, ratings and metadata. They do not
add pixel modules. Capture One has two plugin types, managed in its preferences: publish to a service, and edit
with or open with another program. "Edit with" processes a variant to a file first; "open with" sends the original.

**Needs.** User-written scripts with no build step; catalogue reads and writes from a script; script-defined
export targets; starting outside programs with file arguments; a processed copy handed to another program and a
slot for its return.

**Build sheet.**

| Aspect | On our design |
|---|---|
| Entries | `command` and `hook.event` with `scripts@1`, the script as an `asset.snippet` (kinds.md §3.1, §3.2) |
| Permissions | Those of the interpreter entry: `document.read`, `document.edit` |
| Compute | K (the interpreter) |
| Document API | Whatever the interpreter entry declares |
| UI | Consent shows the script source (kinds.md §3.2) |
| Saved state, fallback | Script text |

**Verdict.** Buildable with a named loss. `scripts@1` is offered by five hosts and LightCraft is not one of them
(kinds.md §3.2); adding it is small. A script cannot register an export target, because entries are fixed in the
manifest, and it cannot start a program (G-LGT-07). Capture One's two plugin types map to G-LGT-02 and G-LGT-07.

## 4 The rest of the inventory

The 26 rows covered by teardowns are LC001, LC003, LC009, LC027 to LC029, LC032, LC045, LC077 to LC079, LC081 to
LC085 and LC087 to LC096. The other 74 rows fall into fourteen classes. "App op" verdicts depend on LightCraft's
own operations, not on the `catalog` family.

| Class | Rows | Kinds and extensions | Verdict | Gaps |
|---|---|---|---|---|
| A. Publish or export to local folder trees | LC002, LC034, LC057, LC100 | `job` + `batch@1`, `io.exporter`, `hook.event`, `ui.decorations`, `ui.panel` | Buildable with a loss: 100 files a batch, folder re-granted each session, no delete of removed files | G-LGT-01, G-LGT-05, G-LGT-09 |
| B. Export post-processing of pixels | LC008, LC030, LC031 | `raster.effect` in the export slot + `extent@1`; `io.exporter`; `job` for the multi-photo board (LC030) | Buildable; LC030 with a loss (several photos into one output runs as a CPU job) | G-LGT-10 |
| C. Rights and licence stamping on output copies | LC004, LC035 | `io.exporter` with a metadata policy; `asset.preset` | Buildable with a loss: only as its own exporter, not as a filter on others | G-LGT-05 |
| D. Export containers, codecs and testers | LC022, LC026, LC058, LC071, LC075 | `io.exporter`, `io.codec`, `command`, `asset.lut` (output of LC075) | Buildable; LC058 with a loss (cannot wrap another package's output) | G-LGT-05, G-LGT-22 |
| E. Handoff to another program | LC005, LC021, LC041, LC048, LC086, LC097 | None for launch; `transfer` to PhotoCraft for LC021, LC048, LC097 | LC005, LC041, LC086 blocked; LC021, LC048, LC097 with a loss: handoff to PhotoCraft only, at most 64 MiB decoded | G-LGT-07, G-LGT-21, G-LGT-14 |
| F. Metadata batch edit, sync and text-file exchange | LC036, LC038, LC039, LC040, LC042, LC056, LC059, LC099 | `command` + `preview@1`, `job` + `batch@1`, `ui.page` | Buildable; writes into original files stay a host action (LC039, LC099) | G-LGT-01, G-LGT-04 |
| G. Location and people tools | LC010, LC012, LC049 | `command`, `ui.panel`, `io.exporter` (tracklog) | Buildable; each personal field is its own consent line (D15) | G-LGT-18, G-LGT-04 |
| H. Search, reports, viewers and custom fields | LC007, LC011, LC013, LC018, LC020, LC024, LC025, LC037, LC043, LC044, LC050, LC051, LC054, LC055, LC061, LC063, LC066, LC069 | `ui.panel`, `ui.inspector`, `command`, `job` for whole-library scans, `element.field` (LC013, LC054, LC063) | Buildable; whole-library scans must be jobs; `element.field` is not listed for LightCraft in kinds.md §2.12 | G-LGT-01, G-LGT-04 |
| I. Collections, stacks, snapshots and protection | LC006, LC014, LC015, LC017, LC052, LC053, LC060, LC065, LC070 | `command`, `hook.event`, `hook.check` (delete veto), `ui.decorations` | Buildable, except LC065 (the catalogue holds no non-photo records) and disk deletes in LC017 (host only); LC060 needs a second catalogue open | G-LGT-04, G-LGT-22 |
| J. Develop recipe automation | LC016, LC019, LC047, LC062, LC064, LC068, LC073, LC074, LC076 | `command` + `preview@1`, `hook.event` after import, `asset.lut`, `asset.preset`, `tool.pointer` (LC064) | Buildable | G-LGT-04, G-LGT-01 |
| K. Shortcuts and menus | LC046, LC067 | `asset.keymap`, `asset.macro`, `command` | Buildable | None |
| L. Folder watch and ingest | LC023 | `hook.event` on files arrived, `job`; `files`, `background` | Buildable with a loss, as 3.21 | G-LGT-09 |
| M. Recognition and translation by model | LC033, LC072 | `job` + `batch@1` + `inference@1`, `asset.model` | LC033 blocked (translation models are outside the operator list); LC072 with a loss, as a small local classifier | G-LGT-02, G-LGT-03 |
| N. Catalogue and cache maintenance | LC080, LC098 | None; these are host features | LC080 blocked (no plugin reaches the preview cache); LC098 with a loss (a portable package, not a catalogue file) | G-LGT-07 |

The app plan counts 94 of 100 rows as buildable (apps/lightcraft.md §8). By this file's rules I count, among the 74
rows above, 50 buildable, 18 buildable with a loss and 6 blocked. The app plan also marks LC081, LC084, LC085
and LC087 buildable at L2; sections 3.8, 3.9, 3.12 and 3.15 find them blocked.

## 5 Capability matrix

| # | Need | Products | Where the design provides it, or the gap |
|---|---|---|---|
| 1 | Pixel stage inside the develop pipeline, before tone | NLP, Nik, DxO class | kinds.md §2.2 `raster.effect`; apps/lightcraft.md §4 stage points |
| 2 | Frozen per-photo analysis saved with the recipe | NLP, deflicker, watermark placement | Placement data, D32, document-api.md §5, persistence.md §2 (16 MiB each; 16,384 records per artifact: G-LGT-01) |
| 3 | Sensor mosaic or original raw bytes | Topaz, DxO, backup | `raw@1` named in kinds.md §3.2 without a contract; `media.read` gives no originals: G-LGT-08 |
| 4 | Neural inference on photos | Topaz, DxO, Excire, Aftershoot, taggers | compute.md §9 `inference@1`; limits too small for these models: G-LGT-03 |
| 5 | Several photos into one result | Photomatix, Helicon, LR/Enfuse, panorama, LC030 | `job` only, kinds.md §2.10; no host graph over several images: G-LGT-10 |
| 6 | New image added to the catalogue beside its sources | All merges, denoisers | App op `add_derivative` (apps/lightcraft.md §3); not in the `catalog` family: G-LGT-04 |
| 7 | Read and patch develop settings of many photos | LRTimelapse, Imagen, Fader, class J | App op `patch_develop`; 1,000 steps per draft (permissions.md §13): G-LGT-01, G-LGT-04 |
| 8 | Ratings | Aftershoot, LRTimelapse | document-api.md §7.12 `rating`, `set_rating` |
| 9 | Flags, colour labels, stacks, new collections, keyword tree | Aftershoot, Excire, duplicates, Keyword Master | App ops only: G-LGT-04 |
| 10 | Library reads over 50,000 or more photos | Excire, duplicates, class H | document-api.md §3 paging (512 rows a page); 4,096 calls a job: G-LGT-01 |
| 11 | Hours of unattended, resumable work | Excire, Imagen, publish, culling | `batch@1` checkpoints (kinds.md §3.2); ten minutes a job (permissions.md §13): G-LGT-01 |
| 12 | A durable data store of 100 MB or more per library | Excire, publish ledgers, Helicon | None: persistence.md §10 and permissions.md §6 caps: G-LGT-06 |
| 13 | Pixel step at export that changes size | LR/Mogrify, LC008 | `extent@1` in export-only slots, D12, kinds.md §3.2 |
| 14 | Per-photo text or values in an export step | LR/Mogrify, MarkMyPics, class C | None for Processors (kinds.md §2.1): G-LGT-11 |
| 15 | Metadata filter over any export | Metadata Wrangler, class C | None; one `io.exporter` is the whole target: G-LGT-05 |
| 16 | Destination separate from format, with remote ids and sync state | SmugMug, Pixieset, Flickr, Collection Publisher | None: G-LGT-05 |
| 17 | Event after export with the written files | LC006, LC058, uploads | `hook.event` after export (apps/lightcraft.md §2); payload not specified: G-LGT-22 |
| 18 | Thousands of output files to one granted root, kept across sessions | Publish, mirrors, sequences, backup | permissions.md §6 (100 files a batch) and §2 (grant until the document closes): G-LGT-01, G-LGT-09 |
| 19 | HTTPS to a vendor or photo site, with bulk upload | SmugMug, Imagen, taggers, DxO modules, geocoding | Refused; broker limits in permissions.md §9: G-LGT-02 |
| 20 | Accounts and sign-in | SmugMug, Imagen, Topaz | Host account sheet with OAuth and PKCE, permissions.md §9, when `network` ships |
| 21 | Licence keys, trials, metering | Every paid product | None; kinds.md §7 excludes licence keys: G-LGT-16 |
| 22 | Start another program with a file and take the result back | Topaz, DxO, Nik, Helicon, Photomatix, class E | Refused (kinds.md §7; apps/lightcraft.md §3): G-LGT-07 |
| 23 | Talk to a companion program on the same machine | Excire panel, Loupedeck, TourBox, local model servers, Imagen | `local-service` refused, permissions.md §9: G-LGT-14 |
| 24 | Full image handoff to a sibling app | LC021, LC048, LC097 | `transfer`, one value of at most 64 MiB decoded (permissions.md §2): G-LGT-21 |
| 25 | Location, faces and contacts, read | Geoencoding, People Support, Excire | D15; apps/lightcraft.md §3 sensitive scope |
| 26 | Location and face data, written or derived from pixels | Geoencoding, Aftershoot, Excire | Not covered by D15: G-LGT-18 |
| 27 | MIDI and control-surface input and feedback | MIDI2LR, Loupedeck, TourBox | `devices` and `device.script` after the core, permissions.md §9: G-LGT-13 |
| 28 | Camera control and live view | Smart Shooter, Capture One tethering | None: G-LGT-19 |
| 29 | Watched folder with import | Smart Shooter ingest, LC023 | App plan event (apps/lightcraft.md §2); grant rules: G-LGT-09 |
| 30 | Preset packs | Mastin, RNI | kinds.md §2.13 `asset.preset`, persistence.md §9 |
| 31 | LUT looks | RNI, LC073 | kinds.md §2.13 `asset.lut` |
| 32 | Camera, lens and ICC profile packs | RNI, DxO modules | None: G-LGT-17 |
| 33 | Hierarchical keyword vocabulary | Controlled Vocabulary, Keyword Master | `asset.dictionary` is flat and not listed for LightCraft: G-LGT-20 |
| 34 | Docked panel with paged thumbnails | Excire, Keyword Master, class H | ui.md §3.4 `TileGrid`, `Tree`, `Table` |
| 35 | Full-window workspace | Nik, Aftershoot, SmartAlbums, LRTimelapse | `workspace` slot, D35, ui.md §6.2 (after the shared frame exists) |
| 36 | A library photo at chosen zoom inside a plugin page; on-photo control points | Aftershoot, Nik, Helicon | None for library photos; `interact@1` not offered: G-LGT-15 |
| 37 | Statistics of developed previews over a set | LRTimelapse, NLP roll analysis, culling | One read per photo only: G-LGT-12 |
| 38 | Live preview of a command before commit | Fader, class F, class J | `preview@1`, kinds.md §3.2 |
| 39 | Badges on thumbnails | Publish state, PhotoSafe, culling | `ui.decorations`, D33, ui.md §6.2 (app plan lists `ui.overlay` instead) |
| 40 | User scripts | darktable scripts | `scripts@1`, kinds.md §3.2; not offered by LightCraft |
| 41 | Video encode of a sequence | LRTimelapse, LC071 | compute.md §9 host encode service |
| 42 | Veto of a delete | PhotoSafe | `hook.check`, D19; apps/lightcraft.md §7 item L13 |

## 6 Ranked gaps

Ranked by the number and weight of products blocked. Size: S small, M medium, L large.

| Id | Gap | What breaks | Smallest change | Chapter | Size | Owner decision |
|---|---|---|---|---|---|---|
| G-LGT-01 | Budgets are sized for one document, not a library: ten minutes and 4,096 host calls a job, 1,000 steps a draft, 100 files and 10 GiB an output batch, 1,000 entries a folder listing, 16,384 placement records an artifact | Excire, Photomatix batch, Helicon, LRTimelapse, Aftershoot, Collection Publisher, Topaz, classes A, F, H, J; any plugin stage on more than 16,384 photos | A "library job" class under `batch@1`: budgets per item, not per job; no elapsed cap while checkpoints advance; chunked transactions that undo as one entry; output batches counted per granted root; placement record cap per photo, not per catalogue | permissions.md §13, §6; persistence.md §2; document-api.md §5 | M | No |
| G-LGT-02 | `network` is refused, and the broker as written cannot upload a photo: 256 KiB a request, a reviewed action per request, 10 a minute, connectors written by the host | SmugMug, Pixieset, Flickr, Imagen, LrGeniusAI, DxO modules, geocoding, lab upload, LC027, LC072 | A transfer operation on the broker: host-streamed upload and download of staged files to a pinned connector under one reviewed batch; connector descriptors shipped in the package and shown at consent | permissions.md §9 | L | Yes |
| G-LGT-03 | Inference is capped at 128 MiB of weights, eleven operator types and 8 billion multiply-adds a call; the native helper has no GPU and no thread pool | Topaz, DxO, Excire, LrGeniusAI local, LC072 | Raise the operator set to cover attention models; budget inference per megapixel with host tiling, outside the job's call count; allow large models as host-fetched content by digest | compute.md §9; native.md §6 | L | Yes |
| G-LGT-04 | The `catalog` family has five reads and four edits. Recipes, metadata fields, flags, labels, stacks, collection creation, derivatives, the keyword tree and import are LightCraft app ops | Every catalogue plugin is LightCraft-only; LRTimelapse, Aftershoot, Excire, Imagen, duplicates, Keyword Master, classes F to J | Grow the family: `fields`, `set_fields`, `flag`, `label`, `stack`, `create_collection`, `add_derivative`, `keyword_tree`, `recipe` and `patch_recipe` as an opaque typed patch | document-api.md §7.12 | M | No |
| G-LGT-05 | Export is one `io.exporter` that owns both format and destination. No filter step, no destination kind, no host record of what was published and whether it is stale | Metadata Wrangler, LR/Mogrify with other targets, SmugMug, Collection Publisher, classes A, C, D | Split the offer: `io.exporter` gains a destination role that receives finished files; a host-applied metadata policy supplied by a typed hook reply (D19); a host publish ledger (item, rendition digest, remote id, state) readable by the destination | kinds.md §2.6; persistence.md §6; document-api.md §7.12 | M | No |
| G-LGT-06 | No durable plugin store above 32 MiB; data maps are per package digest, so an update starts empty unless the user approves a conversion | Excire index, publish ledgers, Helicon frames, culling groups | A per-library plugin store with a quota the user sees (start at 1 GiB), keyed by package id and not by digest, with a declared schema version | permissions.md §6; persistence.md §10 | M | No |
| G-LGT-07 | Starting another program is not a kind and `photo.editExternal` is refused | Topaz, DxO, Nik, Helicon, Photomatix as sold; class E; Capture One style plugins | A code-free handoff descriptor (an asset): program identity, input format, return rule. The host renders, launches after consent, watches the return file and adds it with `add_derivative` | kinds.md §7, §2.13; apps/lightcraft.md §3 | M | Yes |
| G-LGT-08 | No route to original file bytes or mosaic data for a selected photo; `raw@1` has no layout and LightCraft's first point is already demosaiced | DxO, Topaz raw route, backup of originals | Define `raw@1` in compute.md (planes, pattern, black and white levels, colour matrices) and a pre-demosaic stage point, or remove the mosaic claim; a per-item original read scope under `media.read` | compute.md §2; kinds.md §3.2; apps/lightcraft.md §4 | L | No |
| G-LGT-09 | Folder grants end when the document closes, list at most 1,000 entries, and cannot replace or remove a file the plugin itself wrote | Collection Publisher, classes A and L, tether ingest, backup | An enrolled output root: a grant stored with the catalogue, limited to files the host recorded for that plugin, with replace and remove on those files only | permissions.md §2, §6 | M | No |
| G-LGT-10 | A job cannot run a host graph or shader over several large images; merges run as Wasm on the CPU in 256 MiB | Photomatix, Helicon, LR/Enfuse, panorama, LC030 | Let a `job` submit a plan whose inputs are a declared set of items, tiled by the host; or define `temporal@1` for LightCraft as "other members of a stack or sequence" | compute.md §3; kinds.md §2.10, §3.2 | M | No |
| G-LGT-11 | An export-slot Processor cannot see the photo's fields or plugin values | LR/Mogrify captions, MarkMyPics, class C | An extension that binds named item fields to parameters at plan time, declared in the manifest and shown at consent, with D15 classes | kinds.md §2.1, §3.2 | S | No |
| G-LGT-12 | No batch statistic of developed previews | LRTimelapse deflicker, NLP roll analysis, culling | A host service: mean, histogram and percentiles of a region for a list of items at preview size, one call | compute.md §9; document-api.md §10 | S | No |
| G-LGT-13 | Control surfaces: refused now; later no tick-to-undo rule, no output grant for feedback, device chosen each session, no way to address "this develop parameter of the selection" | MIDI2LR, Loupedeck, TourBox | A host control-surface map with learn, shipped and shared as data; `device.script` only for devices with displays | permissions.md §9; ui.md §5.5; kinds.md §3.2 | M | No |
| G-LGT-14 | `local-service` is refused | Excire panel, Loupedeck and TourBox software, local model servers, Imagen and Aftershoot as companion programs, LC086 | Ship loopback pairing with the first network phase; keep the paired-peer rule | permissions.md §9 | M | Yes |
| G-LGT-15 | No host widget shows a library photo at a chosen zoom and region in a plugin page; `interact@1` is not offered by LightCraft | Aftershoot review, Nik control points, Excire, Helicon retouch | Extend `Preview` to take an item reference; offer `interact@1` in the loupe | kinds.md §3.2; ui.md §3.5 | S | No |
| G-LGT-16 | No licence, trial or metering mechanism | Every paid product in this file | A host-verified entitlement: a signed licence file the user installs, checked by the host, exposed to the entry as a boolean and an expiry | permissions.md §10; kinds.md §7 | M | Yes |
| G-LGT-17 | No asset kind for camera, lens or ICC profiles; unclear whether a preset can carry a plugin stage or resolve a LUT of its own package | RNI, DxO optics modules, preset packs with stages | Add `asset.profile` to Appendix A, or widen `asset.lut` to "colour profile" with a typed subtype; state package-internal reference rules in persistence.md §9 | 00-spine.md Appendix A; kinds.md §2.13; persistence.md §9 | S | No |
| G-LGT-18 | D15 covers reads of host personal fields. Writes of location and faces, and face data a plugin derives from pixels, have no consent line | Geoencoding, Aftershoot, Excire, LC012 | Extend D15 to writes; a declared "derives biometric data" flag on entries that use `media.read` with `inference@1` | decisions.md D15; permissions.md §2, §12 | S | Yes |
| G-LGT-19 | No camera device class | Smart Shooter control, Capture One style tethering | Keep tethering in the host; give plugins the ingest event only | permissions.md §9 | L | Yes |
| G-LGT-20 | `asset.dictionary` is a flat word list and its host list omits LightCraft | Controlled Vocabulary, Keyword Master, LC070 | A keyword-vocabulary profile: parent, synonyms, export flag, language; add LightCraft to the host list | kinds.md §2.13 | S | No |
| G-LGT-21 | `transfer` carries one value of at most 64 MiB decoded, about 4 megapixels of 32-bit float RGBA | LC021, LC048, LC097 | Transfer by staged file reference between Craft apps | permissions.md §2; document-api.md §11 | S | No |
| G-LGT-22 | The after-export event has no stated payload | LC006, LC058, upload follow-ups | Specify it: item, rendition digest, read handle to the written file, receipt id | kinds.md §2.11; apps/lightcraft.md §2 | S | No |

### 6.1 Contradictions found in the design

| # | Where | What disagrees |
|---|---|---|
| 1 | kinds.md §3.2 `raw@1`; apps/lightcraft.md §4; compute.md | `raw@1` promises mosaic planes and names LightCraft as a host. The app plan never mentions `raw@1`; its input point delivers `rgba32f` scene-linear Rec.2020. compute.md has no layout for mosaic data |
| 2 | kinds.md §3.2 `temporal@1` | Listed as offered by LightCraft, which has no time axis. The app plan does not mention it |
| 3 | apps/lightcraft.md §2 `ui.overlay` row; D33; ui.md §6.2 | The app plan puts grid and filmstrip badges under `ui.overlay` and does not host `ui.decorations`; D33 and the slot table (B ✓) say badges are `ui.decorations` |
| 4 | apps/lightcraft.md §8 LC096; ui.md §5.3; kinds.md §3.2 `interact@1` | Control points are given to a `ui.overlay`, which takes no input; `interact@1` is not offered by LightCraft |
| 5 | apps/lightcraft.md §2; kinds.md §2.12, §2.13 | The app plan hosts `element.field` and `asset.dictionary`; the host lists of both kinds omit LightCraft |
| 6 | apps/lightcraft.md §2 "Not hosted"; kinds.md §2.6 `asset.source` | kinds.md says every app except PhotoCraft hosts `asset.source`; the app plan does not host it |
| 7 | apps/lightcraft.md §8 LC084; permissions.md §2 `media.read` | The row asks for `media.read` "originals"; that permission gives decoded media, not original bytes |
| 8 | apps/lightcraft.md §8 LC021, LC048, LC097; permissions.md §2 `transfer` | Full-resolution handoff to PhotoCraft against a 64 MiB decoded cap |
| 9 | apps/lightcraft.md §2 `hook.event` row; permissions.md §2 `files` | "Files arrived in an enrolled folder" needs a grant that outlives the session; the only folder grant ends when the document closes |
| 10 | apps/lightcraft.md §8 outcome table | LC081, LC084, LC085 and LC087 are counted buildable at L2 with no check against the inference, job and storage limits |
| 11 | kinds.md §2.1 Shader row; D39 | The row still gives the core profile as "fragment and compute passes" (D34); D39 makes the core fragment only |
| 12 | apps/lightcraft.md spine change requests 2 and 3 | Both are already settled (D16 and D15); the requests are stale |
| 13 | permissions.md §6; persistence.md §10; engine.md §6.2 | Settings and data maps are keyed by package digest and entry, while all session entries of a package share one state. Whether data survives an update, and which entry owns shared data, is not stated |
| 14 | D15; permissions.md §2 | D15 speaks of reads only. Writes of location and faces, and face data derived through `media.read`, have no rule |

## 7 Author experience

**Topaz Photo AI class (AI denoise).** There is no way to ship this. The author's model does not load: wrong
operators, and very likely over the weight cap. The fallback, a native helper, runs without a GPU, so a photo
that takes seconds in the real product takes minutes. The author cannot get the raw data the model was trained on,
cannot launch their existing program, and cannot check a licence. Every one of those is a "no" in a different
chapter, and no chapter says what a model-heavy vendor should do instead. An honest author stops after reading
compute.md §9.

**Excire Search class (library index).** The first hour goes well: `job`, `batch@1`, `inference@1`, a panel with
paged tiles. Then the author adds up the budgets. The index needs fifty separate job admissions for a normal
library, and the user sees fifty jobs. The vectors have nowhere to live; the largest store is an evictable cache
smaller than the index. An update of the plugin changes the package digest and the data map starts empty. The
text encoder cannot be expressed. The author ends with a demo that searches 2,000 photos by colour.

**SmugMug class (publish service).** The local half is pleasant: an exporter, a job, badges. Everything that
makes it a publish service is missing. The author must invent the ledger of remote ids, the modified state and
the collection mirror, store them in an 8 MiB settings entry, and keep them correct when the user edits a photo,
with a hook that has 50 ms. The network half does not exist, and when it does the author cannot write the
connector: the host must. Each upload wants a review. Nobody would publish a wedding this way.

**LRTimelapse class (sequence ramping).** This is the best case and it still hurts. The sidecar round trips
disappear and the author can patch recipes directly. But the author needs every develop field as a number, and
the only route is LightCraft's own op with a patch format that no chapter prints. A 3,000-frame sequence breaks
into several undo steps. Deflicker needs a preview statistic per frame, and reading 3,000 previews three times is
over the call budget, so the author splits one logical action into six jobs and writes their own resume logic on
top of `batch@1`.

**Nik Collection class (filter suite with local adjustments).** Filters as stages are easy and better than the
original. The suite's signature feature is not: control points on the photo. The app plan says `ui.overlay`, the
UI chapter says an overlay takes no input, the kinds chapter says `interact@1` is not offered here. The author
finds the working route, a separate tool that edits the stage's placement data, only by reading three chapters
against each other. The full-window editor waits on a shared frame that is on a work list.

## 8 What we should build first to prove this ecosystem

1. **Film negative converter.** A stage at the input point, a roll-analysis job, analysis frozen in placement
   data, a preset pack. It proves "edits are recipes", D32, the missing-stage rule and G-LGT-12 on a real product.
2. **Export frame, caption and metadata policy.** One package with a border and caption stage in the export slot
   and a policy that strips location. It forces the export chain (G-LGT-05) and per-photo fields (G-LGT-11) to
   exist, and it must work with a second package's exporter.
3. **Folder publisher for 2,000 photos.** Collections mirrored to a granted root with a ledger, modified state,
   badges and removal. It is every publish service without the network, and it settles G-LGT-01, G-LGT-06 and
   G-LGT-09 before `network` adds its own problems.
4. **Culling assistant.** A small convolutional model over 3,000 photos, groups, ratings and flags, a review page.
   It proves `inference@1` inside its limits, library-sized batches, the `catalog` family edits (G-LGT-04) and
   the photo viewer widget (G-LGT-15).
5. **Timelapse ramp and deflicker.** Keyframes by rating, recipe interpolation over 1,500 frames, a preview
   statistic, a video file. It proves recipe patches at scale as one undo step and the host statistics service.

A preset and LUT pack is already the app plan's L0 proof and needs no code, so it is not on this list.

## 9 Sources

"Read" means the page text returned by web search on that date; I did not open the pages in a browser. Rows marked
"inventory" are URLs from `lightcraft.tsv` that I did not read again; facts tied only to them are in section 10.

| Id | Subject | URL | Read |
|---|---|---|---|
| S01 | Plugin list | https://expertphotography.com/lightroom-plugins | 12 December 2026 |
| S02 | Plugin list | https://petapixel.com/best-plugins-photoshop-lightroom/ | 12 December 2026 |
| S03 | Plugin list | https://shotkit.com/best-lightroom-plugins/ | 12 December 2026 |
| S04 | Plugin list (vendor) | https://www.aiarty.com/edit-photo/best-lightroom-plugins.htm | 12 December 2026 |
| S05 | Plugin list (vendor) | https://blog.skylum.com/the-best-lightroom-plugins-to-use/ | 12 December 2026 |
| S06 | Plugin list (vendor) | https://imagen-ai.com/valuable-tips/best-lightroom-plugins | 12 December 2026 |
| S07 | Host plug-in help | https://helpx.adobe.com/lightroom-classic/plug-ins.html | 12 December 2026 |
| S08 | Negative Lab Pro | https://natephotographic.gumroad.com/l/negative-lab | 12 December 2026 |
| S08 | Negative Lab Pro | https://natephotographic.gumroad.com/l/nlp3-upgrade | 12 December 2026 |
| S08 | Negative Lab Pro | https://casualphotophile.com/2020/05/20/negative-lab-pro-review-interview/ | 12 December 2026 |
| S08 | Negative Lab Pro | https://www.shopmoment.com/reviews/5-lightroom-editing-tips-after-scanning-using-negative-lab-pro | 12 December 2026 |
| S08 | Negative Lab Pro | https://icarusonice.neocities.org/blog/blog_20250922_nlp.html | 12 December 2026 |
| S08 | Negative Lab Pro | https://www.fredmiranda.com/forum/topic/1833105/ | 12 December 2026 |
| S08 | Negative Lab Pro | https://www.negativelabpro.com/guide/ | inventory |
| S09 | LR/Mogrify 2 | https://photographers-toolbox.com/products/lrmogrify2.php | 12 December 2026 |
| S09 | LR/Mogrify 2 | https://www.lightroomqueen.com/watermarking-with-lightroom-and-lr2mogrify/ | 12 December 2026 |
| S09 | LR/Mogrify 2 | https://fstoppers.com/education/how-quickly-add-borders-when-exporting-photos-lightroom-without-using-print-537952 | 12 December 2026 |
| S10 | LR/Mogrify 2 failures | https://community.adobe.com/t5/lightroom-classic-discussions/mogrify/m-p/14388405 | 12 December 2026 |
| S10 | LR/Mogrify 2 failures | https://community.adobe.com/t5/lightroom-classic-discussions/lrmogrify2-and-catalina-os/m-p/10742442 | 12 December 2026 |
| S11 | Topaz Photo AI | https://docs.topazlabs.com/topaz-photo/plugins/lightroom-classic | 12 December 2026 |
| S11 | Topaz Photo AI | https://support.topazlabs.com/article/134-the-recommended-raw-workflow-in-lightroom-classic | 12 December 2026 |
| S11 | Topaz Photo AI | https://community.topazlabs.com/t/education-raw-workflow-from-lightroom-classic-to-photo-ai/90438 | 12 December 2026 |
| S11 | Topaz Photo AI | https://www.aiarty.com/ai-image-enhancer/how-to-add-topaz-to-lightroom.htm | 12 December 2026 |
| S12 | DxO PureRAW | https://userguides.dxo.com/pureraw/settings/ | 12 December 2026 |
| S12 | DxO PureRAW | https://www.digitalcameraworld.com/photography/photo-editing/dxo-pureraw-5-review | 12 December 2026 |
| S12 | DxO PureRAW | https://support.dxo.com/hc/en-us/articles/4432757357073-DeepPRIME-DeepPRIME-XD-and-DeepPRIME-XD2-hardware-acceleration | 12 December 2026 |
| S12 | DxO PureRAW | https://www.dxo.com/learn | 12 December 2026 |
| S12 | DxO PureRAW | https://userguides.dxo.com/en/pureraw/workflow-as-a-lightroom-classic-plug-in | inventory |
| S13 | Excire Search | https://petapixel.com/2026/01/11/excire-search-2026-lets-me-focus-on-the-photos-i-care-about-the-most/ | 12 December 2026 |
| S13 | Excire Search | https://petapixel.com/2025/09/17/ai-powered-excire-search-2026-aims-to-redefine-lightroom-workflows | 12 December 2026 |
| S13 | Excire Search | https://digitalcameraworld.com/photography/photo-editing/excire-search-2026-review-ai-powered-image-searching-in-lightroom-classic | 12 December 2026 |
| S13 | Excire Search | https://www.slrlounge.com/excire-plugin-for-lightroom-an-ai-plug-in-to-help-you-search-save-time-in-lightroom/ | 12 December 2026 |
| S13 | Excire Search | https://www.diyphotography.net/?p=315006 | 12 December 2026 |
| S13 | Excire Search | https://petapixel.com/2024/01/19/excire-software-adds-ai-text-search-to-adobe-lightroom-classic | 12 December 2026 |
| S14 | Nik Collection | https://www.dxo.com/news/introducing-nik-collection-8/ | 12 December 2026 |
| S14 | Nik Collection | https://petapixel.com/2025/11/05/nik-collection-8-the-ultimate-beginners-guide-to-color-efex | 12 December 2026 |
| S14 | Nik Collection | https://keithwee.com/2025/05/30/dxo-nik-collection-8-maximising-creative-potential-with-lightroom-classic/ | 12 December 2026 |
| S14 | Nik Collection | https://heise.de/-10369917 | 12 December 2026 |
| S14 | Nik Collection | https://userguides.dxo.com/en/nikcollection/workflow | inventory |
| S15 | Helicon Focus | https://www.heliconsoft.com/focus/help9/english/HeliconFocus.pdf | 12 December 2026 |
| S15 | Helicon Focus | https://forum.heliconsoft.com/viewtopic.php?p=20160 | 12 December 2026 |
| S15 | Helicon Focus | https://community.adobe.com/t5/lightroom-classic-discussions/lrc-export-to-helicon-focus-plugin-fails/m-p/13276065 | 12 December 2026 |
| S16 | Photomatix | https://hdrsoft.com/download/lrplugin.html | 12 December 2026 |
| S16 | Photomatix | https://www.softpedia.com/progChangelog/Photomatix-Pro-Changelog-40294.html | 12 December 2026 |
| S16 | Photomatix batch | https://www.hdrsoft.com/download/hdr-batch-lightroom-plugin.html | inventory |
| S17 | Aurora HDR and its successor | https://photofocus.com/software/skylum/a-first-look-at-luminar-neos-new-hdr-merge-extension/ | 12 December 2026 |
| S17 | Aurora HDR and its successor | https://lifeafterphotoshop.com/how-to-use-aurora-hdr-as-a-plug-in-from-lightroom/ | 12 December 2026 |
| S18 | LRTimelapse | https://lrtimelapse.com/ | 12 December 2026 |
| S18 | LRTimelapse | https://lrtimelapse.com/?p=23609 | 12 December 2026 |
| S18 | LRTimelapse | https://forum.lrtimelapse.com/printthread.php?tid=14930 | 12 December 2026 |
| S18 | LRTimelapse | https://www.softpedia.com/progChangelog/LRTimelapse-Changelog-235565.html | 12 December 2026 |
| S18 | LRTimelapse | https://lrtimelapse.com/workflow/visual-workflow/ | inventory |
| S19 | LR/Enfuse | https://www.photographers-toolbox.com/products/lrenfuse.php | inventory |
| S20 | Aftershoot | https://support.aftershoot.com/en/articles/6673181-how-to-cull-and-edit-using-aftershoot | 12 December 2026 |
| S20 | Aftershoot | https://shotkit.com/aftershoot-review/ | 12 December 2026 |
| S20 | Aftershoot | https://petapixel.com/2023/03/10/culling-software-aftershoot-rebrands-and-introduces-ai-editing-tools/ | 12 December 2026 |
| S20 | Aftershoot | https://fstoppers.com/artificial-intelligence/ai-editing-lightroom-and-capture-one-aftershoot-revolution-638677 | 12 December 2026 |
| S20 | Aftershoot | https://photofocus.com/software/how-to-cull-faster-with-aftershoot/ | 12 December 2026 |
| S21 | Host assisted culling | https://www.adobe.com/lu_en/learn/lightroom-cc/web/ai-assisted-culling-lightroom | 12 December 2026 |
| S22 | What the host lets plugins do | https://developer.adobe.com/lightroom-classic/ | 12 December 2026 |
| S22 | What the host lets plugins do | https://blog.developer.adobe.com/en/publish/2022/07/lightroom-classic-plugin-support-for-the-adobe-exchange-for-creative-cloud | 12 December 2026 |
| S23 | Imagen | https://support.imagen-ai.com/hc/en-us/articles/4544978323857 | 12 December 2026 |
| S23 | Imagen | https://imagen-ai.com/valuable-tips/adobe-lightroom-classic/ | 12 December 2026 |
| S23 | Imagen | https://imagen-ai.com/valuable-tips/ai-photo-editing-for-lightroom-users-guide-2026/ | 12 December 2026 |
| S24 | Imagen review | https://fstoppers.com/post-production/heres-why-need-invest-ai-photo-editing-software-605431 | 12 December 2026 |
| S25 | Metadata Wrangler | https://regex.info/blog/lightroom-goodies/metadata-wrangler | 12 December 2026 |
| S26 | Geoencoding Support | https://regex.info/blog/lightroom-goodies/gps | 12 December 2026 |
| S27 | Friedl registration | https://regex.info/blog/lightroom-goodies/register | 12 December 2026 |
| S27 | Friedl registration | https://regex.info/blog/lightroom-goodies/faq | 12 December 2026 |
| S28 | SmugMug official plugin | https://www.smugmughelp.com/hc/en-us/articles/18212816221332-Upload-from-Lightroom | 12 December 2026 |
| S29 | SmugMug publish (Friedl) | https://regex.info/blog/lightroom-goodies/smugmug | 12 December 2026 |
| S29 | SmugMug publish (Friedl) | https://regex.info/blog/lightroom-goodies/smugmug/publish | 12 December 2026 |
| S29 | SmugMug sync reports | https://community.adobe.com/t5/lightroom-classic-discussions/sync-lightroom-with-smugmug/m-p/8734770 | 12 December 2026 |
| S30 | Flickr publish (Friedl) | https://regex.info/blog/lightroom-goodies/flickr | 12 December 2026 |
| S30 | Flickr publish (Friedl) | https://regex.info/blog/lightroom-goodies/flickr/publish | 12 December 2026 |
| S30 | Publish services | https://www.diyphotography.net/lightroom-publish-services-the-hidden-gem-that-everyone-needs/ | 12 December 2026 |
| S31 | Pixieset plugin | https://help.pixieset.com/hc/en-us/articles/115003009832 | 12 December 2026 |
| S31 | Pixieset plugin | https://help.pixieset.com/hc/en-us/articles/115003504512 | 12 December 2026 |
| S32 | PhotoShelter plugin | https://support.photoshelter.com/hc/en-us/articles/203373590-PhotoShelter-s-Adobe-Lightroom-Plug-in | 12 December 2026 |
| S33 | Immich publisher | https://github.com/midzelis/mi.Immich.Publisher | 12 December 2026 |
| S34 | Collection Publisher | https://regex.info/blog/lightroom-goodies/collection-publisher | 12 December 2026 |
| S35 | Teekesselchen | https://github.com/fuxs/teekesselchen | 12 December 2026 |
| S35 | Duplicate tools | https://www.lightroomqueen.com/clean-duplicate-photos/ | 12 December 2026 |
| S35 | Duplicate tools | https://havecamerawilltravel.com/lightroom/find-duplicate-photos/ | 12 December 2026 |
| S36 | Host duplicate detection | https://helpx.adobe.com/lightroom-classic/desktop/organize-photos-in-lightroom-classic/find-and-manage-duplicate-photos.html | 12 December 2026 |
| S37 | LrGeniusAI | https://github.com/LrGenius/LrGeniusAI | 12 December 2026 |
| S37 | LrGeniusAI | https://lrgeniusai.gumroad.com/l/plugin | 12 December 2026 |
| S38 | AI Image Tagger | https://obelix74.github.io/lr-ai-image-tagger-docs | 12 December 2026 |
| S38 | AI keywording thread | https://community.adobe.com/t5/lightroom-classic-discussions/automatic-ai-based-keyword-tagging/td-p/14886642 | 12 December 2026 |
| S39 | Smart Shooter plugin | https://exchange.adobe.com/creativecloud.details.104580.smart-shooter-4-tethering-plug-in-mac.html | 12 December 2026 |
| S39 | Smart Shooter plugin | https://petapixel.com/2020/10/07/new-lightroom-plug-in-allows-for-tethered-capture-with-sony-cameras | 12 December 2026 |
| S39 | Smart Shooter plugin | https://ssdocs.tethertools.com/lightroom_plug-in.html | inventory |
| S40 | MIDI2LR | https://github.com/rsjaffe/MIDI2LR/releases/tag/v2.3.0.1 | 12 December 2026 |
| S41 | MIDI2LR | https://petapixel.com/2015/08/12/midi2lr-an-open-source-app-that-lets-you-use-any-midi-controller-in-lightroom | 12 December 2026 |
| S41 | MIDI2LR | https://www.softpedia.com/progChangelog/MIDI2LR-Changelog-251450.html | 12 December 2026 |
| S41 | MIDI2LR | https://groups.google.com/group/midi2lr | 12 December 2026 |
| S42 | Loupedeck | https://loupedeck.com/loupedeck-for-adobe-photoshop-lightroom-classic/ | 12 December 2026 |
| S42 | Loupedeck | https://support.loupedeck.com/lightroom-classic-default-profile | 12 December 2026 |
| S43 | TourBox | https://www.tourboxtech.com/photo-editing/tourbox-for-lightroom-classic/ | 12 December 2026 |
| S44 | TourBox Dynamic Panel | https://petapixel.com/2026/06/19/tourbox-dynamic-panel-v2-enables-robust-full-screen-photo-editing-in-lightroom/ | 12 December 2026 |
| S45 | Host tethering | https://helpx.adobe.com/lightroom-classic/desktop/import-photos/import-photos-tethered-camera.html | 12 December 2026 |
| S46 | Fujifilm tether plugin | https://fujifilm-x.com/en-gb/products/software/adobe-photoshop-lightroom-tether-plugin | 12 December 2026 |
| S47 | Capture One tethering | https://support.captureone.com/hc/en-us/articles/360002777437-CONNECTING-CAMERA-AND-ADJUSTING-CAMERA-SETTINGS | 12 December 2026 |
| S48 | Capture One tethering | https://support.captureone.com/hc/en-us/sections/360000673137-Tethering-Live-View-and-Camera-Support | 12 December 2026 |
| S48 | Capture One tethering | https://www.captureone.com/blog/shooting-tethered-with-capture-one-pro | 12 December 2026 |
| S49 | Host keywords | https://helpx.adobe.com/lightroom-classic/desktop/organize-photos-in-lightroom-classic/keywords.html | 12 December 2026 |
| S49 | Keyword lists | https://photography.tutsplus.com/tutorials/implementing-a-controlled-vocabulary-in-adobe-lightroom--cms-23751 | 12 December 2026 |
| S49 | Keyword import failure | https://community.adobe.com/t5/lightroom-classic-discussions/keyword-import-format/m-p/14052425 | 12 December 2026 |
| S50 | Mastin Labs | https://mastinlabs.com/ | 12 December 2026 |
| S50 | Mastin Labs | https://support.mastinlabs.com/search | 12 December 2026 |
| S51 | RNI All Films 5 | https://reallyniceimages.com/products/rni-all-films-5-pro-for-adobe-lightroom | 12 December 2026 |
| S51 | RNI All Films 5 | https://reallyniceimages.com/faq.html | 12 December 2026 |
| S52 | RNI review | https://fstoppers.com/lightroom/fstoppers-reviews-rnis-all-films-5-preset-pack-adobe-lightroom-and-acr-473152 | 12 December 2026 |
| S53 | Keyword Master | https://www.photographers-toolbox.com/products/keywordmaster.php | inventory |
| S54 | SmartAlbums | https://pixellu.com/smartalbums/ | 12 December 2026 |
| S54 | SmartAlbums | https://help.pixellu.com/article/800-smartalbums-image-editing-features | 12 December 2026 |
| S54 | SmartAlbums | https://help.pixellu.com/article/848-lightroom-bridge-labels-issue | 12 December 2026 |
| S55 | Host catalogue backup | https://helpx.adobe.com/lightroom-classic/desktop/manage-catalogs-and-files/back-catalog.html | 12 December 2026 |
| S55 | Sync by publish | https://www.softpedia.com/progChangelog/Dropbox-for-Lightroom-Changelog-221270.html | 12 December 2026 |
| S55 | Sync by publish | https://lightroomkillertips.com/do-you-use-publish-services/ | 12 December 2026 |
| S55 | TPG LR Backup | https://www.photographers-toolbox.com/products/mdawson/tpglrbackup/ | inventory |
| S56 | MarkMyPics | https://alternativeto.net/software/markmypics/about/ | 12 December 2026 |
| S57 | Host watermark | https://helpx.adobe.com/lightroom-classic/desktop/workspace/using-watermark-editor.html | 12 December 2026 |
| S57 | Host watermark limit | https://community.adobe.com/t5/lightroom-classic-ideas/p-allow-for-multiple-watermarks-per-image/m-p/10353492 | 12 December 2026 |
| S58 | Controlled Vocabulary | https://controlledvocabulary.com/help/cvkc-lightroom.html | 12 December 2026 |
| S59 | The Fader | https://www.capturemonkey.com/thefader/ | inventory |
| S60 | Capture One plugins | https://support.captureone.com/hc/en-us/articles/360002638138 | 12 December 2026 |
| S61 | darktable scripts | https://docs.darktable.org/lua/stable/lua.scripts.manual/scripts/overview/ | 12 December 2026 |
| S62 | darktable scripts | https://docs.darktable.org/usermanual/5.6/en/lua/darktables-scripts/ | 12 December 2026 |

## 10 Unverified

Product facts I could not confirm:

- Topaz Photo AI: model sizes, GPU requirements, how licences are checked and how models are fetched. Search found
  none of these. The weight-cap remark in section 7 is a guess.
- DxO PureRAW: the minimum GPU. That optics modules are fetched per camera and lens is from general knowledge.
- Negative Lab Pro: the price of version 3; 99 USD is from an older page. That analysis is saved in the photo's
  metadata rests on one blog post.
- MarkMyPics: every detail comes from one third-party directory; I found no vendor page.
- LR/Enfuse, The Fader, Keyword Master and TPG LR Backup: described from the inventory and general knowledge; their
  pages were not read today, and search did not confirm TPG LR Backup at all.
- Collection Publisher: that it removes files for photos taken out of a collection is from general knowledge of
  publish services, not from a page read today.
- Geoencoding Support: reverse geocoding and map display are from general knowledge; today's result confirmed
  tracklog matching and altitude only.
- SmugMug, Pixieset, Flickr: upload sizes and counts are my estimates. Whether these sites still accept the older
  OAuth version is not checked.
- Imagen: what image data is uploaded; the price per photo; whether the minimum for a profile is 2,000 or 3,000.
- Aftershoot: pricing; where profile training runs; "works offline" rests on one review.
- Excire Search: indexing times are reviewers' figures; face attribute search is from general knowledge; the size
  of its index is my estimate from typical embedding sizes.
- LrGeniusAI and AI Image Tagger: backends and licence are from repository descriptions in search results. I read
  no source code. Prices not found.
- Smart Shooter: the price is from 2020; what the plugin can control beyond transfer is not confirmed.
- MIDI2LR: feedback to motor faders and the link between its program and plugin are from general knowledge.
- Loupedeck: the end-of-sales notice appeared in a search result; I did not confirm dates.
- SmartAlbums: lab upload and online proofing are from general knowledge.
- Helicon Focus and Photomatix: typical frame counts, memory use and GPU use.
- Nik Collection: the description of local adjustment points is from general knowledge.
- Mastin Labs and RNI: counts and prices are the vendors' and one review's.
- darktable: only two script names were confirmed; I name none. Capture One: no developer kit page was found.
- Not researched for lack of results: Luminar Neo's round trip, web-gallery engines, book-layout tools other than
  SmartAlbums, panorama stitchers, catalogue aggregators. The panorama size in 3.13 is my own example.

Estimates of mine, not facts: decoded frame sizes (8 bytes a pixel for 16-bit RGBA); read-span and host-call
counts derived from them; the multiply-add count of a plain denoiser; embedding sizes; photos per job.

Design points I could not settle from the chapters:

- Whether a command can read values it has staged in its own draft (used in 3.27).
- Whether a `job` may submit a host graph at all; I found no sentence either way and treated it as absent.
- Whether "artifact" in persistence.md §2 means the whole LightCraft catalogue. If each photo is its own artifact,
  the 16,384 record cap does not bite.
- Whether budgets in permissions.md §13 are per job or can be raised per app; I used the stated defaults.
- Whether the network broker will accept a user-supplied API key; permissions.md §9 describes OAuth only.
