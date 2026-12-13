# P16 · FigCraft FG062 converted under X66 and X67

**Writer P16 (Opus High), 13 December 2026, 19:00–19:20 UTC.** Proposal only, not committed. Only FG062 changed. Every other line of [figcraft.tsv](figcraft.tsv) equals the installed join (diff: 2 changed lines, one row). [gates-figcraft.tsv](gates-figcraft.tsv) proposes gates **FG1/FG-C1** (canvas and prototype player) and **FG2/FG-C1** (SVG, PNG and the native file), hash **`5bcbf5e5ba63c1a3`**, reviews RB54-fg-review.md and RB55-fg-review.md. FG-C1 is the rule this row defines for cached geometry on a collaborative, component-based host.

**Answer.** Yes. The template carries over in one round, with three FigCraft changes:

- The cached inputs are **resolved** inputs. They are a main component's values as each instance resolves them, plus the frame bounds that auto layout gives the generator.
- **Edit origin is an edit class.** Every walk step and every fixed witness runs once as a local command and once as a peer batch.
- **FigCraft's two host-owned caches compare document nodes**, not placement records. The adapter must turn every record change into a change of the owner node, and the row tests that on the canvas and in the player.

The probe passes the reference on all 8 draws. Each of 13 named wrong implementations, including both hard counterexamples, fails all 8 draws.

## Why FG062

FG062 is Blobs: a seeded closed organic shape (`vector.generator`, status `paper`, in the A1 sample). Per [kinds.md `vector.generator@1`](../../../kinds.md) it "may read the frame bounds it fills", so its output depends on layout. On FigCraft that frame can sit inside a main component, under auto layout, edited by two people. Every edit class the brief names therefore reaches one placement:

- main component edits;
- instance overrides;
- the instance's own size;
- remote edits.

Rejected candidates:

- **FG107 (warp).** A command that writes a new native path once (saved "New native path, original unchanged"). The host caches no plugin output.
- **FG043 (connector).** A command too. For `element.object` connectors, the host re-evaluates the anchored geometry "with no entry call" ([apps/figcraft.md §4](../../../apps/figcraft.md)). No plugin result is cached there either.
- **FG061 (text on path).** It needs `missing:text.path`.
- **FG065 (raster generator).** It would duplicate the pixel template without the layout dependency.

## What the source says (plugins-figcraft `3edf3755897f`)

All rows are **source**. E, R, S and U stand for `crates/engine/src`, `crates/render/src`, `crates/svg/src` and `crates/ui-egui/src`.

| Fact | Where |
|---|---|
| Instance layers are real nodes copied from the main. Each copy records its `source` and its override groups. When a main changes, every instance is rebuilt and its overrides are re-applied. The override groups include `size`, `padding`, `gap` and `resizing`. An instance's own resizing is its own. Plugin parameters have **no** override group today. | E/assets/components.rs:1–34 |
| Main-to-instance propagation runs in `sync_after_edit`, called by `normalize` after every local command. | E/assets/components/patch.rs:17. E/derived.rs:29,97 |
| A peer's batch enters through `client.receive(m, &EngineRecompute)`, which runs `normalize`. It is then installed by `apply_remote`, which swaps the whole document, bumps `revision` and leaves undo history alone. No command runs, so the command path (`guard::run`, `normalize_edit`) and its events are skipped. | E/sharing/live/sync.rs:281,316. E/sharing/collab.rs:17–23. E/sharing/live/events.rs:109–129. E/session/exec.rs:174–194 |
| In a live session Undo is per user (`client.undo`). `collab.diff` refuses "undo" because of that. | E/sharing/live/sync.rs:159. E/sharing/collab.rs:39–41 |
| The canvas keeps its last image. It redraws only the areas of nodes for which `doc.changed_ids(&last.doc)` reports a change, and a page-level change forces a full redraw. The comparison is between nodes. | R/retained.rs:1–7,296,478–499,705 |
| The prototype player works on its own copy of the document and copies the editor's document whenever it changes. It keeps a whole-frame texture while `same_picture` holds. `same_picture` compares variables, styles, profile, images, ancestors and subtree **nodes**. A responsive prototype re-runs layout on the player's copy. | U/present.rs:1–16,146–159. U/present/actions.rs:509–535. E/cmd/proto.rs:314 |
| Auto layout gives fill children the remaining main-axis space. | crates/layout/src/lib.rs:501–525,674 |
| File export projects `for_export` and dispatches by format. SVG writes `width`, `height` and `viewBox` from the export bounds. Numbers are rounded half away from zero to 0.001 by `num`. The importer is `import_svg`. | E/cmd/file.rs:393–399. S/lib.rs:108,1429–1431. S/import.rs:791 |
| A PNG export renders `area_pixels` = ceil(side × scale − 1e-6). An sRGB document gets an `sRGB` chunk with intent 0 right after IHDR. Display P3 gets `iCCP` and `cICP` instead. | R/lib.rs:552,689,727 |
| Native save and load go through `save_bytes_with_versions` and `load_bytes_with_versions`. | crates/format/src/lib.rs:578,618 |

