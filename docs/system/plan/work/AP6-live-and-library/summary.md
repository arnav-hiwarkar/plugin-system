# AP6 · Live devices and a second photo library

13 December 2026 · Planning evidence only. 40 cases from public manuals, listings and press. No downloads, installs or execution. Access date 2026-12-13 for every row.

## Decision per host

**LoopCraft: no first-kit constraint reopens.** None of the 20 Ableton cases needs live note or audio work that [engine §11.6](../../../engine.md#116-live-audio-timing) cannot express. The 9 live-device cases (AB01–AB05, AB07, AB10–AB12) map to `note.effect` or `audio.instrument` with no host call in `process`. Two modulators (AB08, AB09) are `control-out@1`, where a value written in block N applies from N + 1. Max for Live documents one audio buffer of latency for `live.remote~`, which matches that rule (Cycling '74 reference, excerpt). The real gaps are in the saved document and the transport, not in the callback:

- AB05: `Transport` has no key or scale (`missing:transport-scale`).
- AB11, AB14: the study `Note` has no per-note expression curves (`missing:note-expression-curves`).
- AB12: no tuning table (`missing:host-tuning-table`).
- AB15: a Live API device edits clip notes while the set plays. In Craft this must be a separate session entry, because a processor makes no host calls ([kinds §2.5](../../../kinds.md)). That is a named loss by design, not a timing failure.

Live promises still depend on the unqualified live profile. engine.md already says so: "Keep the first qualification offline", and on web, "No live offer today". **Hypothesis**, not measured.

**LightCraft: no first-kit constraint reopens, but add one LightCraft format-gate rule.** CO05, importing a whole session into a catalog with its variants and adjustments, is the strongest case yet for `missing:cross-catalog.copy`. A1's LC060 already names that gap. document-api.md:103 remaps keys on import. Saved links bind the document lineage. Nothing says what happens to a package's `Scope::Library` store, or to links from the source library, when items cross libraries. This is decision-changing observation (b) in a narrow form. It does not touch the first kit, because LightCraft is not an initial live-write gate. EffectCraft and FilmCraft are ([persistence.md](../../../persistence.md), "initial live-write gates"). **Recommended rule:** treat a library import as a copy path. Remap placement ids and keep blobs. Source-library saved links resolve as missing, visibly. The package library store does not follow the items. No new identity scope.

Two smaller findings:

- **Measured.** A Capture One variant matches a LightCraft virtual copy: a separate `Photo` with `copy_of` (`plugins-lightcraft` 97d2fe48064c `crates/catalog/src/model.rs:407`). It is not a `Version` snapshot (`:320`). So album membership of one variant (CO03) already works through `MembershipPatch`.
- **Measured.** The nine catalog operations in [document-api §7.12](../../../document-api.md#712-catalog) cannot create that copy (CO01, `missing:catalog.copy_item`).

## Hard counterexample

AB20 is Divisions (Dillon Bastan, third-party press listing, excerpt). It generates notes live while the user draws and erases walls with the pointer. It fits Rule K as narrowed (X43): the walls are a `ui.inspector` canvas with pointer events, committed through `tx.set_placement_data` and read by `note.effect` from the next block. Ball display uses `telemetry@1` or `anim@1`. Rule K takes only key, text and IME input. Two named losses remain:

- any device-local key shortcuts;
- UI-to-DSP coupling finer than a block boundary and `ui.live.rate` (30 Hz).

Neither needs a guest on the audio thread to own input. **Unverified:** whether Divisions uses key shortcuts at all.

## Counts

Reproduce these by counting the `feasibility` (column 12) and `family` (column 4) values in [loopcraft.tsv](loopcraft.tsv) and [lightcraft.tsv](lightcraft.tsv).

| Host | paper | named loss | blocked | full reads | excerpts |
|---|---|---|---|---|---|
| LoopCraft (Ableton) | 12 | 8 | 0 | 11 | 9 |
| LightCraft (Capture One) | 10 | 8 | 2 | 0 | 20 |

| LoopCraft family | Cases | LightCraft family | Cases |
|---|---|---|---|
| live-note-transform | 7 | variant | 2 |
| clip-note-generate | 3 | variant-membership | 1 |
| modulation-mapping | 2 | library-scope | 1 |
| clip-note-transform | 1 | cross-library-merge | 1 |
| clip-note-expression | 1 | collection-structure | 2 |
| tuning | 1 | recipe-transfer | 2 |
| live-audio-capture | 1 | mask-recompute | 2 |
| live-device-edits-document | 1 | reference-match | 1 |
| live-note-generate-with-canvas | 1 | export | 1 |
| in-host-authoring | 1 | external-roundtrip | 2 |
| authored-tool-install | 1 | publish-network | 1 |
| | | remote-review | 1 |
| | | capture-ingest | 1 |
| | | calibration | 1 |
| | | automation | 1 |

The 2 blocked cases are network (Rule 16): CO14 Capture One Live and CO17 SmugMug.

## What the FL Studio and Lightroom Classic studies miss

These families have no counterpart in the existing joins ([LoopCraft join](../../joins/loopcraft.tsv), [LightCraft join](../../joins/lightcraft.tsv)).

- **LoopCraft, new:** per-note expression stored in clips (AB14), tuning tables (AB12), host scale in the transport (AB05), a device that edits the document while playing (AB15), and in-host patch authoring (AB06).
- **LoopCraft, not new:** live note transforms and modulators. The join already has LP057 (Cthulhu) on `note.effect`, plus LFOTool and MidiShaper.
- **LightCraft, new:** cross-library merge (CO05, stronger than LC060); variant creation as an item copy (CO01); styles applied as their own layer (CO08, joins the existing `missing:layers@1`); flat-field calibration from a bound reference shot (CO19, `missing:pre-tone-linear-stage`, unverified); per-image mask recompute on style copy (CO10, CO11); and an outside scripting bridge (CO20).
- **LightCraft, not new:** tether ingest, external launch, network publish and collection hierarchy. A1 already names them (`missing:tether.ingest`, `missing:external.launch`, `missing:network.publish`, `missing:source.hierarchy`).

## Overlap with the product tables

**Measured** against the 2,400 names in `target/research/selected-products.tsv`, lowercased with parenthetical vendors removed.

- **LoopCraft:** 0 of 20 exact names. Seven cases reuse AP2's ten LoopCraft candidates (Random, Arpeggiator, Chord, Note Length, Scale, Seed, Euclidean). That is the inherited sample, not an overlap with the selected studies.
- **LightCraft:** 0 of 20 exact strings. Two cases are product identities by hand:
  - CO16, the Helicon Focus plugin, is the same product as LC087 *Helicon Focus*.
  - CO17, the SmugMug plugin, is the same vendor and function as LC102 *SmugMug Publish Plugin* on another host.

  Both are controls. That makes 2 of 20, under AP2's limit of 3 of 10.

## Seams

LightCraft seams are the A1 `LC-xx` rows at `plugins-lightcraft` 97d2fe48064c. **Measured:** I checked 9 symbols in that revision with `git --no-lazy-fetch show`:

- `Photo` :10, `Version` :320, `copy_of` :407 and `Album.parent` :739 in `model.rs`;
- `edit_copy` in `convert.rs:391`, `Filter` in `query.rs:21` and `import_batch_done` in `import.rs:115`;
- `library_dir_of` in `files.rs:207`, `render_cached` in `pipeline/src/lib.rs:816`, `CommandSpec` in `cmd.rs:61` and `revalidate_add` in `job.rs:136`.

For reference, the upstream `work/main/lightcraft` HEAD is 178a2549a0ab, which I did not use. LoopCraft has no checkout. Its seams cite the study revision ecb7062 and are marked unverified.

## Could not verify

- support.captureone.com refuses automated fetches (HTTP 403). Every Capture One row comes from search-index excerpts, and some come from Capture One's own blog.
- Ableton's third-party MIDI Tools help page also returned 403 this run. AP2 read it in full on the same day.
- The Ableton Max for Live device descriptions for Note Echo, MPE Control and Expression Control are excerpts from the manual or release notes.
- Whether Live 12 Scale follows the clip scale (AB05) is unverified.
- The Divisions behavior comes from third-party press.
- Whether LightCraft's stage list has a scene-linear slot before tone (CO19) is unchecked.
- Every test in both tables is a **hypothesis**. No case ran.
