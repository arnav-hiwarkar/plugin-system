# AL1 · EffectCraft adapter lines

**Measured, 2026-12-13 UTC.** Archived API 3 EffectCraft has **5,038 handwritten non-test Rust lines** including document projection and edits. The clean upstream loader has **349 lines**. **X7 is inconclusive.** Six old native mappings range from 13 to 91 lines per seam. The 2,500-line cap still needs a production count. [Counting scope](../../00-spine.md#10-what-each-app-does) · [Limit, line 284](../../limits.md#15-packages-tools-and-text) · [S2 lines 23–37](S2-core-challenge.md#x7--recount-from-the-seam-tables) · [W8 X7](W8-implementation-order.md#x7--recover-the-filmcraft-budget-without-cutting-a-writer) · [RW8 finding 5, lines 84–92](RW8-review.md)

## Measured files and source roles

In the table, `p/` is `crates/plugin/src/`, `e/` is `crates/engine/src/` and `u/` is `crates/ui-egui/src/`. Source numbers are line numbers at the given revision.

| Revision | Path | Lines | Source role |
| --- | --- | ---: | --- |
| `fd39adc29` | `p/data_only.rs` | 116 | Preset and LUT validation and registration, 15–111 |
| `fd39adc29` | `p/effects.rs` | 916 | Raster registration at 37, `RenderHost` at 402, `CoreHost` at 559, `RasterHost` at 615, `TimeReadsHost` at 667, `SceneHost` at 689 and `HeldRender` at 973 |
| `fd39adc29` | `p/forms.rs` | 49 | Pending forms and replies, 11–58 |
| `fd39adc29` | `p/gate.rs` | 479 | `SessionHost` at 69, `CoreHost` at 259, `TimeReadsHost` at 379, `DocHost` at 403 and frame/audio jobs at 451–544 |
| `fd39adc29` | `p/hooks.rs` | 138 | Read-only `CoreHost` and `TimeReadsHost` at 43–137, save/export and other hooks at 139–165 |
| `fd39adc29` | `p/lib.rs` | 22 | Module declarations and re-exports |
| `fd39adc29` | `p/locale.rs` | 29 | Locale normalization and session broadcast, 6–33 |
| `fd39adc29` | `p/manage.rs` | 526 | Profile, lifecycle, commands and task wiring, `AppAdapter` at 99 and management actions at 289–317 |
| `fd39adc29` | `p/panels.rs` | 1,078 | Gestures, forwarding `Remote` host traits, panel and controls slots, 129–1,086 |
| `fd39adc29` | `p/presets.rs` | 64 | Native user preset bridge at 50 |
| `fd39adc29` | `p/stamp.rs` | 20 | Folder stamp at 4 |
| `fd39adc29` | `p/viewer.rs` | 217 | Native viewer and tool bridge at 66 |
| `fd39adc29` | `e/docs.rs` | 654 | Schema, nodes, keys, reads and catalogue, 86–748 |
| `fd39adc29` | `e/docs/edit.rs` | 730 | Native document edits at 646–788. `e/docs.rs:19` declares it |
| `fd39adc29` | `u/panels/plugin_store.rs` | 203 | **Outside the total.** Manager window shell and actions at 103–223. Already uses kit `Model` and `ui::show` |
| `c365cc90aa69` | `p/lib.rs` | 70 | Loader and preview at 47–115 |
| `c365cc90aa69` | `p/wasm.rs` | 279 | Wasm runtime, ABI, fuel and pixel transfer at 22–349 |
| `c365cc90aa69` | `p/tests.rs` | excluded | Test file |

**Measured / source.** The archive plugin crate is **3,654 lines**. Adding `e/docs.rs` gives **4,308**, and its `edit.rs` child brings the total to **5,038**. The chapter's 4,357 plugin and 1,538 projection lines match raw file lengths. `manage.rs`, forms and locale total **604 lines**. The separate manager UI shell adds **203 lines**. `manage.rs` also holds native startup and registration, so its total is a mixed cost. The clean pin runs the superseded loader and lacks the archive's app host ports. It cannot price a second app. [Archive design, lines 1895–1928](../../adapter.md#12-effectcrafts-adapter-on-this-design) · [Architecture scope](../../../architecture.md)

## Measured seam samples and X7

**Measured lines / source mapping.** Each range is unique and covers a recognizable native mapping. These are partial API 3 paths. The paper prices the complete API 4 seam, including its new proof obligations.

| EffectCraft seam | Source at `fd39adc29` | Measured / S2 lines |
| --- | --- | ---: |
| E-06 M · Render clock projection | `p/effects.rs:349–373` | 24 / 35 |
| E-07 L · Key projection, keyframe construction and neighbour repair | `e/docs.rs:563–615`, `e/docs/edit.rs:141–194` | 91 / 55 |
| E-21 L · Layer resolution and placement | `p/effects.rs:430–440,552–556` | 15 / 55 |
| E-22 L · Temporal source and parameter reads | `p/effects.rs:441–445,530–539` | 13 / 55 |
| E-23 M · Native mask inputs and coverage | `p/effects.rs:446–494` | 47 / 35 |
| E-28 L · Native auxiliary lookup and sampling | `p/effects.rs:495–529,713–734` | 54 / 55 |

**Measured.** The M samples average **35.5 lines/seam** and L samples **43.25 lines/seam**. Keyframes exceed the paper allowance by **36 lines** and predate stable key and cue IDs. [EC seam sizes](../joins/seams.tsv) · [FC seam sizes](W06-filmcraft-seams.tsv)

**Hypothesis using measured cuts.** Credit the kit the entire cost of forms, locale and folder stamps (**98 lines**), management wrappers (**22**, `p/manage.rs:289–317`), `RenderHost` core calls and `HeldRender` (**183**, `p/effects.rs:559–614,972–1148`), `Sampled` and `Driver` candidates (**263**, `p/effects.rs:128–338,805–876`), and panel gestures, forwarding and queues (**378**, `p/panels.rs:129–424,451–599`). Also remove dedicated withheld scene code (**40**, `p/effects.rs:540–547,689–702,735–758`). This leaves **4,054 lines**, or **98.9 lines per listed seam** across all 41 EC desktop sites, including sites the archive never implemented. Dropping the remaining manage, panel, viewer and hook lines, including native call sites, gives **2,495 lines**, or **60.9 per listed seam**. [Kit helpers, lines 748–766](../../adapter.md#31-helpers)

**Paper / source.** API 4 puts management UI, locale, forms, scheduling, guarded output and shared sampling and dispatch in the kit. Hosts supply native mounts and routes. X60 adds digest blocks at bind, admission, cache fill and sink handoff. X61 adds qualified decoder routing. X35 needs `Plugin(PlaceId)`. The archive has `Plugin(SlotId)` at `crates/ui-egui/src/dock.rs:59`. The clean pin's `PanelKind` at line 17 has no plugin variant. The cost of these changes is unverified. [API 4 budget notes](../../adapter.md#11-the-22-apps) · [X60, line 1335](../../permissions.md#changing-profiles-and-removing-installations) · [X61, line 423](../../engine.md#34-verification-and-unpacking)

**X7 open.** S2 projects EC **2,260** and FC **2,515 lines** at **35/M**, **55/L** and **200 unassigned lines**. The samples support those rates as a starting hypothesis. The archive aggregate challenges the totals. At **80 lines/L seam**, FilmCraft would reach **3,440 lines**, **940 above** the cap. It needs a mean of **54.6 lines/L seam** at the same M and shared assumptions. To decide X7, count each L2 production site once, including F-27, F-29, F-30 and F-43, plus any unassigned wiring. [S2 arithmetic](S2-core-challenge.md#x7--recount-from-the-seam-tables) · [W8 count and writer sites](W8-implementation-order.md#x7--recover-the-filmcraft-budget-without-cutting-a-writer)

## Reproduce

**Measured.** From `plugins-home`, build with `cargo build -j 3 --manifest-path tools/xtask/Cargo.toml`. Extract each table path, including `p/tests.rs`, with `git -C ../plugins-effectcraft --no-lazy-fetch show <rev>:<path>` to `~/.cache/al1-1213/<rev>/<path>`. Keep the UI control under its own `src` root. Pass the two archived `src` roots together and the clean plugin root separately to `tools/xtask/target/debug/xtask adapter-lines <dir>...`. For range counts, concatenate the listed `sed -n` line ranges into one scratch `.rs` file per row, then count that directory. Use only the selected source files to reproduce these scopes.

The tool counts physical Rust lines. It skips blanks, comments, exact `#[cfg(test)]` modules, `tests.rs`, `tests/`, `examples/` and files with `@generated`. It counts a test-gated module declaration as excluded and does not resolve a separate source file through `mod` or `#[path]`. The caller selects the scope and keeps the conformance subject out of it. Formatting and Clippy passed. Nextest passed **36/36** tests, including the two counter fixtures. `xtask joins docs` was byte-identical at **7,281 bytes** before and after.