**Consequence (source → hypothesis).** Two caches can go stale. The adapter's plugin result cache is the obvious one. FigCraft's host-owned caches are the second, because placements live "in a typed extension section of the native document keyed by document-local owner node" ([apps/figcraft.md §6](../../../apps/figcraft.md)). A seed edit, or a randomness override, that changes only the record changes no node. `changed_ids` and `same_picture` would then reuse the old picture. This is the FigCraft form of CV8's host-owned cache. The row catches it on the canvas and player sinks (wrong 4 below).

## The four decisions the brief asked for

1. **Remote edits are an edit class.** Every walk step carries a drawn origin: the local editor or a second editor in the same live session, with at least two of each. Every fixed witness runs once from each origin. A peer edit arrives through `Client::receive` and `apply_remote`, which skips the command path. A cache refreshed only by local commands therefore serves the old blob (hard counterexample 2, wrong 2).
2. **Main edits and instance overrides are separate classes.**
   - Four main component edits (seed, randomness, S width, gap) reach every instance that does not override them.
   - Two instance overrides on I1 (randomness, S size) reach I1 only.
   - P's width is the instances' own size.
   - I1 overrides randomness at baseline but not S size. A main S-width edit therefore reaches I1 until the S-size override is set, and again after it is undone.
   - I2 never overrides anything, so every main edit is visible through I2.
3. **Sinks.** Six are credited:
   - the canvas (`Retained::render`);
   - the prototype player (own copy, responsive off);
   - SVG export;
   - PNG export;
   - the native file reopened in a fresh process with the package (re-evaluation);
   - the native file reopened without the package (saved fallback).

   Each is restored and walked on its own.
