# A8-1 · PhotoCraft footage through old and updated readers

> **Integrator note (Fable, 15 December 2026).** Task A8-1, returned by 08:12 UTC. Astra's first assignment from [D19
> revision 2](D19-placement-record-r2.md) section 9: how old and updated readers treat a PhotoCraft document as
> footage. A stale composite reaches readers today. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task A8-1 · EffectCraft `212e73e0a0af` · FilmCraft `9a5b06ca4b9f` ·
PhotoCraft `f488dbacd4bb` · craft-libs `51a9d4eea55d`. Sol Medium, not reviewed; source reading only.

## Readers and selection

| Route | What is wired in |
|---|---|
| EffectCraft (EC), old | `craft-doc` with `pcraft-pixels`, from craft-libs `842aedc3b7fdd1500d095ba4fd62a7b60e8b04da`. Declaration at plugins-effectcraft/Cargo.toml:32 and plugins-effectcraft/crates/media/Cargo.toml:13. Locks at plugins-effectcraft/Cargo.lock:1433 and :1693 (underlying `craft-pcraft-format`). `pcraft::composite` calls plural `renditions` then finds Composite, ignoring its full-size flag. Probe reads PNG dimensions and decode reads pixels. plugins-effectcraft/crates/media/src/pcraft.rs:33, :56, :106. |
| FilmCraft (FC), old | `craft-doc` from craft-libs `9ed0b22e4e4187e1327f2c9a7180e8b2f7967e8d`. Declaration at plugins-filmcraft/Cargo.toml:78 and plugins-filmcraft/crates/media/Cargo.toml:14. Locks at plugins-filmcraft/Cargo.lock:1758 and :2262. `still::pcraft::decode` requests singular `rendition(Composite)`, requires `is_full_composite`, PNG-decodes and converts profile-tagged samples to sRGB. plugins-filmcraft/crates/media/src/still/pcraft.rs:16. |
| Repin for both | Same host adapters with craft-libs `51a9d4eea55d3f3f792d271a76d1963f0b348118`. Its `craft-doc` and `craft-pcraft-format` trees match the FC lock revision. FC's decision stays the same. EC gains the forward-compatible rendition envelope and keeps its reduced-preview fallback. The repin adds zero freshness checks. plugins-craft-libs/crates/doc/src/pcraft.rs:123, :169, :233, :249. |
| PhotoCraft (PC), editable | Local `photocraft-format` at the PC pin, using `craft-pcraft-format` and `craft-pcraft-bundle` at `a7dccb62a08887643d84b1e85b37834d6ffc2de0`. plugins-photocraft/Cargo.toml:39, :67; plugins-photocraft/crates/format/Cargo.toml:18; plugins-photocraft/Cargo.lock:2139, :2152, :7064. `load_path_with` selects directory or ZIP; the loader reads and migrates `manifest.json`, then reconstructs layers from referenced tiles and blobs, including smart caches. The compositor uses those surfaces. plugins-photocraft/crates/format/src/lib.rs:255; plugins-photocraft/crates/format/src/store.rs:319, :455; plugins-photocraft/crates/format/src/convert.rs:584; plugins-photocraft/crates/doc/src/lib.rs:877. |

Shared-library citations use the workspace head unless marked EC lock or PC lock.

- **Read order.** ZIP sniffing and central directory, then `manifest.json`, structural and version checks,
  envelope with string `generator`, `document` and canonical preview declarations. The flattened reader
  skips the document contents. EC reads declared `thumbnail` → `thumb.png`, then the chosen composite.
  FC skips the thumbnail payload. Full takes precedence, `full_composite` → `composite/full.png`; if
  absent, `composite` → `composite/preview.png`. FC can read the latter then discard it.
  `is_full_composite` records the selected member's origin; it carries no freshness.
  plugins-craft-libs/crates/doc/src/lib.rs:361, :383;
  plugins-craft-libs/crates/doc/src/pcraft.rs:24, :36, :96, :137, :169;
  EC lock plugins-craft-libs/crates/doc/src/pcraft.rs:159.
- **Missing and damaged.** Absent/null declarations and orphan entries are skipped. A named entry missing
  from the ZIP, invalid header/range, ZIP size/CRC failure, or damaged selected PNG fails that read. A
  selected broken full entry is never retried as reduced. A declared thumbnail missing or ZIP-damaged
  also prevents EC's composite read, even with a good full PNG; EC never PNG-decodes the thumbnail.
  FC skips that payload, but an invalid archive structure can still fail before selection. EC's probe can
  pass a PNG with readable dimensions whose pixel decode later fails.
  plugins-craft-libs/crates/doc/src/zip.rs:51, :104, :146; plugins-craft-libs/crates/doc/src/pcraft.rs:178;
  plugins-effectcraft/crates/media/src/pcraft.rs:35, :50, :111;
  plugins-filmcraft/crates/media/src/still/pcraft.rs:17, :24.
