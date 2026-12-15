# D34 · Footage across editors: no stale result through a sibling

> **Integrator note (Fable, 15 December 2026).** Task W2 (Opus 5.5 High, Mac), written 07:27 UTC. Can a sibling editor
> deliver a PhotoCraft result that PhotoCraft itself would refuse? Yes, in both. Checked on receipt: no private paths,
> line lengths, links. Spot check by Fable: FilmCraft's still reader takes the composite and checks only
> `is_full_composite` (`plugins-filmcraft/crates/media/src/still/pcraft.rs:17-20`). Its rule F3 (manifest 2 when a
> plugin placement exists) conflicts with [D08 revision 2](D08-photocraft-r2.md), which keeps manifest 1. Astra
> decides in A8. No reviewer is assigned yet. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task W2 · pins: EffectCraft (EC) `212e73e0a0af`, FilmCraft (FC) `9a5b06ca4b9f`, PhotoCraft (PC)
`f488dbacd4bb`; craft-doc as locked: EC `842aedc3b7fd` (`plugins-effectcraft/Cargo.lock:1431`), FC `9ed0b22e4e41`
(`plugins-filmcraft/Cargo.lock:1756`), PC `a7dccb62a088`; design inputs at plugins-home `931edee`; D25 draft (A6).
Draft, not reviewed; source reading only. Nothing was built or run. Library files were read from the local
plugins-craft-libs mirror with `git --no-lazy-fetch`; every object needed was present, none was fetched.
Library citations read `craft-libs@<rev> <path>:<line>`. `[O]` observed in code, `[I]` inferred, `[P]` proposal.

## 0. Answers in brief

- **Links.** At these pins one editor reads another's document as footage in exactly one family: EC and FC
  read `.pcraft` ZIP bundles through craft-doc. EC reads the stored composite (full or 1024 px preview), or
  per-layer saved pixels including a smart object's `cache`. FC reads only the stored full-size composite.
  No editor reads `.fcproj` or `.ecproj` as a rendered source. Other links are ordinary rendered files.
- **A sibling can deliver what the producer would refuse.** Yes, in both. PC writes its preview and full
  composite from `SmartObject.cache` on every save, with no re-render and no provenance. EC and FC deliver those
  bytes to the viewer and to export with no check. Under D08's proposed preflight PC itself would stop an
  export of the same pixels.
- **Versions.** Old EC fails closed (offline). Old FC reads a newer manifest's full composite (newer=true at
  `9ed0b22e4e41`) and delivers it if the envelope still parses. Any EC that adopts a library at or after
  `9ed0b22e4e41` does the same, and also accepts the 1024 px preview.
- **Rule.** A composite member that any shipped reader delivers is written only when the producer vouches for
  it, i.e. only when PC's own export preflight would pass. A new `footage` receipt binds the vouch to the
  BLAKE3 of the composite entry and of the manifest's `document` bytes. Readers deliver *current* only on a
  matching receipt. Placement documents take manifest 2 so that old PC cannot resave them.
- **A6-O1: true under named conditions** (§8). Old FC ingests a newer composite and delivers it stale when
  three conditions hold: PC wrote `full_composite`, the newer envelope still parses, and the cache behind it
  was not current. The same delivery already happens today with manifest 1. The objection is about the
  producer writing unvouched pixels, not about the version.

## 1. Link map at the pins

### 1.1 PhotoCraft document into EffectCraft

- **Footage (whole document).** Sniffed by extension or by craft-doc
  (`plugins-effectcraft/crates/media/src/pcraft.rs:18`).
  Probe and decode take `craft_doc::renditions` and pick the first `Composite`
  (`plugins-effectcraft/crates/media/src/pcraft.rs:33-41,56-63,106-113`). In craft-doc that is
  `m.full_composite.or(m.composite)` (`craft-libs@842aedc3b7fd crates/doc/src/pcraft.rs:164`). The
  `is_full_composite` flag (`craft-libs@842aedc3b7fd crates/doc/src/lib.rs:208`) is not consulted. With the PC default
  (full composite off: `plugins-photocraft/crates/engine-core/src/prefs.rs:807`) EC gets the **1024 px preview**.
  At import it warns once that the composite is smaller than the canvas
  (`plugins-effectcraft/crates/engine/src/cmd/file.rs:389-397`). It does not warn on reload or render.
  Reads the stored composite; never re-renders.