4. **Written fields.** Every field FigCraft's own readers consume is bound:
   - **SVG:** root `width`, `height` and `viewBox`, and every path number. They are compared with B rounded by `num`, and `import_svg` must read them back.
   - **PNG:** IHDR width and height from `area_pixels`, 8-bit RGBA, the `sRGB` chunk with intent 0, no `iCCP`, and decoded pixels.
   - **Native file:** the placement record fields (seed, randomness and I1's override) and the fallback paths of every instance. They are checked by reopening without the package.

## The row (summary; the row text is normative)

**Oracle B (Blobs v1).** For frame bounds w × h, seed s, randomness r and 9 anchors:

- u_j is the top 53 bits of mix(s ⊕ mix(j+1)), divided by 2⁵³.
- The radius factor is ρ_j = 1 − r·u_j.
- Anchor P_j is (w/2 + 0.36·w·ρ_j·cos θ_j, h/2 + 0.36·h·ρ_j·sin θ_j), with θ_j = 2πj/9.
- The handles are P_j ± (P_{j+1} − P_{j−1})/6.

Every control point lies in [0.02, 0.98] of the frame, so the output stays inside the bounds. Instance resolution follows FigCraft's own sync. A cold bypass run must show every S and G at the bounds the row computes.

**Six fixed cases:**

1. The worked fixture: three G frames, anchor 0 in each, and an anchor of I1 past the centre.
2. A peer sets the main seed to 8. All three anchors move. A cache keyed on I1's own overrides fails.
3. A local S-size override of 64 inside I1. I1 only.
4. A peer sets the gap to 20. All three G frames change, and the player shows the same I1 and I2.
5. SVG, PNG and native file fields, and the reopen without the package.
6. Randomness 1.6 is accepted. 2.5 and −0.25 are refused.

**Held clause.** It carries:

- the draw and its seven admission rules;
- the closed list of seven classes plus the edit origin, and the held inputs;
- the six sinks with source references;
- the fixed witnesses: endpoints, ±1, ±2 and ±3 steps, and refusals, each from both origins;
- five covering-array states;
- the prime, warm hit and walk;
- Undo by the editor who made the last step, then a third value;
- the return pass;
- the comparators, compositor and receipts.

**Credited ranges.**

- Randomness 0 to 2. Values above 1 make radius factors negative, which is the geometric form of the "negative channel" in X67 (11) and (13).
- Seed: the full 64-bit range.
- S width and I1's S-size override: 8 to 120.
- Gap: 0 to 40.
- P width: 240 to 640.

Every endpoint is a fixed witness.

**Seams.** The original six are kept. Five existing seams are added, each needed by the walk:

- FG-02 (`layout_frame`): fill bounds.
- FG-03 (`grouped`): undo.
- FG-04 (`PluginData`): collaborative record sync.
- FG-08 (`owning_instance`): instance resolution.
- FG-29 (`merge_fields`): remote merge.

None was dropped. Symbols that have no seam ID are cited inline in the row (`apply_remote`, `Retained`, `same_picture`, `num`, `import_svg`, `area_pixels`).

## Feasibility witness (measured)

**Probe.** `~/.cache/p16-1213/probe/src/main.rs`:

- dependency-free Rust, no comments, SHA-256 `6c4d24ec945ef2824b2d5f6de7608e6a5416dce61fa1ebc99da91de4a97ec359`;
- built with `cargo build --release --offline -j 3` under `~/.cache/p16-1213`;
- has its own SHA-256 implementation; `p16probe selftest` checks it against the "abc" vector.

**Outputs.**

| Command | File | SHA-256 |
|---|---|---|
| `p16probe witness` | `~/.cache/p16-1213/witness.txt` | `620d93f6…a636d0f5` |
| `p16probe all` | `all.txt` | `df0250b7…d47ca0` |
| `p16probe fixture` | `fixture.txt` (the case numbers) | `ed0e1a6c…308743` |

The probe's mix function is SplitMix64. It stands in for the kit hash, which does not exist at the clean kit pin `7c9c70be34e1` (**hypothesis** that admission rates carry over).

**First admitted draw (draw seed 1613, admitted after 16 tries).** Every drawn value:

| Class | Baseline | Walk | Third |
|---|---|---|---|
| main seed | `0x35b6de1131894bfa` | `0x74e993a298166d86` | `0x8030affe54aef744` |
| main randomness | 0.575513 | 1.074468 | 1.407208 |
| main S width | 44.732006 | 92.725103 | 32.147292 |
| main gap | 12.693365 | 4.775810 | 18.853882 |
| I1 randomness override | 1.881654 | 1.108745 | 1.588593 |
| I1 S size override | none | 67.525905 | 57.283532 |
| P width | 523.185190 | 365.780842 | 428.601214 |

**Walk order and origins:** I1 randomness (local), main seed (local), I1 S size (remote), main randomness (remote), main gap (remote), P width (local), main S width (remote).

**Baseline requests.**

| Placement | Origin | Bounds | Request SHA-256 |
|---|---|---|---|
| M | (93.925371, −168.25) | 238.574629 × 96 | `cdba5414…711f85` |
| I1 | (−631.074629, −288.25) | 441.759819 × 96 | `c3a07bb3…d36b54` |
| I2 | (−631.074629, −152.25) | 441.759819 × 96 | `4eb37bf2…91a545` |

I1's radius factors run from −0.740233 to 0.883298. SVG anchor 0 of I1 is (311.203, 60). The PNG header is 1047 × 512 with sRGB.

**Admission at this draw.** All 448 one-edit transitions change B by at least **5.455081 units** on the canvas set and on the player and export set. Each of the following also passes admission: every fixed witness, the ±1, ±2 and ±3 steps from the baseline and from all five covering-array states, the Undo-then-third step and every return step.

**The other seven draws.**

- Draw seeds: 1614 to 1620.
- Tries to admit each: 4 to 17.
- Smallest transition change: 1.525 to 4.573 units.

About 7% of raw draws are admitted. In a sample of 2,000, the rejections were mostly reduced-grid randomness, values too close together and origin balance.

**Covering array.** `p16probe witness` confirms that rows 1111000, 1100110, 1010101, 0101111 and 0011011, together with the all-zero baseline, give every pair of the seven classes all four value pairs. The columns are distinct 3-subsets of {1…5}.

**Case numbers.** `p16probe fixture` prints the case 1–6 numbers in the row. One check by hand: M's anchor 0 is x = 84.5 + 124 + 0.36·248·0.767404 = 277.0146. The probe gives 277.013809, and the difference is rounding of u0 in the hand check.

## Wrong implementations (measured over the eight draws)

`p16probe <name>` exits 0 for `reference` and 1 for each wrong one. `p16probe all` exits 0: the reference passes all 8 draws with 20,496 compared steps and 49,898 warm hits, and every wrong implementation fails all 8.

| # | Wrong implementation | Class | First failing step on draw 1613 |
|---|---|---|---|
| 1 | **Instance cache keyed on the instance's own overrides and bounds, not on the main's values** (hard counterexample) | key omits main revision | canvas, fixed main seed 0 (local): off by 162.76 units |
| 2 | **Cache invalidated only by local commands** (hard counterexample) | remote edit missed | canvas, fixed main seed 0 (**remote**): off by 162.76 |
| 3 | Cache keyed on parameters but not frame bounds (P04/P06's cache missing its upstream plane, adapted: layout is the upstream input) | stale cache | canvas, fixed S width 8: off by 28.70 |
| 4 | Canvas and player reuse keyed on node fields while records live outside the node (FigCraft's `changed_ids` and `same_picture`) | host-owned cache | canvas, fixed main seed 0: off by 162.76 |
| 5 | Instance ignores its randomness override | override leak | canvas first delivery: off by 181.89 |
| 6 | Cache keyed on history depth (restored by Undo) | Undo collision | canvas, second fixed witness: off by 153.80 |
| 7 | Radius factor floored at 0 | out-of-range clamp | first delivery: off by 120.21 |
| 8 | Randomness clamped to 1 | out-of-range clamp | first delivery: off by 122.77 |
| 9 | Guest rounds coordinates to 0.01 | rounding grid | first delivery: off by 0.004994 (tolerance 1e-3) |
| 10 | SVG writer truncates instead of rounding | written-file field | SVG first delivery: off by 0.001 (tolerance 5e-4) |
| 11 | PNG without the `sRGB` chunk | written-file header | PNG first delivery: header mismatch |
| 12 | Native fallback of instances written from the main's record | written-file field | native fallback first delivery: off by 181.89 |
| 13 | Player shows its previous picture on the first delivery after a restore | first delivery | player, restore before covering state 0: off by 204.23 |

**Walk-only ablation** (`P16_WALK_ONLY=1`, fixed witnesses and covering states removed; `walkonly.txt`, SHA-256 `91d07769…5ca0`):

- Twelve of the 13 still fail all 8 draws.
  - The two hard counterexamples fail in the walk itself: wrong 1 at the main seed step, wrong 2 at the first remote step.
  - Wrong 6 fails at the third value after Undo.
- **Wrong 13 passes all 8.** Without the extra per-sink restores, the player's first delivery has no earlier picture to lag behind. This supports the rule that the first delivery is compared after **every** restore (X67 (6)), not only once per sink.

The probe models geometry at every sink. The PNG and canvas pixel comparisons, and the codec bytes, are represented by geometry plus the header fields. Nothing was rasterized.

## MX1 class checklist

| MX1 class | Closed by | Residual |
|---|---|---|
| Known fixtures admit a lookup | Held draw after freeze, 8 draws, replay from recorded values (X65, X67 (4), (8)) | A lookup of cases 1–6 still fails the draws |
| Key omits a dependency | Closed list of 7 classes plus origin, walked on every sink. Wrongs 1, 2, 3 and 5 | Held inputs (variables, modes, motion, nested instances, other overrides) are uncredited |
| Partial refresh or one direction | ±1, ±2 and ±3 steps of each geometric class from the baseline and five covering states. Every control point of every G is compared. Wrong 4 covers record-only edits on the host-owned caches | Damage inside one anti-aliased pixel band is pixel-only and not modelled |
| Undo counter collision | Undo after every fixed witness, then Undo plus a third value. Wrong 6 | Redo and Undo of a peer's step on the peer's machine are not exercised separately |
| History boundaries or failed draft | Each edit is one native command or one peer batch. A refusal fails the step. The out-of-range refusals must store nothing | No failed-batch retry is tested |
| Damaged hit hidden by the final mix | Each sink compares the geometry its rasterizer or writer consumed, not only pixels. No mask follows G | — |
| Legal edit with no effect | Admission (1) and (2): more than 2e-3 and at least 0.5 units on every transition, on both sink sets | — |
| Value on the rounding grid | Randomness off the binary16 and 0.01 grids, and by effect. Admission (6) and (7). Case 1's 0.003809 and case 5's 308.388799 are fixed witnesses. Wrongs 9 and 10 | Errors below 1e-3 pass by design |
| Wrong arithmetic within tolerance | Tolerance 1e-3 against changes of at least 0.5. f32 coordinate storage is declared uncredited | Sub-tolerance arithmetic |
| Missing side, endpoint or boundary | Every credited endpoint is a fixed sample. Steps run in both directions. All four sides of G move under gap and width edits. Negative page coordinates for all instance anchors | Tile and band seams of the renderer are not exercised |
| Declaration stands in for consumption | Receipts bind the SHA-256 of the full resolved request. A cold bypass run checks the bounds | No read-capture runner (MX1 mechanism 4) |
| A guard ignores a field | Refusals must store nothing. The PNG header and SVG root are compared exactly. Wrong 11 | No writer refusal case |
| Wrong sink or missing positive run | Six sinks, each restored. Receipts name the sink and backend. No other sink's hit counts. Wrong 13 | Clipboard SVG and PNG, PDF, Vector Drawable, FIG, Jam, Penpot and HTML prototype are uncredited |
| Header or canonical field unchecked | SVG width, height and viewBox. PNG IHDR and `sRGB`. Native records and fallback paths. Wrongs 10–12 | Display P3 files (`iCCP`, `cICP`) are held out |
| Operation outside the declared surface | Only `vector.generator` reading its frame bounds. Edits are host commands or peer batches | The placement override group and typed range refusal are adapter work |
| Obligations outside the row | Oracle, draw, admission, sinks, walk, comparators and receipts are in the held clause | — |
| No replayable joint witness | Eight admitted draws with every value in `witness.txt` | Kit hash stand-in |
| Ambiguous expectation or units | Document units at zoom 1. SVG units after `num`. PNG pixels at scale 2. Codes per channel | The resolution rule for a plugin parameter override is this row's choice |
| Fixtures cannot separate algorithms | Admission separates the binary16, 0.01-grid, clamp and truncation variants. Each wrong one fails | A blob algorithm outside those may coincide on some draws |

## Validation (measured, 19:15–19:17 UTC)

The joins and gates were copied to `~/.cache/p16-1213/plan/`, with this row installed in the copy. The prebuilt `tools/xtask/target/debug/xtask` was used and not rebuilt.

- **`joins docs <copy>/joins`** exits 0. Without a manifest it exits 1 ("converted rows need a gate manifest naming them").
- **Report changes against the installed run** are FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22. The figcraft summary line is unchanged (100, 50, 48, 2, 0, 0, 21, 92, 0).
- **`--hash figcraft FG062`** gives **`5bcbf5e5ba63c1a3`**.
- **`--gates figcraft`**:
  - exits 1 without reviews ("No such file");
  - exits 0 with two stand-in files containing `accept 5bcbf5e5ba63c1a3` in `<copy>/work/` (FG1/FG-C1 1, FG2/FG-C1 1);
  - exits 1 with one stand-in carrying a one-digit-changed hash ("does not accept").

  The stand-ins were deleted.
- **`seams <copy>/joins ..`** reports 780 verified.

## What is not verified (hypothesis)

- **Nothing ran in the app.** No app, guest, runner, renderer, codec or live session ran. The pixel tolerance (2 codes), the cold CPU render and the `import_svg` round trip rest on source reading, not on a run.
- **Adapter work that does not exist yet.** The row assumes:
  - the `vector.generator` slot;
  - placement records that sync per key (FG-04);
  - a new override group for placement parameters, re-applied by `sync_after_edit`;
  - a typed range refusal for randomness;
  - marking the owner node changed whenever its record changes.

  The owner or lead should confirm that an instance may override a placement parameter. FigCraft has no such group today (components.rs:11–20).
- **The player is credited with responsive mode off.** With responsive mode on, `respond` re-runs layout on the player's copy and the instances take the screen width (E/cmd/proto.rs:314). That would need the screen width as a player-only class. It is left uncredited.
- **The PNG codec.** The IHDR bit depth and colour type come from `craft_image_codecs` (craft-libs), which I did not read. They are inferred from `ChannelLayout::Rgba` and `to_rgba8` at R/lib.rs:647–651.
- **The kit hash.** The kit's 64-bit hash is not at the clean kit pin `7c9c70be34e1`. The probe uses SplitMix64.
- **My joins copy was taken at 19:15.** This proposal touches only figcraft.