- **Newer formats.** Today's native format identifier is version `1`. EC old returns `TooNew` for greater
  versions before selection. FC old and both repins accept higher versions for flattened footage when the
  envelope still parses and names canonical paths. Envelope parse or name failure at a recognized higher
  version maps to `TooNew`; earlier JSON, stamp and ZIP errors can fail independently. PC editable load
  refuses newer versions and requires referenced content payloads; omitted composites are immaterial.
  PC's separate `read_full_composite` helper returns the declared full PNG bytes or absence. It checks
  the canonical name but does not take the editable migration gate. Neither sibling calls this helper.
  EC lock plugins-craft-libs/crates/doc/src/pcraft.rs:135; plugins-craft-libs/crates/pcraft-format/src/lib.rs:52;
  plugins-craft-libs/crates/doc/src/pcraft.rs:123, :169;
  PC lock plugins-craft-libs/crates/pcraft-format/src/migrate.rs:19;
  plugins-photocraft/crates/format/src/lib.rs:284; plugins-photocraft/crates/format/src/store.rs:304, :324.
- **EC layer route.** Composition import uses an outline and canvas-sized saved layer pixels. Layer decode
  resolves preorder index to a layer path, then reads raster or smart cache tiles and mask; tile hashes
  verify stored bytes. Outline and layer reads stay version-strict at both revisions. Removing composite
  names alone leaves layer footage open on a legacy-format file.
  plugins-effectcraft/crates/engine/src/interchange/pcraft_import.rs:29, :134;
  plugins-effectcraft/crates/media/src/pcraft.rs:106, :117;
  plugins-craft-libs/crates/doc/src/pcraft.rs:233, :249;
  plugins-craft-libs/crates/doc/src/pcraft_pixels.rs:117, :276.

## Sinks, caches and reload

**EC viewer, thumbnail, render and proxy.** `layered::probe` and the media pool's `decode_still` call
the PC adapter. The pool supplies the Footage panel and the Composition viewer via `FootageSource`.
A footage Project thumbnail scales the decoded original, while a composition thumbnail renders the
composition and can inherit the proxy switches. Neither paints `thumb.png`. The Composition viewer
uses current switches. The queue shares the session's media pool and renders with the queued Proxy
Use before exporting. For a PNG sequence the rendered image goes through `write_still` to the PNG
encoder, then the output sink or file. Create Proxy queues a draft **composition** render and attaches its output
as a proxy in the post-render action. The target composition itself renders from its layers.
Set Proxy attaches an existing file to a bare footage item; the stored proxy has footage and an
enabled switch, with no original revision key.
plugins-effectcraft/crates/media/src/layered.rs:52, :83; plugins-effectcraft/crates/media/src/pool.rs:1793;
plugins-effectcraft/crates/engine/src/cmd/footage_panel.rs:61;
plugins-effectcraft/crates/ui-egui/src/frames.rs:2365; plugins-effectcraft/crates/render/src/pipeline.rs:1094, :1398;
plugins-effectcraft/crates/engine/src/session/render.rs:87, :119;
plugins-effectcraft/crates/engine/src/cmd/proxy.rs:56, :146, :199;
plugins-effectcraft/crates/engine/src/render_queue.rs:480, :767, :945;
plugins-effectcraft/crates/export/src/pipeline.rs:552, :585;
plugins-effectcraft/crates/export/src/lib.rs:394, :485;
plugins-effectcraft/crates/engine/src/footage/render_check.rs:124.

**EC cache and equal stamp.** Decoded LRU keys include path, still/layer frame discriminator,
interpretation and requested dimensions. File stamps are read dependencies, separate from the key.
Viewer disk entries are keyed by render inputs and their recorded paths are validated by byte count and
mtime. Thumbnail keys contain footage metadata or comp content, requested dimensions and a reload count.
A warm equal-stamp replacement survives the watcher and `footage.reloadChanged`. File → Reload Footage
(`file.reloadFootage`) re-probes with no stamp check, forgets pooled media, clears layer/view caches,
changes thumbnail keys and drops the source's disk entries or queues the drop. The next decode reads
the new archive. An active proxy remains a separate source. On failed automatic probe, the watcher
keeps the old item and takes the path out of its forget set; a warm old decode can remain visible.
Explicit reload on failed probe marks the item missing.
plugins-effectcraft/crates/media/src/pool.rs:44, :942, :1351, :1994;
plugins-effectcraft/crates/ui-egui/src/frames.rs:706, :2207;
plugins-effectcraft/crates/render/src/disk_cache/entry_files.rs:164;
plugins-effectcraft/crates/engine/src/session/render.rs:162;
plugins-effectcraft/crates/engine/src/cmd/file_more.rs:1235, :1396;
plugins-effectcraft/crates/engine/src/footage/footage_reload.rs:256, :340, :356, :398.