- **Layered import (composition).** `craft_doc::outline`
  (`plugins-effectcraft/crates/engine/src/interchange/pcraft_import.rs:60`)
  builds one footage item per `raster | text | shape | smart` layer (`:134`). It skips any other kind with a
  warning (`:151`) and adds one blanket warning that the import uses saved pixels (`:111`).
- **Layer footage (per layer).** `craft_doc::pcraft_layer_rgba`
  (`plugins-effectcraft/crates/media/src/pcraft.rs:117-126`):
  for `raster` it reads the surface, and for `text | shape | smart` the saved **rendered cache**
  (`craft-libs@842aedc3b7fd crates/doc/src/pcraft_pixels.rs:128-131`). Smart filter records are not read
  (`LayerP`/`ContentP` at `:320-346` have no filter fields). It applies the layer mask
  (`plugins-effectcraft/crates/media/src/pcraft.rs:132-146`) and drops blend, filter mask and adjustment layers.
- **Unknown content.** Manifest newer than 1: `TooNew` on every route at `842aedc3b7fd`
  (`craft-libs@842aedc3b7fd crates/doc/src/pcraft.rs:136,161`). Unknown layer kind: skipped with a warning (layered),
  `Ok(None)` → "has no saved pixels" error (layer footage). Unknown JSON members and ZIP entries are ignored
  (serde without `deny_unknown_fields`; only named entries are read). A directory-form bundle is not read
  (`craft-libs@842aedc3b7fd crates/doc/src/pcraft.rs:3`).

### 1.2 PhotoCraft document into FilmCraft

- **Still media.** `plugins-filmcraft/crates/media/src/still.rs:72-73` →
  `plugins-filmcraft/crates/media/src/still/pcraft.rs:16-31`:
  `craft_doc::rendition(.., Composite, ..)` and keep it **only if** `is_full_composite`, else `Unsupported`
  ("Export it as a PNG in PhotoCraft…", `:18-20`). It decodes the PNG, converts document-space samples to sRGB
  and makes a `StillSource` (`plugins-filmcraft/crates/media/src/still.rs:253`). There is no layer route and
  no re-render. FC builds craft-doc without `pcraft-pixels` (`plugins-filmcraft/crates/media/Cargo.toml:14`).
- **Unknown content.** At `9ed0b22e4e41` `renditions` calls `read_with_items(.., newer = true)`
  (`craft-libs@9ed0b22e4e41 crates/doc/src/pcraft.rs:171`). A manifest newer than 1 is read when its envelope
  parses. The envelope requires a string `generator`, any `document`, and preview members that name the
  canonical entries (`:97-108,150-158`); otherwise `TooNew` (`:144-147`). Unknown members are ignored.
  PNG size is not checked against the canvas (`craft-libs@9ed0b22e4e41 crates/doc/src/lib.rs:207-211`).

### 1.3 Everything else

- **PC places another `.pcraft` as smart-object contents.** `decode_source` opens it as a document
  (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:69`), and `flattened_source` composites the child
  with its saved caches (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:222`). That is the
  nested case R08 item 2 traced. The child's caches are used without refresh, as in §2.
- **Layered exports reimported.** PC writes PSD/PSB with smart filter records dropped and cache pixels kept
  (D08 §3, `plugins-photocraft/crates/io/src/smart_map/export.rs:325,364-371` as cited there). EC reads PSD through
  `effectcraft-psd` (`plugins-effectcraft/crates/media/src/layered.rs:1`) and FC through craft-psd
  (`plugins-filmcraft/crates/media/src/still.rs:66-67`). Both see plain pixels and cannot tell a bake from a
  pass-through. ORA and PDF follow the same pattern (D08 §3 rows).
