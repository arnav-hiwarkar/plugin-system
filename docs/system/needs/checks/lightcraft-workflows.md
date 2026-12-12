# LightCraft workflow checks

12 December 2026 · Pass 11 · [Host offer](../../apps/lightcraft.md) · [Catalogue operations](../../document-api.md#712-catalog) · [SDK](../../sdk.md)

These are proposed tests for all 100 [inventory](../../../redesign/apps/lightcraft.tsv) tasks. The 28
[product groups](../../apps/lightcraft.md#82-the-checked-rows) have their own denominator. Keep the
[earlier source review](light.md#2-product-facts-checked) and its corrections. In particular, P18–19
distinguish collection and folder mirroring, P22–23 distinguish RAW processing and rendered copies,
P30 limits reversible editing and P57 distinguishes configuration archives from catalogue snapshots.
The [model review](model-contract.md#workflow-checks) also covers LC072, LC081, LC084–086 and LC092.
Treat other product behavior here as an inventory requirement pending manual verification. LC090–096 are
modules in one suite. LC097–100 compare host features. These rows establish neither availability nor parity.

## Reading the tests

The middle column gives required entries and authority. R reads admitted catalogue fields, E edits named
fields or objects, M reads media, F uses an explicit file grant or saved location. Name sensitive reads and
writes separately. An export uses the host's staged sink. A chain is an `io.exporter` taking the preceding
`StagedFiles` under `chain@1`. Neither grants access to destination files. A stage is a `raster.effect`
with only its declared inputs. A panel, checker, tool, event or check uses the corresponding LightCraft
slot. Use `background` for unattended hooks, `common::OwnData` for a bound placement edit and
`inference@1` only in an offered phase with an independently qualified graph. Bind Job file inputs
through a user action or an already started run. A comma between entries describes a workflow. Approve each separately and revalidate across every
handoff. “Needs” identifies a binding or proof to require before offering the stated route. “Closed” marks
an excluded operation even when a narrower local action works.

Apply the [limits](../../limits.md) and [permissions](../../permissions.md) to each row. Page projections
at 4,096 rows or 1 MiB, lease at most 512 handles per page and resolve saved references anew. Read files
in ranges of at most 4 MiB and use 64 MiB default spans for pixels. Check item, version, process, source
stamp, catalogue generation and scope again at commit. A failed batch leaves no prefix. A list counts as
one draft step but still costs bytes. Use Job units with a cursor of at most 1 MiB for large scans. Resume
only with fresh authority and compatible inputs. Retain prior committed units in the run's undo group.

Reopen native edits and preserved unknown records with the package disabled. Keep placement data per
item. Require an exact acknowledged rendition or block final output if a necessary stage cannot run.
Review file publication separately. A published file survives catalogue undo. On ambiguous delivery
reconcile receipts before retry. A derivative needs an ordered source set, verified published result and
a separate, revision-checked catalogue adoption. Never infer adoption from a filename. The last column
specifies what to test or withhold for each case.

Three source checks at LightCraft `97d2fe48064c` matter for these tests.

- LC006 and LC053 need durable version identity. `crates/catalog/src/model.rs:320–328` records
  name, creation text, settings and automatic status on `Version`. None is a stable unique key.
- LC045 cannot presume a desktop command. `apps/lightcraft/src/session.rs:249` leaves
  `backup_library` absent. `apps/lightcraft-web/src/web.rs:259` supplies the callback and
  `crates/ui-egui/src/menus.rs:77` gates availability.
- LC021 and LC097 must distinguish initial import from completed editing.
  `crates/engine/src/cmd/convert.rs:343–394` creates edit copies for the host to open.
  Importing a second copy on return would duplicate the first.

## Publishing and collection tools

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| LC001 Collection Publisher · Mirror a collection tree to a local drive and update changed exports | Job, export RF | Compare album ancestry, membership and source plus recipe stamps per destination. Needs reviewed mirror updates and removals. Rename one of two albums sharing a photo and preserve the other's output and any foreign replacement. |
| LC002 Folder Publisher · Mirror source-folder hierarchy to delivery storage | Job, export RF | Bind source-relative components to the approved source subtree. Needs a folder projection and independent destination ledger. Reject two different components that collapse to one output name on the target volume. |
| LC003 Metadata Wrangler · Remove sensitive tags from exported photography | Chain R | Apply a final allowlist to every metadata carrier and embedded preview. Needs verification after the last writer. Restore GPS in just one XMP copy and block publication without disclosing the value. |
| LC004 Creative Commons (Jeffrey Friedl) · Embed licensing information in exported images | Chain | Bind typed licence and attribution values to the output copy. Require R only for fields drawn from the catalogue. Reopen the encoded copy, then compare untouched master and catalogue rights. |
| LC005 Run Any Command · Post-process each exported picture with a separately configured tool | Chain | Closed to shell execution. Bind an approved format-compatible stage instead. Treat punctuation in a file label as data and fail the requested processor if unavailable. |
| LC006 Snapshot on Export · Record the exact settings used when delivering an image | Event, command RE | Match each successful export receipt to the exported recipe revision. Needs an event binding to the exact base for `add_version`, including exports by other packages. Change exposure before completion and refuse to snapshot the newer recipe under the old receipt. |
| LC007 Smart-Preview Support · Catch exports accidentally made from a lower-resolution preview | Check R | Inspect item availability and the actual render choice before export. Needs the chosen source grade. Fail a full-resolution request using a proxy even when its output dimensions were upsampled. |
| LC008 Crop for iPad and other Devices · Produce display-sized crops for a device | Export stage | Use `extent@1` after resize to target the device aspect. Test a rotated portrait against landscape output and verify the saved develop crop is unchanged. |
| LC009 Geoencoding Support · Match GPS track points to photo capture times | Command, panel REF | Read a picked track, align known offsets and review location patches. Ambiguous clock offsets or gaps need an unresolved match. Closed to remote geocoding. |
| LC010 Proximity Search · Find pictures near a chosen location | Panel R | Project admitted coordinates and filter by physical distance. Include nearby points on opposite sides of the date line. Withhold location-derived counts when the field is denied. |
| LC011 Data Explorer · Group and inspect photos by unusual metadata fields | Panel R | Facet paged values by field key and typed value. Separate missing, empty and zero. Drop counts after a scope change between pages. |
| LC012 People Support (Jeffrey Friedl) · Use known birth dates to determine ages in photos | Panel R | Needs approved birth dates bound to distinct person IDs and scoped private storage. Compare captures either side of a birthday. Refuse to infer age from a missing date or shared name. |
| LC013 Folder Status · Track which shoot folders are culled or delivered | Panel R | Bind private state to a stable library folder reference. Needs a folder-specific field for native filtering. Rename the folder, reuse its old label and check that status stays with the first identity. |
| LC014 PhotoSafe · Protect earmarked photos from accidental deletion | Check R | Test deletion from both UI and queued commands. Durable protection needs host state independent of hook availability. Disabling the package must expose any loss of protection. |
| LC015 Collection Mechanic · Perform housekeeping on a set of collections | Command RE | Preview membership patches and tree changes separately. Needs typed moves for existing albums. Refuse cycles and direct smart membership edits without applying prior rows. |
| LC016 Timelapse Support (Jeffrey Friedl) · Interpolate develop values across a photo sequence | Job RE | Order the selected sequence explicitly. Interpolate only declared numeric fields by frame position. Reject a missing endpoint or process change before applying that segment. |
| LC017 Workflow Delete Options · Review what a photo-removal operation will affect | Check R | Needs a typed removal intent distinguishing library removal, variant deletion and disk effects. Display shared-source dependants. Closed to guest deletion of originals. |
| LC018 Metadata Viewer (Jeffrey Friedl) · Inspect metadata carried by a source image | Panel R | Show parsed tags with source and freshness. Needs provenance per original tag. Change only the catalogue caption and keep both origins distinct. Gate faces and GPS separately. |
| LC019 Bulk Develop Settings · Apply different noise settings based on capture conditions | Job RE | Project ISO and camera, then patch admitted noise fields. Needs process-specific noise keys. Missing ISO cannot match the low-ISO branch. |
| LC020 Metadata-Viewer Preset Builder · Build a focused metadata view for a job | Panel R | Save a layout by schema key in scoped settings. Restore it under reduced rights and suppress denied columns even when the old layout still names them. |
| LC021 Photoshop Layers (Jeffrey Friedl) · Manage layered external-editor results with Lightroom copies | Command | Use `cx.edit_in` with a rendered copy for layered editing. Needs a verified relation between source, copy and return. Saving twice cannot create two catalogue copies for the same return. |
| LC022 JPEG Quality Tester · Compare compression artifacts and size across JPEG settings | Command RM | Use bounded `encode_image` and `decode_image` trials on one pinned crop. Needs typed quality control and a comparison surface. Recheck measured byte length at each quality without publishing trials. |
| LC023 Folder Watch · Import arrivals and run a defined processing and export routine | Event, Job REF | Start a watch explicitly with background scope. A hook cannot start the Job (D152). Automatic chaining still needs a host trigger and receipt-bound import before export. Redeliver the same arrival and ignore the job's own output. |
| LC024 Data Plot · Plot lens and exposure usage across a photo set | Panel R | Group projected lens and exposure values in common units and plot counts. Two equivalent exposure fractions must share a bin. Missing data stays visible separately. |
| LC025 Extended Search (Jeffrey Friedl) · Find photos matching uncommon catalog conditions | Panel R | Combine supported `ItemFilter` predicates with local filtering of admitted pages. A condition on a withheld field must fail before evaluation, including negated matches. |

## Renditions, metadata and handoff

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| LC026 Preview-Cache Image Extraction · Recover viewable copies when masters are missing | Export RM | Needs an explicit recovery slot for an existing cached preview with actual dimensions, provenance and a warning. A missing master cannot qualify that preview as a final render or a replacement original. |
| LC027 Export to Flickr (Jeffrey Friedl) · Deliver a photo set with metadata to a Flickr album | Export R | Closed to remote album creation and upload. Prepare a local bundle under the reviewed metadata policy. A local receipt must leave remote status unknown. |
| LC028 LR/Mogrify 2 · Add a border and caption and fit a JPEG byte budget on export | Export stage, chain R | Resize and border via `extent@1`, bind the correct item's caption and bound the JPEG trials. Needs item association and measured size at final publication. Fail if even the smallest candidate exceeds the target. |
| LC029 LR/Enfuse · Blend an exposure bracket from Lightroom | Job RMEF | Align ordered pinned exposures, compute multiscale fusion over overlapping tiles and enrol one verified derivative. Compare tile seams and cancel after the final tile before publication. No external process launch. |
| LC030 Storyboarder · Compose related images into a grid for review | Export RM | Compose approved renders into a paged grid. Check the final incomplete row for stale images and preserve a missing item as an explicit gap or fail the request. |
| LC031 Transparency Exporter · Key out a product backdrop and deliver a transparent PNG | Export stage | Key in the specified colour space and encode alpha-bearing PNG. Decode a partly covered edge over black and white. Reject a destination that drops transparency. |
| LC032 Keyword Master · Speed up adding keywords for stock submissions | Panel, command RE | Review pasted terms, clean duplicates and propose `set_keywords` by ID. Create absent terms through the library extension. Distinguish equal labels under different parents. Closed to web suggestions. |
| LC033 Translator (Lightroom Statistics) · Translate selected captions, titles and keywords for delivery | Job, panel RE | Qualify a local translation model, tokenizer and decoder separately. Preview captions as text and keywords as mapped IDs. A missing target language leaves the source and its tags unchanged. |
| LC034 Multi Folder Exporter · Route products or people to separate folders using keywords | Export R | Expand keyword routes to reviewed relative components. Needs tree output binding. Distinct subjects with the same resulting name require explicit resolution. Omit denied person labels from previews and paths. |
| LC035 PLUS for Lightroom · Embed photo usage-rights metadata during export | Chain R | Needs the complete typed rights vocabulary and a writer that preserves it. Reject an unsupported required usage constraint even when a free-text copyright tag survives. |
| LC036 LR/Transporter · Import captions from CSV and produce a delivery metadata manifest | Command, export REF | Match picked CSV keys to admitted items, reject duplicate keys and review caption diffs. Generate the delivery manifest from committed values only. A failed edit cannot be reported as applied. |
| LC037 Metadata Checker (Lightroom Statistics) · Find images missing titles, credits or keywords before delivery | Checker R | Page required title, credit and keyword fields. Report a whitespace-only value as incomplete and a denied field as uncheckable. No edit grant for the report. |
| LC038 Search Replace Transfer · Clean up repeated caption text and copy values across fields in bulk | Panel RE | Use a revisioned `items_patch` of expected and replacement fields. Copy the original title into the caption while changing the title. A conflict on the final item leaves both fields of every item intact. |
| LC039 Capture Time to Exif · Set original capture date on scanned images | Command RE | Set only a writable capture field with explicit offset semantics. An embedded write needs separate host approval and source verification. Catalogue undo cannot claim to have restored file bytes. |
| LC040 Syncomatic · Copy metadata between related RAW and JPEG records | Command RE | Pair admitted RAW and JPEG identities, review the chosen fields and apply once. Two equally good JPEG matches leave that RAW unchanged. Clear and omit must differ. |
| LC041 Open Directly · Send the unrendered original to a chosen editor | Command | Request `cx.edit_in` with `Original` only under an explicit host choice for that original and editor. Withhold where unsupported. A rendered copy cannot satisfy the request or grant guest source bytes. |
| LC042 Snitch Sync · Transfer JPEG ratings from ShutterSnitch to linked raw photos | Command REF | Parse ratings from picked JPEG metadata, pair uniquely and use `ItemPatch::Rating`. Preserve the RAW label and keywords. An absent rating cannot silently clear a star value. |
| LC043 List View (John Beardsworth) · Audit photo metadata in a sortable tabular view | Panel RM | Virtualize authorized rows with stable item keys and separately admitted thumbnails. Re-sort while queued thumbnails arrive and verify each still belongs to its item. |
| LC044 Find similar files (Lightroom Statistics) · Locate related RAW, JPEG and rendered derivatives | Panel R | Group normalised stems by format and candidate relation. Keep identical stems in unrelated shoots ambiguous. Do not declare exact equality from a name. |
| LC045 TPG LR Backup · Back up environment configuration and compress catalog backups | Command F | Needs a desktop snapshot action and a separate allowlist for configuration archives. Test a failed journal flush before compression. Do not collect credentials or start automatically on open. |
| LC046 Keyboard Tamer · Assign more convenient shortcuts to commands | Keymap asset | Resolve offered commands through the host shortcut registry. Show a conflicting assignment and preserve text entry while an editable field has focus. No system-wide key capture. |
| LC047 Relative Adjustments · Adjust each photo relative to its own settings with a strength control | Command RE | Apply `RecipeChange::Adjust` per base, with `add_version` for alternatives. Add half a stop to two different starting exposures. Reject overflow instead of flattening both to one value. |
| LC048 TPG Elemental · Send photos to Photoshop Elements for layered or merged work | Command | Needs an ordered multi-source handoff to the user's editor. Verify one return against the whole group. Several single-copy edit requests cannot prove layer order or one merged result. |
| LC049 Tracklog Creator · Generate a local GPS track from already tagged photos | Export R | Order admitted coordinates by capture instant and encode only the reviewed location set. Handle equal times deterministically. Abort after location scope is revoked without writing a partial track. |
| LC050 Photo Settings Viewer · Report the develop adjustments used on a set of images | Export R | Project selected versions and render a text report with process, units and unknown values. A historical version must retain its own values after the current recipe changes. |

## Presets, reports and library navigation

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| LC051 Preset Viewer · Inspect which fields a preset would overwrite | Panel R | Compare a selected preset's declared affected fields with a version. Needs a field manifest or typed diff. A visually unchanged preview cannot hide an explicit reset to the current value. |
| LC052 Locktastic · Label images whose files are locked | Command RE | Needs a host file-lock projection with freshness. Set only the requested label. Distinguish unavailable files from positively locked files and reject a changed lock state. |
| LC053 TPG Snapshotter · Capture current develop settings for all selected photos | Job RE | Build `ItemPatch::Version` from each current version with its own expected revision. Rename and reorder existing snapshots between review and commit. No ordinal may redirect the copy. |
| LC054 TPG Metadata Panels · Switch to focused rights and release metadata layouts | Inspector R | Mount schema-backed rights fields and mask contacts independently. Needs typed release fields. Changing layout cannot grant access or commit unsaved text. |
| LC055 Edit Check · Flag images left at their import defaults before delivery | Checker R | Needs resolved defaults captured at import with process and camera identity. Change the current default pack and verify that an untouched photo is still compared with its original baseline. |
| LC056 Photo list importer (Lightroom Statistics) · Build an album from filenames supplied by a client | Command REF | Resolve a picked client list to unique items, then populate a reviewed manual album. Report ambiguous filenames first. A missing row must never silently select a similar stem. |
| LC057 LR/TreeExporter · Preserve source hierarchy in a one-off export | Export RF | Use source-relative components under the granted root for one delivery. Needs validated subtree layout. A repeat invocation has no prior mirror rights to overwrite or prune. |
| LC058 Zip Exporter · Bundle a delivery set into one local archive | Export | Stream a ZIP from bound staged files with unique member names. Bind each member through a readable chain input. Verify directory offsets and discard the archive on a failed final member. |
| LC059 jb Video Metadata · Inspect and edit video catalog metadata | Panel RE | Needs video item support and an editable metadata schema by media kind. Edit a video caption while a still with the same stem is selected. Leave the still and video stream untouched. |
| LC060 jb Collection Tools · Copy collection structures between catalogs | Export, command REF | Serialize a scoped album tree with local keys. Rebind by reviewed item mapping in the active destination. A source ID equal to a destination ID cannot establish identity or switch catalogues. |
| LC061 FolderSize · Find how much space photo folders occupy | Panel R | Aggregate byte sizes by admitted folder and physical source identity. Needs safe source grouping. Two virtual copies must not double file size. Show unknown totals for unresolved sources. |
| LC062 X-LR · Apply a profile corresponding to the film simulation recorded by the camera | Event, command RE | Needs an admitted simulation tag and camera-specific profile map. Resolve by digest before changing a recipe. Reject an unknown simulation even if another camera uses the same display name. |
| LC063 Big Note · Keep a substantial note visible while reviewing photos | Field, inspector RE | Store a bounded `element.field` note under the photo's own key. Reopen disabled and check the text fallback. Refuse oversize text without truncating the existing note. |
| LC064 Any Crop · Apply precise crop geometry or align multiple crops | Tool RE | Map loupe points back through orientation and crop. Stage normalised geometry per version. Cancel on selection change and compare the same crop on portrait and landscape sources. |
| LC065 Any File · Catalog PDFs and companion documents alongside the images | Import RE | Needs typed companion records and a distinct reviewed host action to open them. Reject an executable masquerading as a document. A thumbnail decoder cannot enrol arbitrary files. |
| LC066 Any Filter · Search uncommon fields and export a filtered table | Panel, export R | Evaluate predicates on authorized typed pages. Export the same frozen result and field subset. A permission change during paging invalidates the report, including aggregate counts. |
| LC067 Any Menu · Invoke frequently used actions through keyboard search | Command R | Search `doc.catalogue` for exposed commands. Validate typed arguments and original target grants at dispatch. A stale menu item cannot call a refused command. |
| LC068 Any Preset · Find and apply a preset by name from the keyboard | Command RE | Resolve catalogue preset names to digests and review a Preset change on the selected version. Disambiguate duplicate names. A replacement pack cannot receive the old approval. |
| LC069 Any Source · Jump between folders or albums and recover prior navigation | Panel, event RE | Use admitted state commands and source references. Needs reversible view selection for folders and albums. Drop history on catalogue switch and ignore self-originating selection loops. |
| LC070 Any Tag · Assign existing keywords quickly and filter exact keyword matches | Panel RE | Resolve exact keyword ID, filter items by that ID and stage `KeywordPatch`. Preserve an equally named term in another branch. Repeated addition is a no-op. |
| LC071 Any Video Preset · Export a video or slideshow using custom resolution and frame rate | Export R | Needs an offered video or slideshow source, exact rational rate and an encoder accepting that size. Reject unsupported timing before writing. A still post-processing slot cannot establish cadence. |
| LC072 Any Vision · Generate labels and text descriptions from visual content | Command RME | Use admitted renditions and a qualified local classifier for proposed labels. A caption needs a separately proved decoder. Closed to hosted inference. Do not commit either result without review. |
| LC073 Apply LUT (John R. Ellis) · Use a LUT as a creative look in Develop | LUT asset, command RE | Validate the grid and colour domain, resolve the LUT digest and apply to a version. Remove the pack and verify embedded data or visible unresolved status. No substitution by label. |
| LC074 Copy Settings (John R. Ellis) · Copy a narrow selection of develop settings between photos | Command RE | Copy only named recipe fields between compatible process versions. Reject incompatible crop or mask geometry before writing any target. Check unselected settings remain byte-for-byte intact. |
| LC075 Export LUT (John R. Ellis) · Package transferable color edits as a LUT for other editors | Export R | Needs a colour-only evaluator over a sampled grid and a declared domain. Reject or report spatial masks and sharpening. Compare intermediate colours after LUT re-import, away from grid nodes. |

## Local models, RAW and derivatives

| Inventory task | Required route | Host change, test or gap |
|---|---|---|
| LC076 Fix Presets · Reorganize profiles and presets into named groups | Command R | Needs host asset grouping and move proposals with separate preset-library authority. Refuse a collision or read-only pack. No catalogue edit right may rename files or break references by digest. |
| LC077 The Fader · Dial a preset up or down while previewing the change | Command, page RE | Stage `RecipeChange::Preset` from the same immutable base for every slider event. At 1.5, 0 to +1 stop becomes +1.5. Return to zero, cancel and verify no extra history entry. |
| LC078 Teekesselchen · Make a review set of likely duplicate photographs | Job RE | Group projected camera, capture and size fields into candidates. Re-resolve members for reviewed manual membership after paging. Exclude missing timestamps from time-based matching. No deletion. |
| LC079 Duplicate Finder (Lightroom Plugins) · Group probable duplicates by selected matching criteria | Job RE | Make match keys user-selectable and retain evidence per group. Toggle a field that distinguishes two candidates. Recompute membership without erasing prior unrelated album members. |
| LC080 Preview Cache Manager (Lightroom Plugins) · Reclaim storage used by catalog previews | Host | Needs an eviction proposal over explicitly disposable entries. Keep sole recovery renditions and in-use data pinned. Closed to guest traversal or deletion of the cache directory. |
| LC081 Excire Search · Find similar images and propose keywords from a local visual index | Job, panel RME | Build a scoped vector index for an explicit corpus and model digest. Count keys and metadata against `store.index`. Change the embedding transform and reject mixed comparisons. Review keyword writes separately. |
| LC082 Negative Lab Pro (Lightroom plug-in) · Invert camera-scanned negatives while tuning color and density | Input stage, Job RME | Sample the film base in source space and freeze crop-relative roll statistics. Compare full and proxy framing with a rotated crop. Reject an unsupported scanner profile and invalidate analysis on relink. |
| LC083 LRTimelapse · Round-trip keyframes and deflickered adjustments across a raw sequence | Job, panel, export RMEF | Bind frame order and keyframe IDs. Recompute `cx.stats` after each committed correction. Needs gradient interpolation and reviewed sidecar exchange for the full task. A missing middle frame cannot shift subsequent edits. |
| LC084 DxO PureRAW · Batch pre-process raw noise and optics and return derived images | RAW stage, Job RMEF | Match camera and lens tables, qualify the exact sensor graph, check CFA phase and validate linear DNG before derivative adoption. Reject stale optics, absent original or a preview-only decoder. Closed to module downloads. |
| LC085 Topaz Photo · Choose RAW denoise to DNG or rendered TIFF retouching | RAW or display stage, Job RMEF | Bind mosaic and rendered TIFF as separate routes. Qualify models per input and validate returned type, profile and dimensions. Reject a TIFF presented as a sensor result and avoid applying develop settings twice. |
| LC086 Narrative (Lightroom Classic plug-in) · Ship culled photos and alternate preset edits into the right catalog | Import, panel REF | Bind the chosen catalogue, match existing photos and preview sidecar differences. Create alternate versions only once per confirmed import. Reject a catalogue switch while reviewing and never infer culling permission. |
| LC087 Helicon Focus · Blend a focus bracket and import the resulting composite | Job RMEF | Align the ordered focus stack and blend sharp regions in overlapping tiles. Remove a source before acceptance. No orphan stack or overwritten original. Interactive source retouch remains a separate proof. |
| LC088 Photomatix HDR Merge Batch Plugin · Process multiple exposure-bracket groups into HDR images | Job RMEF | Partition named bracket groups before alignment and merge. Keep floating highlights through adoption. Cancel group two in a per-item run and verify only group one's successful output can be stacked. |
| LC089 Smart Shooter Lightroom Classic Plug-in · Ingest tethered captures back into the library during a shoot | Event, Job REF | A started watch with background scope may ingest completed folder arrivals. Test repeated and partially written arrivals against one import receipt. Closed to direct camera control and live tether transport. |
| LC090 Nik Analog Efex · Create analog camera and film effects on a rendered copy | Display stage, Job RMEF | Apply a seeded film look to the selected rendition. Reorder tiles and compare grain in full-image coordinates. A rendered copy must leave the original recipe intact. |
| LC091 Nik Color Efex · Apply a stack of creative color filters selectively | Stage, page, Job RMEF | Keep an ordered filter stack with per-filter coverage. Swap two noncommuting filters and inspect the masked edge. Requires editable local points and separate proof for reopening an embedded TIFF recipe. |
| LC092 Nik Dfine · Reduce noise on an already rendered image | Display stage | Denoise high-depth rendered input with its declared profile. Compare a dark gradient at identical zoom. No sensor samples. Require an exact model binding only if the chosen algorithm needs inference. |
| LC093 Nik HDR Efex · Merge bracketed images and tone-map the result | Job, stage RMEF | Align all selected brackets to a declared reference and preserve the high-range merge separately from tone mapping. Reorder inputs and verify the reference by ID. Reject an incomplete derivative. |
| LC094 Nik Sharpener · Sharpen a rendition for its intended output size | Export stage | Sharpen only after output resize. Compare two output sizes with one intent and check no second sharpening occurs on re-encode. Needs explicit output intent. |
| LC095 Nik Silver Efex · Build a monochrome interpretation with local contrast control | Display stage, Job RMEF | Map colour to luminance and vary local contrast inside bounded masks. Check halo seams and exact preservation outside coverage. Deliver a separate derivative. |
| LC096 Nik Viveza · Tune color and light in local image regions | Stage with `interact@1` | Bind each control point to its placement and source geometry. Drag after a crop change and reject the stale gesture. Match preview and full-size influence in image coordinates. |
| LC097 Photoshop — Edit In (Lightroom Classic) · Round-trip a color-managed editing copy into a layered editor | Host, command | Choose the editor explicitly and request `Rendered` through `cx.edit_in`. Check returned bit depth, profile and source identity. Focus alone cannot prove save. A second notification must not duplicate the imported copy. |
| LC098 Export as Catalog (Lightroom Classic) · Hand off a subset of a shoot with optional originals and previews | Host | Needs a scoped subset writer with a version manifest and separate approvals for previews and originals. Open the result offline and verify no unselected records or hidden master references travelled. |
| LC099 Save Metadata to File (Lightroom Classic) · Exchange supported catalog metadata with tools via image metadata or sidecars | Host | Needs separately authorized sidecar merge or embedded write, with current file stamp and preserved foreign fields. Test two masters sharing a stem and a concurrent external change. Catalogue edit alone must write neither. |
| LC100 Hard Drive Publish Service (Lightroom Classic) · Maintain a local delivery set as photos change | Host, Job, export RF | Reconcile changed and removed items by delivery key against the reviewed ledger. Disconnect after placement but before acknowledgement. Resume by checking that receipt and leave modified or unrelated files untouched. |