**EC errors in output.** Fresh import reports the probe error. On a cold draw a decode failure yields
no footage pixels and can log a still error without a dedicated offline indicator. Queue preflight can
refuse flagged-missing footage with `allowMissing` off. It checks availability and recorded problems,
and `MediaPool::problem` excludes ordinary stills. The queue can write the other layers with the PC
layer empty. A valid stale PNG passes those checks and reaches the encoder.
plugins-effectcraft/crates/media/src/pcraft.rs:22, :40, :56;
plugins-effectcraft/crates/media/src/pool.rs:989, :2025;
plugins-effectcraft/crates/engine/src/footage/render_check.rs:1, :189;
plugins-effectcraft/crates/engine/src/render_queue.rs:705.

**FC viewer, thumbnail and export.** Import opens and decodes before recording identity. The whole-file
still opener dispatches to `StillSource::decode`, which retains the decoded frame. Source and Program
monitors and project thumbnails use the UI provider, resolving active proxies first. Program playback
can also use a matching stored sequence preview. Sequence export uses a full-resolution provider and
attempts private readers with zero whole-file allowance. The PC still needs whole bytes, so it falls
back to the shared original source, potentially still holding a warm decode. The pipeline composites
that picture into the encoder output. A cold import reports refusal. After the watcher finds a changed
unreadable original, it drops the old source and the next original lookup yields the unreadable slate;
export can write the slate and report it via `offlineMedia`.
plugins-filmcraft/crates/engine/src/commands.rs:1089, :1267;
plugins-filmcraft/crates/media/src/reader.rs:339; plugins-filmcraft/crates/media/src/lib.rs:374;
plugins-filmcraft/crates/media/src/still.rs:72, :253;
plugins-filmcraft/crates/ui-egui/src/app/textures.rs:78, :105, :134;
plugins-filmcraft/crates/ui-egui/src/frames.rs:379, :1625, :1663;
plugins-filmcraft/crates/engine/src/previews.rs:530;
plugins-filmcraft/crates/engine/src/media_pool.rs:855, :928, :1023, :1190;
plugins-filmcraft/crates/engine/src/media_watch.rs:414, :438;
plugins-filmcraft/crates/engine/src/export_tools.rs:568, :798;
plugins-filmcraft/crates/export/src/run.rs:241.

**FC cache and equal stamp.** The decoded original is keyed by media owner and path; proxy entries
use owner and proxy path. Display keys include owner/generation, clip content including recorded identity,
and selected proxy, plus frame and output dimensions. The watcher compares byte count and mtime.
`last_read` records resolved path, stamp and sampled identity from the open. The fingerprint covers
byte count and up to **one MiB each** of head and tail. Proxy comparison requires matching known
identities and matching stamps where both are known. Recorded path is not itself the comparison.
Same size and mtime leaves
`media.refreshChanged` empty, so warm viewer, thumbnail and export can all keep the earlier
picture. Forced same-path Link Media opens and installs a readable replacement and updates the record.
Reopening the project starts with a new pool and asks for fresh reads where a proxy needs its record.
A reread detects changed sampled bytes; an edit outside the spans can keep the fingerprint and leave
a proxy enabled even when the original was freshly decoded.
plugins-filmcraft/crates/engine/src/media_pool.rs:121, :301, :462, :868, :1040;
plugins-filmcraft/crates/project/src/item.rs:140, :154, :241, :262;
plugins-filmcraft/crates/engine/src/relink.rs:35, :74, :434, :494, :541;
plugins-filmcraft/crates/engine/src/media_watch.rs:285, :343, :385, :425;
plugins-filmcraft/crates/engine/src/commands.rs:5946.