- **EC composition into FC.** There is no live reader. EC renders a file, FC reads it as media and refreshes it
  when it is overwritten (`plugins-filmcraft/crates/engine/src/media_watch.rs:1-5`). EC interchange export
  (`plugins-effectcraft/crates/interchange/src/export.rs:253-254`) writes an FC-readable timeline whose clips name
  the original media paths, including `.pcraft`. That re-enters §1.2.
- **FC sequence into EC or PC.** No reader at these pins: the only hits for `fcproj`/`ecproj` across the three
  apps' sources are their own formats (searched `plugins-*/crates/*/src`). FC locks `craft-ecproj-format`
  (`plugins-filmcraft/Cargo.lock:1837`) only transitively, through craft-doc.
- **Dynamic-link style round trips.** None exist. Every link is file-based.

## 2. A PhotoCraft document with a live plugin smart filter

### 2.1 What is stored, who writes it, when

Each item: what is stored · who writes it and when · whether it can be older than the document's state.

- `SmartFilter{command, params,…}` record · every save, verbatim
  (`plugins-photocraft/crates/format/src/manifest.rs:350`) · no, it is the state.
- `SmartObject.cache` tiles · the last refresh in a session; saved as is (`manifest.rs:351`) and reused on open
  without re-render (`plugins-photocraft/crates/format/src/convert.rs:601`) · **yes** (see below).
- `thumb.png`, 256 px · every save, `photocraft_compose::thumbnail`
  (`plugins-photocraft/crates/io/src/lib.rs:1439`) · always matches the cache.
- `composite/preview.png`, 1024 px · every save (`plugins-photocraft/crates/io/src/lib.rs:1442`) · always
  matches the cache.
- `composite/full.png` and member `full_composite` · saves with the preference on (default off), up to
  2^26 px (`plugins-photocraft/crates/io/src/lib.rs:1388,1446-1447,1561-1564`); silently left out on an encode
  error (`plugins-photocraft/crates/format/src/store.rs:115-118,703-708`) · always matches the cache.

2^26 = 67,108,864 px, an 8192 × 8192 canvas (arithmetic). All three previews composite through
`layer.surface()`, which for a smart object returns `cache` (`plugins-photocraft/crates/compose/src/content.rs:286`).
They are written in the same ZIP as the manifest, so they always match the cache. They never show a fresh
render of the filter.