**FC proxy generation and selection.** Create Proxies accepts movies, so it skips PC stills. For a
movie the job opens its own source, transcodes, and captures the record of the file opened. A PC still
can use Attach Proxies with a matching externally prepared file, or a forced attachment in the fixture.
Manual attach records the current original and checks compatibility, without proving proxy pixels came
from that original. Selection skips a recorded stale proxy and the Project badge can show out of date.
A proxy with no origin record is treated as current. Sequence export always uses the original,
regardless of the monitor's proxy toggle.
plugins-filmcraft/crates/engine/src/proxies.rs:497, :647, :655, :690, :749;
plugins-filmcraft/crates/project/src/item.rs:236; plugins-filmcraft/crates/engine/src/media_pool.rs:317, :817;
plugins-filmcraft/crates/ui-egui/src/panels/project_views.rs:108;
plugins-filmcraft/crates/engine/src/export_tools.rs:568.

## Scenarios

Start A through C cold or after a successful forced reopen, within decode limits, with proxies off.
Version `1` is today's format identifier. Version `2` is the proposed identifier, shown here with
a still-readable envelope and legacy member names to test the old readers.

| Case | EC old | EC repinned | FC old and repinned | Delivery and status |
|---|---|---|---|---|
| A. Fresh filtered full PNG | Version `1`: fresh full. Version `2`: `TooNew`. | Fresh full at either version. | Fresh full at either version. | Accepted original reaches viewer, thumbnails and export as an ordinary still. |
| B. Late ZIP omission of full entry and its declaration; fresh reduced preview remains | Version `1`: reduced as footage. Version `2`: `TooNew`. | Reduced as footage at either version. | Reduced can be read then refused with “no full-size composite.” | EC uses the reduced PNG dimensions, with no reduced or stale status. FC gives its missing-full reason and suggests a flat PNG. Existing FC link can show/export a slate after refresh. A deliberately dangling declaration gives a decode error wherever selection is reached, with zero fallback. |
| C. Failing control: keep changed layers and fresh reduced preview, inject A's valid full PNG under the legacy full name and rebuild ZIP CRC | Version `1`: stale full A. Version `2`: `TooNew`. | Stale full A at either version. | Stale full A at either version. | Every accepting reader delivers stale A to viewer, thumbnail and unproxied export, with zero stale notice. A new-names-only copy yields refusal on cold open. |
| D. Proxy made from A before replacing the original with fresh B | Proxy-selected comp shows A and can export A under Proxy Use. Direct footage thumbnail reads original. Original-selected render shows B after successful reread. | Same routing with broader envelope acceptance. | Attached still proxy can show A while origin records still agree or are absent. Export uses the original, B after successful reread or A if still warm after equal-stamp refresh. | EC indicates proxy use without age. FC flags and skips an attached recorded proxy once it learns the changed stamp/identity. Manual attachment after replacement can stamp A with B's record. |
| E. Old PC resaves after a filter was added | Version `1` legacy-compatible: can deliver regenerated stale full or reduced. Version `2`: old PC cannot resave. | Same version `1` leak. | Version `1`: can deliver regenerated stale full, refuses without full. Version `2`: old PC cannot resave. | Accepted output has no stale notice. Unchanged correct caches can also yield a correct old resave. Unknown root/Smart-object fields are lost on typed rewrite. A generic JSON receipt inside filter params can survive but neither shipped nor repinned footage reader validates it. |

## Producer leak and proposed changes

**Real saves can leak.** Save a nonidentity `plugin.run` smart filter, reopen with its module absent, then
change image dimensions with a renderable embedded source and a cold stage cache. Same-dimension Image
Size returns early. The registered command survives the unapplied-command test; missing module or failed
execution gives `None`, which becomes pass-through and can replace the cached smart surface. A changed
package with the same ID and params can also reuse old stages because the key lacks a package digest.
The compositor reads the saved smart surface. Ordinary ZIP save creates new PNGs of those pixels:
a thumbnail with **256-pixel** long-side bound, a reduced composite with **1,024-pixel** long-side bound,
and an optional full canvas. Full is off by default and must be requested for the FC leak. If full PNG
encoding fails, the writer reconciles the manifest with actual previews. If ZIP byte or entry limits
are exceeded, it independently removes the full entry and rewrites the manifest, leaving the reduced
preview. The leak is therefore possible even when the PNG itself was freshly encoded. Case C independently
tests a stale valid PNG.
plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:145, :164;
plugins-photocraft/crates/engine-core/src/filters.rs:234;
plugins-photocraft/crates/engine-core/src/cmd/image_cmds.rs:434, :470;
plugins-photocraft/crates/engine-core/src/canvas_geom.rs:401;
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:252, :619, :643, :684, :703;
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:51;
plugins-photocraft/crates/compose/src/content.rs:82; plugins-photocraft/crates/doc/src/lib.rs:882;
plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:118, :265;
plugins-photocraft/crates/io/src/lib.rs:1437, :1561;
plugins-photocraft/crates/format/src/store.rs:115, :705, :1150, :1221.

**New member names only** closes cold flattened reads of the new save when both legacy declarations
are absent. Use new fields *and* paths for protected pictures. Old fields pointing to new paths fail
canonical-name validation. FC gives “no full-size composite” at
plugins-filmcraft/crates/media/src/still/pcraft.rs:18. EC gives “no saved composite” at
plugins-effectcraft/crates/media/src/pcraft.rs:40 on a supported envelope. EC old rejects version `2`
earlier. This leaves warm decodes, existing proxies and the legacy-format layer route outside the fence.
An old typed editable writer can drop root or Smart-object fields and regenerate old members from retained
cache. Only the higher editable format floor stops that old writer before it can rewrite such a file.
plugins-photocraft/crates/format/src/manifest.rs:340; plugins-photocraft/crates/doc/src/lib.rs:702;
plugins-photocraft/crates/format/src/store.rs:324, :1150;
PC lock plugins-craft-libs/crates/pcraft-format/src/migrate.rs:25.

- **F1, producer.** For protected documents, omit both legacy composite declarations and entries, even
  when a protected rendition qualifies. Keep thumbnails UI-only. Start with zero footage for unqualified
  work. Publish a full rendition under a new field/path only if the exact saved canvas passes flat
  delivery preflight, including nested and baked dependencies. Do not run a guest on save to qualify.
  Enforce at native save/publication, including late ZIP omission and directory/recovery. The shared
  bundle writer's preview path allowlist needs explicit new-path support.
  plugins-photocraft/crates/io/src/lib.rs:1437; plugins-photocraft/crates/format/src/store.rs:1221, :1266;
  plugins-craft-libs/crates/pcraft-bundle/src/lib.rs:250, :478.
- **F2, reader and cache.** Bind trusted capture to the exact emitted document, final encoded member
  set and bytes, qualified layer caches, and current authority. Finalize the receipt after omissions.
  Preserve native-only legacy media after positive classification. Unknown or stale results can appear
  only as marked previews; final output must stop with the source reason. Propagate the decision through
  EC's layer path and both hosts' viewer, thumbnail, proxy and export. Before reuse across an unchanged
  stamp, verify content identity on the open actually supplying pixels and include the decision in cache
  keys. Require the same source evidence for proxy playback and queued exports; an attachment's path or
  sampled file record cannot supply it. A byte digest checks agreement with a receipt; proof of who
  vouched for the pixels comes from trusted capture.
  plugins-home/docs/system/plan/design/D34-cross-editor-footage.md:261, :300;
  plugins-home/docs/system/plan/design/D19-placement-record-r2.md:408.
- **F3, format.** Raise the editable format on first protected use and retain that floor after removal
  of the last placement, including recovery. The fence stops typed old resaves. FC's forward-compatible
  rendition route also needs F1's names.
  plugins-home/docs/system/plan/design/D34-cross-editor-footage.md:274;
  plugins-home/docs/system/plan/design/D19-placement-record-r2.md:613.

## Fixtures to run later

| Fixture | Cheapest wrong implementation it rejects |
|---|---|
| Fresh full and native-only control | Blanket refusal, or continuing to expose a legacy preview on qualified plugin saves. Compare viewer, thumbnail and output sentinel pixels under the pinned, repinned and proposed protected readers. |
| Late ZIP omission | Vouch before final ZIP decisions or treat reduced as full. Force the bounded-save seam, inspect final members, then also test a dangling full declaration, a truncated PNG and a damaged declared thumbnail. |
| Stale full injection | Treat full flag or ZIP CRC as current. Retain a valid earlier full PNG against changed layers; repeat with an old receipt that still matches only that PNG. |
| Real stale save and old rewrite | Remove full alone, qualify only visible direct placements, or let an older writer erase the fence. Use a cold missing-plugin resize with full requested and off; cover nested/baked input and the raised version floor after last placement removal. |
| Proxy preceding change | Key by proxy path alone, bake monitor proxy use into FC export, or bless old external pixels with today's record. Generate EC comp proxy, exercise FC still creation skip and manual attachment, and verify preview and export after change. |
| Equal-stamp warmed sinks | Assume same stamp or sampled identity proves currency. Replace with equal byte count and mtime, varying sampled bytes and middle-only bytes in separate runs. Exercise EC forced reload, FC Refresh Changed, forced relink and project reopen with originals and proxies. |