**The cache can be stale against the record [O]:**
- **Pass-through.** `plugin.run` is always registered, so a missing or failing plugin is not listed as
  unapplied (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:684-701`). Its `None` result
  becomes `cur.clone()` (`:252-256`) and is stored under the filter's own stage key (`:643`). Image Size,
  rotation, transform and profile conversion then re-render and replace the cache silently (D08 §2.2).
- **Changed build.** The stage key hashes `params` but not package identity (D08 §2.3 (a)). A changed plugin
  build with the same params hits A's stage in-process, or writes B's pixels under A's record after a restart.
- **Baked on an unrenderable source.** `add_smart_filter_in` filters the cache itself (D08 §2.2).
- **Old resave.** Not possible today, because there is no newer format. Under the design see §3 case C.
- **Disabled plugin [I].** Treated as missing: D08 §2.2 states that missing is as quiet as failing. I did not
  trace the disable path itself (§9 item 1).

### 2.2 Following the bytes

**FilmCraft, keys in order.** Media file path → `MediaClip.last_read` FileRecord {size, mtime, fingerprint}
(`plugins-filmcraft/crates/engine/src/media_watch.rs:14-18`, `plugins-filmcraft/crates/engine/src/relink.rs:35-59`)
→ `rendition` (`craft-libs@9ed0b22e4e41 crates/doc/src/lib.rs:383`) → manifest member `full_composite` → ZIP
entry `composite/full.png` →
`is_full_composite` → PNG decode with embedded ICC → `StillSource{frame: Arc<VideoFrame>}`
(`plugins-filmcraft/crates/media/src/still.rs:253-261`), held by the media pool for the path. The viewer and the
export both read that source. A proxy, if one exists, is keyed by the same FileRecord
(`plugins-filmcraft/crates/project/src/item.rs:241-244`) and is skipped when stale
(`plugins-filmcraft/crates/engine/src/media_pool.rs:319`). FC checks nothing about the document's content state,
because no such key exists. The `full_composite` member says which entry the pixels came from. It says
nothing about whether they are valid (`craft-libs@9ed0b22e4e41 crates/doc/src/lib.rs:207-211`).

**EffectCraft, keys in order.** Footage path → `FileStamp::Native{len, modified}`
(`plugins-effectcraft/crates/render/src/reads.rs:21,33-35`) → pool `decode_still`
(`plugins-effectcraft/crates/media/src/pool.rs:1793-1822`) → `layered::decode`
(`plugins-effectcraft/crates/media/src/layered.rs:83-84`) →
either `renditions` → `full_composite` or else `composite` member → PNG, or (layer footage) `outline` + layer
index path (`plugins-effectcraft/crates/media/src/pcraft.rs:65-87`) → `content.cache` tile hashes → zstd tiles
checked against BLAKE3 (`craft-libs@842aedc3b7fd crates/doc/src/pcraft_pixels.rs:276-289`). The result goes into the LRU
frame cache keyed by path, then the layer cache, then disk cache entries that carry the read files' stamps
(`plugins-effectcraft/crates/render/src/disk_cache/entry_files.rs:164`). It reaches the viewer and the render queue
through the same `FootageSource`. The tile hashes prove that the cache bytes are intact. They prove nothing
about whether the cache is current.

**Answer.** Yes. Take an RGB document with a smart object whose `plugin.run` filter went to pass-through after
Image Size and was then saved. FC (full composite on) and EC (any setting) show and export the unfiltered
picture as an ordinary still. EC layer footage delivers the same stale `cache`. Under D08 §3's preflight rule
("each `ext.filter` placement must be Ready or a qualified rendition, otherwise the export stops"), PC would
refuse to export that picture. Its own save would still write it into `composite/*.png`, because D08 lists
native previews as a "frozen" consumer without preflight.

## 3. Versions

Assumed new format, per D19 H3 and D08 P3: manifest 2 whenever a Craft placement exists, placement records,
and a `rendition` chain digest on the smart object. "Old" means these pins. "New library" means craft-doc at
or after `9ed0b22e4e41`. `pcraft.rs` has the same blob at `9ed0b22e4e41`, `a7dccb62a088` and `51a9d4eea55d`, so
every newer rev reads newer renditions (commit `731688aa3`).

**A. Old reader, new file (manifest 2).**
- EC today: `TooNew` on footage, layered import and layer footage
  (`craft-libs@842aedc3b7fd crates/doc/src/pcraft.rs:136,161`). The item goes offline with a decode error
  (`plugins-effectcraft/crates/media/src/pcraft.rs:36`). This fails closed. R19 D12 is confirmed.
- FC today: reads the envelope. If `full_composite` is named, it delivers the PNG, current or not. If it is
  omitted, the error is "no full-size composite"; its advice is wrong for a refused document. If the envelope
  changed, the error is `TooNew`.
- EC after adopting the new library: the footage route behaves like FC's, **and** falls back to the 1024 px
  `composite` member. Layered import and layer footage still give `TooNew` (strict `read`, `:116-118`). So
  D25's step "omit `full_composite`" alone still lets EC deliver the stale preview.

**B. New reader, old file (manifest 1, no receipt).** Today's readers deliver it exactly as at the pins. Under
§6 the reader cannot tell current from stale without a receipt. It classifies the file through
`pcraft_document` (`craft-libs@9ed0b22e4e41 crates/doc/src/lib.rs:437`, a head read without payloads). If no
`smart_filters[].command` is outside the native set, the file is legacy-current. If a `plugin.run` or `ext.*`
command appears, the file is *unknown*: show it marked, and refuse it in final export.

**C. File resaved by an old PhotoCraft that dropped the rendition.** Under the conditional bump, a document
with a Craft placement is manifest 2. Old PC refuses to open it (`plugins-photocraft/crates/format/src/store.rs:324`,
`craft-libs@842aedc3b7fd crates/pcraft-format/src/migrate.rs:25-27`), so it cannot resave it. The case remains for
manifest-1 documents that carry unknown siblings (R08 item 3). Old PC drops unknown members:
`ContentM::Smart` has no catch-all (`plugins-photocraft/crates/format/src/manifest.rs:340-356`), and the envelope
is rebuilt from the model (`plugins-photocraft/crates/format/src/store.rs:1150-1153`).
An unknown `ext.filter` command is unapplied, so the cache is kept, or scaled by `restore_unrendered`. The
old PC regenerates all previews from it. Old FC and old EC deliver that output as current. New readers find
no receipt and classify the file as unknown (case B).

**D. Plugin missing on this machine.** Neither EC nor FC runs PC's smart filters, so the consumer machine's
plugin set changes nothing at the pins. What matters is the producer machine at save time. If the plugin was
missing there, the cache is either the last good render (correct but unproved) or a pass-through (stale).
Today they are indistinguishable. Under §6 the producer vouches only for a qualified rendition. A new
consumer still applies current policy to the package digests in the receipt (D20 §8 "Policy").

## 4. Reverse and sibling links, same questions

- **PC → PSD/PSB/ORA/PDF → EC/FC.** The exporter reads the document only and does not re-render
  (`plugins-photocraft/crates/io/src/lib.rs:1395-1500`). A stale cache becomes baked pixels with no record. It
  is safe only if PC's export preflight (D08 §3, D21 §3 PhotoCraft) covers every one of these writers. Readers
  cannot recover it later.
- **EC render → FC media.** FC re-reads when size or mtime changes. A render receipt (D21) would be the
  carrier. Today FC trusts the file.
- **EC interchange → FC.** Timeline only. Media resolve to the original files, so §1.2 and §6 apply per file.
- **PC nested `.pcraft` smart object.** It is a footage reader inside PC (§1.3). The same rule must hold
  there: the child's receipt, or the parent marks the smart object unverified (D25 "nested imports"). The
  SOURCE_CACHE is keyed by bytes (`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:102-119`), so a
  verdict cached with the decode must be keyed the same way.
- **Proxies and optimized media.** FC proxies are invalidated by FileRecord (`item.rs:241`). A proxy of a
  `.pcraft` still inherits its source's verdict when it is made. It must carry that verdict and the receipt
  digests, or else be treated as unknown. EC has no PhotoCraft proxy route; its local copies
  (`plugins-effectcraft/crates/media/src/localize.rs:172-187`) are keyed by size and mtime.

## 5. Watching for change

- **EC.** A watcher thread stamps the watched footage (len, mtime) every **2 s** while EC is in front and
  every **10 s** otherwise (`plugins-effectcraft/crates/engine/src/footage/footage_reload.rs:413-416`). Default
  `nonSequence` covers `.pcraft` (`plugins-effectcraft/crates/engine/src/settings/prefs/sections.rs:175`). A changed
  stamp re-probes, calls `forget` on the media pool (sources, LRU frames) and empties the layer cache
  (`footage_reload.rs:340-369`, `plugins-effectcraft/crates/media/src/pool.rs:942-950`). Disk cache entries are checked
  against the stamp on use (`entry_files.rs:164`). It never hashes content. A same-size replacement with a
  restored mtime keeps the old decode in every cache.
- **FC.** "Automatically refresh growing files" defaults on, every **60 s** and on return to the front
  (`plugins-filmcraft/crates/engine/src/settings/schema.rs:486-488`,
  `plugins-filmcraft/crates/engine/src/autosave.rs:346`).
  A changed stamp re-opens the file and swaps the pool source; the item then records a new FileRecord with a
  head/tail fingerprint (`relink.rs:35-59`), which marks proxies stale. The decoded still is cached in the
  `StillSource` until the swap. The fingerprint covers the head and tail spans only (`FINGERPRINT_SPAN`), not
  the whole file.
- **Across the change.** Neither editor stores anything about PC's document state. A later PC save
  re-derives everything from the new file. The danger is not a missed change but a change to a picture that
  was already stale. Latency is at most one interval: 2 s, 10 s or 60 s (arithmetic from defaults).

## 6. Design: what the footage link must carry

### 6.1 The smallest rule (three parts)

**F1, producer, no unvouched legacy member.** A PhotoCraft save names `composite` and `full_composite`
(and writes their entries) only when every live plugin placement that reaches the canvas is Ready from a render
in this session or is a qualified rendition (D08 §2.3). That is exactly when PC's own export preflight would
pass for a flat export of the same canvas. Otherwise it omits both members and entries. The 256 px
`thumbnail` may stay as a UI preview. Readers must never use it as footage, and none does at these pins
(`plugins-effectcraft/crates/media/src/pcraft.rs:38` filters to `Composite`).

**F2, producer, receipt.** With each vouched composite write a new envelope member, ignored by old readers:

```text
footage: { v: 1, producer: <generator>, document: <blake3 of the raw `document` JSON bytes as written>,
           members: { "composite/full.png": <blake3 of entry bytes>, "composite/preview.png": <blake3> },
           placements: [ { placement, package, state: ready | qualified } ],
           caches: { <layer id>: qualified } }      // smart layers whose saved cache may be read directly
```

The `document` digest covers tile hashes, smart filter records and caches, so it binds the vouch to this
exact state. The member digests bind it to the exact pixels. `caches` covers EC's layer route, which reads
`content.cache` and never sees a composite.

**F3, manifest 2 exactly when a Craft placement exists** (R19 D12 asked for this). Old PC then cannot open
and resave such documents (§3 C), so the old-producer and old-consumer chain cannot form for them.

### 6.2 Reader verdicts and where they land

- **Current:** the receipt is present, `v` is known, the `document` digest equals BLAKE3 of the raw slice
  read, the member digest equals BLAKE3 of the entry bytes actually decoded, and no listed package is denied
  by current policy. Deliver.
- **Stale:** a receipt is present but a digest differs. Refuse: offline with a reason naming the document.
- **Unknown:** no receipt, and the file holds a non-native smart filter command (§3 B), or the receipt's `v`
  is unknown. Viewer: marked unverified. Final export: stop and name the source, unless the user adopts it as
  an explicit bake (D20 §8).
- **Legacy-current:** no receipt and only native commands. Deliver as today.

Landing points:
- craft-doc `pcraft.rs`: `Envelope` gains `footage`. `renditions` computes the verdict where it reads the
  entry (`craft-libs@9ed0b22e4e41 crates/doc/src/pcraft.rs:179-183`). `Rendition` gains `verdict`, a sibling of
  `is_full_composite`. `pcraft_layer_rgba` returns a per-layer verdict from `caches`
  (`craft-libs@842aedc3b7fd crates/doc/src/pcraft_pixels.rs:128-131`). This is one change for every reader, but each
  app gets it only by bumping its pin.
- FC: `plugins-filmcraft/crates/media/src/still/pcraft.rs:17-20` maps the verdict to the still's state; FC
  export preflight refuses stale or unknown.
- EC: `plugins-effectcraft/crates/media/src/pcraft.rs:33-41` (stop falling back to an unvouched preview),
  `:117-126` (layer footage), `plugins-effectcraft/crates/engine/src/interchange/pcraft_import.rs:134` (layered
  import marks unknown smart layers), and the render queue preflight.
- PC: the nested source at `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:222`.
- Every cache keeps working on file stamps. The verdict is computed at decode, so a re-read after a stamp
  change re-judges the file.

### 6.3 What older consumers do with it

The `footage` member is ignored, because serde skips unknown members. Old FC sees a composite only when it is
vouched, so it gets current pixels or "no full-size composite"; it fails closed. Old EC gives `TooNew` on
manifest 2 (offline). On a manifest-1 file without vouched members it gives "no saved composite". The residual
is a manifest-1 document with legacy `plugin.run` filters, resaved by an old PC and read by an old consumer.
That chain is today's behaviour, and nothing written now can reach it.

### 6.4 Cheapest wrong implementations F2 must reject

1. **A boolean** (`composite_current: true`) or trusting `full_composite` presence or `is_full_composite`.
   Fixture: keep the manifest and replace `composite/full.png` with another valid PNG. It must read *stale*.
2. **A composite digest only.** Fixture: change one layer (new tile hash), re-zip, and carry the old
   composite and old receipt forward. It must read *stale* through the `document` digest.
3. **Version as validity** (manifest 2 ⇒ trusted). Fixture: a manifest-2 file whose placement state is
   `missing` with an unqualified cache. F1 must omit the members, and FC must refuse.
4. **The file stamp as currency.** Out of scope for F2. Still test that a same-size, mtime-restored
   replacement is re-judged after an explicit Reload.

Cost: two BLAKE3 passes over at most a 256 MiB manifest and a 256 MiB entry (craft-doc defaults,
`craft-libs@9ed0b22e4e41 crates/doc/src/lib.rs:179`). At an assumed 1 to 3 GB/s single-thread BLAKE3 that is
about 0.2 to 0.5 s worst case per decode (estimate). Typical manifests are small.

### 6.5 Should the producer ever write a composite it cannot vouch for?

No, not into any member a shipped reader delivers (`composite`, `full_composite`; EC uses `composite` today).
It writes nothing there and records in the manifest why it omitted them (placement and state), so PC's own UI
and new readers can explain. If the last appearance should travel for reference, put it under a new member
that only new readers read, with a receipt whose state is `unverified`. New readers may show it only as a
marked stale preview, never in an export (D04 r2 "stale preview only where it is marked", D21 §3 PhotoCraft
"omit affected components and report why"). D25 goes further: omit even with a private proof until D20
qualifies. I agree for the first release. F1 adds the `composite` member, which D25 does not name.

## 7. Fixtures, with the first failing step today

Base for all three: RGB/8 512 × 512 PC document; a smart object over a PNG gradient with a red sentinel; one
plugin smart filter that inverts (D08 SF-1); full-size composite preference **on**. Expected: FC shows the
inverted picture, or refuses.

**W2-F1: plugin disabled.**
1. Save with the plugin enabled. FC imports it and shows the inverted image. Correct.
2. Disable the plugin and restart PC. Open the file: the cache is shown, which is correct and unproved.
3. Run Image › Image Size at 100 %, or any re-render trigger (D08 §2.2). **First failing step:** the cache
   is replaced by a pass-through with no state recorded (`rendering.rs:252-256,643`; `refresh_layer` proceeds
   at `:684-689`). [I] for "disabled", see §9 item 1.
4. Save. `composite/full.png` is the un-inverted gradient (`io/src/lib.rs:1446`).
5. In FC, refresh (≤ 60 s) or import. `still/pcraft.rs:17-18` accepts it, the viewer shows it un-inverted, and
   File › Export writes it. EC footage does the same (`media/src/pcraft.rs:35-39`).
- Without step 3, FC delivers the last enabled render. It is right by luck, and no reader can tell.

**W2-F2: plugin replaced by another build (B adds +0.1).**
1. Save with A. Install B with the same entry and params. Restart PC and open the file.
2. Trigger a re-render. **First failing step:** the stage key lacks package identity (D08 §2.3 (a)), so the
   cache becomes B's pixels under A's record with no marker. Within one process, the stage cache may instead
   return A's stage for B.
3. Save, then FC refresh. FC delivers B's picture as current, and EC footage and layer footage do too.
- Without a re-render, FC delivers A's picture while B is installed. PC under D08 would call this "changed"
  (unverified). FC cannot know.

**W2-F3: resaved by an older PhotoCraft (design build, then pinned build).**
1. The design PC saves a manifest-1 document that carries `rendition` (no Craft placement, R08 item 3 shape).
   Alternatively a manifest-2 document; then step 2 already fails closed with `TooNew`
   (`plugins-photocraft/crates/format/src/store.rs:324`).
2. Pinned PC `f488dbacd4bb` opens it. `rendition` drops silently (`manifest.rs:340-356`). Image Size keeps a
   scaled cache through `restore_unrendered` for an unknown command, or re-renders a pass-through for a
   `plugin.run` record.
3. Save. **First failing step:** the pinned PC writes `full_composite` from that cache with no record that it is
   unverified (`io/src/lib.rs:1446`, `store.rs:279-293`).
4. FC `9ed0b22e4e41` (any manifest version) delivers it to the viewer and export.
- Proposed check: under F1–F3, step 2 is impossible for Craft documents. For the manifest-1 shape a new FC
  reads *unknown* and its export stops.

## 8. Verdict on A6-O1

**True under named conditions.** An older FC ingests a newer PC composite and can deliver it stale when all
of these hold:
- (a) the file names `full_composite`. The PC preference is off by default, so this needs an explicit choice
  or an automation parameter (`plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:118`);
- (b) the newer envelope still parses at `9ed0b22e4e41`: a string `generator`, canonical preview paths;
- (c) the cache behind the composite is not current: pass-through, changed build, bake, or old resave.

**Deciding observation.** `craft-libs@9ed0b22e4e41 crates/doc/src/pcraft.rs:171` reads newer manifests on the
rendition route (commit `731688aa3`, "read the renditions of a file saved by a newer version"), and
`plugins-filmcraft/crates/media/src/still/pcraft.rs:18` checks only `is_full_composite`, which records where the
bytes came from and not whether they are valid (`lib.rs:207-211`). The version difference is not the cause.
FC delivers the same stale picture from a manifest-1 file today. EC at its pin fails closed on version but
delivers stale pixels from manifest 1, and adopting the newer library extends that to newer files, preview
included.

**Withdrawal condition.** The objection can be withdrawn once F1 is in the producer, and an installed test of
W2-F1/F2 against unmodified FC `9a5b06ca4b9f` and EC `212e73e0a0af` shows "no full-size composite" or
offline, never the stale picture.

## 9. Open items and requested investigations

1. **Disabled versus missing (W2-F1 step 3).** Trace what `plugin.run` returns for a disabled (not
   uninstalled) plugin at PC `f488dbacd4bb`, and whether disabling triggers a refresh by itself.
2. **Old FC refusal text.** "Export it as a PNG in PhotoCraft" sends the user to an export that F1/D08 will
   refuse. Decide whether the producer also writes a human-readable reason that the new reader shows, and what
   old FC users see. Old FC cannot be changed.
3. **Installed proof across pins.** Build the three fixtures as real bundles (ZIP), using EC's 1024 px preview
   fallback as a fourth arm. Run them against unmodified EC and FC binaries; record viewer and export bytes.
   This is the D25 W2 acceptance "Trace v2 ±full PNG to sink" made executable.

Not traced: PSD/ORA/PDF reimport pixel paths beyond D08's rows; FC proxy jobs for stills; the launcher or
home thumbnails (they read `thumb.png`, which is a preview, not footage, under F1).
