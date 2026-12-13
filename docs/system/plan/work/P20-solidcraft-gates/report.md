# P20 · SolidCraft SO121 as a gating row (SG1/SO-R1)

**13 December 2026, 20:15–20:40 UTC (`date -u`) · Claude Opus 5.5 (P20, writer) · proposal, not installed.** SolidCraft
source read only at `979804475607` (HEAD of `~/Projects/artCraft/work/main/solidcraft`, committed 2026-12-13 19:19 UTC)
with `git --no-lazy-fetch show`. No cargo ran in that checkout. The seams in `joins/seams.tsv` stay pinned at
`fbbba21c490a`. Every symbol cited here was read at `979804475607`. No SolidCraft build, guest or runner ran. The probe below is
a model of the host and guest, **paper** for the host and **measured** for the model.

Files: [solidcraft.tsv](solidcraft.tsv) (installed study with only SO121 changed, 12 columns, 101 lines),
[gates-solidcraft.tsv](gates-solidcraft.tsv) (`SG1/SO-R1	SO121	ac269ec101c69216	RB101-so-review.md,RB102-so-review.md`).

## Result

- **Converted on the first round from the checklist, in the model.** In the probe, the reference host with the reference guest
  passes the four fixed cases and all eight admitted draws. Each of **32 wrong implementations** (15 guests, 17
  hosts) fails **all eight** draws. Ablation: removing any one of 11 of the 13 clauses lets at least one named fault pass on all
  eight draws. The other two clauses (K3 warm hit and K4 walk) are redundant against this catalogue: every fault they catch also
  fails a later step that revisits the same class. They stay because X67 needs the receipted warm hit and the first-delivery
  comparison. **This is not a review result.** RB101 and RB102 have not judged the row.
- **The hard counterexample is credited.** A host that regenerates the right stock but rebinds the downstream hole to another
  face fails two clauses. It fails the file check if it saves anything but `F2:top`. It fails the hole check after reopen if it resolves by
  index (flip witness) or by nearest face to the saved pick (far witness). See "Hard counterexample".
- **The checklist found the row's shape, not its CAD faults.** Items 2–7 and 11 applied directly. Items 8–10 are pixel items with
  almost nothing to say here. Seven CAD fault classes are missing from the checklist (list at the end). The probe also found one
  fault in X67 itself: the **reverse-order return pass revisits the walk's own states**, so a cache keyed on "last changed
  parameter and its value" passes every reverse return. The row returns in walk order instead.
- **Validator:** accepts the row on a scratch copy. The report differs from the installed one only in two seam counts. Seams
  780 verified. `--gates solidcraft` fails without reviews and passes with two stand-in accepts (deleted). Hash
  `ac269ec101c69216`.

## Choice

I chose **SO121** (Stock Master: an enclosing cylinder around a prism that grows when the prism changes), because its output is one
native `Cylinder` feature (`document.rs:1559-1578`) that the host stores in the feature tree, regenerates from expressions, saves,
reopens, measures and exports. The other candidates were weaker. SO120 checks a volume once. SO147 is a parameter form with no
geometry. SO139 needs an assembly. SO058 needs drawings. SO121 is also the only one whose downstream features can bind to its faces by
persistent name, which is what the hard counterexample needs.

## Item 1 · Trace at `solidcraft@979804475607`

**Routes that change a cached input** (the inputs are the prism's lengths, the allowance and the axis):

| Route | Where | In the row |
|---|---|---|
| User parameter change, single or grouped (`changes: {…}`, all or nothing, rebuilt once) | `engine/src/cmd/parameters.rs:42-57`, `change_many` :608 | walk, prime, grouped step |
| Edit the Box feature's expression (`timeline.edit`) | `cmd/edit.rs:238` | class E (`w + E`) |
| Undo, Redo (one step each; a grouped step reports `undone_steps`) | `cmd/edit.rs:81,89`, `schema/edit.rs:108-142` (no step-count parameter) | step 8, step 10 |
| Checkpoint and restore (several steps in one command) | `cmd/edit.rs:105,111` | step 6, step 10 |
| Timeline marker (`timeline.rollback`, `roll_to`) | `cmd/edit.rs:175,180` | uncredited |
| Configuration rows (`config.activate`) | `cmd/config.rs:60`, `Document` configurations | uncredited, none in the fixture |
| Reopen | `file.open`; `Document::from_json` `document.rs:8454` | step 12 |
| Kernel switch (`rebuild_on_kernel`) | `engine/src/lib.rs:3758` | held at solidcore, uncredited |

**Caches and keys.**

- `EvalCache` (`doc/src/eval.rs:2420`) stores a feature's result by the whole model before it and by what it reads.
- `EvalKey` (`eval.rs:6111`) carries the keys `whole`, `reached`, `reads` and `relative`.
- `parameters.change` reports reuse as `restored`, "features whose earlier result for the same inputs was reused (e.g. a value set
  back)" (`parameters.rs:54-55`). This is the warm-hit receipt.
- The undo stack holds whole-document snapshots: `Session.undo`/`redo` (`lib.rs:1446-1447`), `Snapshot` (`lib.rs:949-957`).
- The plan cache for computed commands is `compute_commands` (`lib.rs:6627`, seam SO-05).

**Conversions.**

- Expressions are kept as text (`doc/src/expr.rs:25`). They evaluate in millimetres internally. A bare number takes the
  parameter's unit, or the expected unit (`expr.rs:1-9`). This is the inch fault.
- Parameters carry a unit string (`document.rs:35-45`). The design units default to `mm` (`document.rs:6882`, `7376`).
- STL writes the model's millimetre coordinates as f32 and skips facets that collapse in f32. The facet count is written after
  the loop. Normals are the normalised cross product of the winding (`io/src/lib.rs:1599-1629`, export branch `2482-2506`).
- The chord is set per export: `chord` in mm from 0.001 to 1000, or `quality` (`cmd/file.rs:245`).
- `file.insert_mesh` reads STL in `units` (default mm) and scales to mm (`cmd/file.rs:149`).

**History and reopen.**

- A Cylinder feature evaluates in `eval.rs:32646-32654`.
- `lineage::cylinder_tool` names its faces `side`, `bottom` and `top` (`doc/src/lineage.rs:705-731`). Box faces are `+x`, `-z` and
  so on (`lineage.rs:691`).
- A body without history gets `<body>:face:<k>` (`persistent_name.rs:71-72`).
- `FaceName` roles: `persistent_name.rs:56-112`. The face lookup is `name_lookup.rs:2086` `locate_owned_face` (SO-117).

**File fields read back on reopen** (`Document`, `document.rs:6859-6960`):

- `units`, `params` (`Param` name, expr, unit, `model`), `features` (order, `id`, `kind`, `param_names` :6217, `face_names`),
  `next_id`, `marker`.
- The Cylinder's `base`, `axis`, `radius`, `height` and `operation`.
- The Hole's `position: FacePick {pick, face}` (`document.rs:1761-1763`, `joints.rs:105`).
- STL: facet count, normals and vertices. The header text is written but not read back.

**Native comparison.** `solid.cylinder` (`cmd/features.rs:166`, `prim_cylinder` :2994) and `BoundingSolid` (box only,
`document.rs:2284`).

## The row in brief

The acceptance has four cases (C1–C4), one held clause and a null. It defines procedure P (steps 1–12), oracle R and four checks
(shape, STL, file, hole). The probe's clause labels map to the row as follows:

| Probe clause | Row text |
|---|---|
| K1 Insert | P(2): one undo step, byte-identical Undo and Redo |
| K2 Shape | shape check after insert, including the body list |
| K3 Warm hit | P(5): `restored` lists F2, bound to the document hash |
| K4 Walk | P(7) |
| K5 History | P(8): Undo, then a second value, then Redo refused |
| K6 Return | P(9): return in walk order |
| K7 File | file check |
| K8 Reopen | P(12): first evaluation, cross, flip and far edits, hole check |
| K9 STL fields | STL check: count, normals, closed and oriented |
| K10 STL geometry | STL check: vertices, chord and bbox in mm, and the reimport |
| K11 Refusal | P(1) |
| K12 Two designs | held: one mm and one inch design per draw |
| K13 History ops | P(8) Redo and Undo, P(10) grouped change, Undo, Redo, restore_checkpoint (X71 (a)) |

## Hard counterexample · topological naming

A host regenerates the right stock but rebinds the user's hole (F3, on the stock's top cap) to another face after an upstream
edit. Three variants:

| Wrong host | Saved name | Caught by | Why |
|---|---|---|---|
| Stores the top cap's index in area order (`F2:face:1`, Role::Index, `persistent_name.rs:104-105`) | `F2:face:1` | file check, and hole check at the flip witness | After reopen the height drops until 2h < r − 1 mm, so the cap outranks the side and index 1 becomes the bottom cap |
| Body without lineage: the guest returns a solid with no feature history | `Stock:face:1` | file check, and hole check at the flip witness | `<body>:face:<k>` is resolved by index (`persistent_name.rs:71-72`) |
| Writes `F2:top` but resolves by nearest face to the saved pick | `F2:top` | hole check at the far witness only | The height grows until the saved pick lies farther than r from the new top cap. The side is then nearer |
| Writes `F2:face:1` and resolves it stably to the top | `F2:face:1` | file check only | Every reopen edit looks right. The file is still wrong for the pinned reader, which resolves Role::Index from geometry |

All four catches happen **on save and reopen**: the file check reads the closed `document.json`, and the hole check runs after
the frozen file is reopened in an empty profile. The witnesses are fixed relative to each draw, so every draw issues them. Admission
requires side area above cap area at the start (2h > r + 1 mm), below it at the flip (2h < r − 1 mm), and the far value more than 2r + 0.5 mm above.

**Not covered:** a rebinding that happens only through a timeline marker move, a configuration switch or a split face
(`#[…]` qualifiers, `persistent_name.rs:125-131`). Those routes and qualifiers are uncredited.

## The checklist (MX3), item by item

| Item | Status | What it produced |
|---|---|---|
| 1 Trace | **applied** | The table above. It turned up the `restored` receipt, the Box model parameters, the bare-number unit rule, the STL millimetre writer, `restore_checkpoint`, and face naming by role versus by index. Every route and conversion in the row cites a trace entry. |
| 2 Scope | **applied** | Closed list of cached classes: w, d, h, E, plus the allowance and the axis per guest run. Held values: kernel, certify geometry, configurations, components and an unturned Box. Credited ranges are in the row. Uncredited: errors within tolerance, and faults needing three classes or adjacent edits. |
| 3 Admission | **applied, adapted** | "Changes the reference by more than twice the tolerance" became "changes r or height by more than 0.02 mm" (twice the 0.01 mm bbox tolerance). Bands, padding and reflection have no analogue. |
| 4 Draws and replay | **applied** | Eight draws, replayed from recorded values. The generator is specified below. |
| 5 Per-sink walk | **applied, one sink** | The sink is the evaluated model. The STL export is a written file (item 11), not a cached sink. The first evaluation after each step is compared. |
| 6 Reuse binding | **applied, adapted** | Reuse happens inside the host (`EvalCache`). The guest is not re-run on regeneration. The receipt binds the SHA-256 of `document.json` at each `restored` reply. |
| 7 History and return | **applied, changed** | Undo, then a different value (X67 (7)). The return pass runs in **walk order**, because the reverse order revisits walk states (see "Finding in X67"). |
| 8 Geometric and boundary witnesses | **not applicable** | No raster, tiles or padding. The CAD analogue, faces whose ranking changes with an edit, is covered by the flip and far witnesses, and has no checklist item. |
| 9 Value witnesses | **partly applicable** | Endpoints are fixed samples: lengths 2 and 40 mm, inch 0.08 and 1.5 in, allowance 0 and 2 mm, chord 0.005 and 0.2 mm. Reduced-precision levels: the STL is f32, and its vertex tolerance of 1e-4 mm covers f32 at 130 mm (ulp 7.6e-6 mm). No out-of-range plates: an out-of-range input is a refusal (P(1)). Ties: none stated. |
| 10 Two-point delivery | **not applicable** | No frames. The nearest analogue is model versus STL file: the STL check compares the file with R, not with the host's capture. |
| 11 Written files | **applied** | `document.json` fields consumed on reopen (feature order, kinds, ids, units, F3 face name) and every STL field: count, normals and vertices. The header text is declared uncredited. |
| X66 oracle inline | **applied** | R is in the row. Receipts are SHA-256 of `document.json`. The explicit draws are below. |
| X70 (1)–(7) | **partly** | Geometry symmetries: the three axes form a product with unit and undone role (see X71). Values: endpoints. Conversions: units, and STL f32 within 1e-4 mm. Cache tiers: `EvalCache` (states and changes). The disk and import tiers do not apply to a Box and a Cylinder. Positive control: paper, from this probe only. Catalogue: 32 mutants, each killed in all eight draws. |
| X71 | **applied** | See the next section. |

## X71

**(a) History is an axis.** The pinned host exposes `edit.undo` and `edit.redo` (one step each, no count parameter,
`schema/edit.rs:108,128`), grouped steps (`parameters.change` with `changes`, undone in one step, `UndoResult.undone_steps`
`schema/edit.rs:115-119`), and a several-step return in one command (`edit.checkpoint` and `edit.restore_checkpoint`,
`cmd/edit.rs:105,111`). The row issues all of them on credited classes:

- P(8) issues Undo, Redo, Undo, a second value, then a refused Redo.
- P(10) issues a grouped change, Undo, Redo and `restore_checkpoint`.

The first evaluation is compared after each. Three new probe mutants show each operation is needed: Redo serving the
stale model (`RedoStale`), a grouped change split into two undo steps (`GroupSplit`), and restore serving the stale model
(`CheckpointStale`). Each fails all eight draws, and two of them pass when K13 is removed.

Declared uncredited: Undo and Redo on w (w is primed, and admission keeps it off the last slot), history operations after reopen,
`timeline.rollback` and `edit.repeat`.

**(b) Interacting axes.** The axes are unit (2), box axis (3), undone role (cross or height class), walk order, chord and allowance.

- **Unit × axis × undone role is enumerated.** Draw i puts the mm design on axis i mod 3 and the inch design on axis (i+1) mod 3.
  Even i undoes the cross class in mm and the height class in inches; odd i the reverse. Over i = 0…7 all 12 combinations occur.
- **Unit × class and axis × class are enumerated.** Every design walks all four classes.
- **Not enumerated, declared uncredited:** chord × axis, chord × unit (one inch design per draw), allowance × axis, and
  walk order beyond the seeded permutation. A checker that factorises them would need the mesher traced. I did not trace it.

## Finding in X67 · the reverse return pass revisits walk states

After the walk, Undo, a second value of the last class, and a reverse-order return, every state after the first return step is a
prefix state of the walk. A host whose cache is also keyed by (last changed parameter, its value) gets full-key hits there, which are
correct, and never shows its stale entry. In the probe, mutant `ParamKey` passed every draw and every fixed case under the
reverse return. With the return in walk order, and the primed class w kept off the last slot, it fails all eight draws (K6 only). I
propose this as a one-line amendment: the return pass runs in an order whose intermediate states the walk never visited.

## Probe

`~/.cache/p20-1213/probe/` is a dependency-free Rust model, built with `cargo build --offline -j 3` under `TMPDIR` and a target
in that folder. It holds no code comments. SHA-256: `src/main.rs`
`49ffe628e4f615979e4fc38851eabe3d3a91a3c0a752e7b075492f6fa7046842`, `Cargo.toml`
`17d6eeb7f5550fc8a66e7eefad0875e6638680c6949cae2d7e2d5a40e72c074f`, output `probe-out.txt`
`ed4b32336dd02d60ade0fe55cd845007199e83381885f4126f80f0e84157dd5b`.

**What it models.**

- The host holds the document: units, user parameters, the E offset, features and ids. It has an undo and redo stack of whole
  documents, a checkpoint, and a cache keyed on the full parameter values and the plan.
- The Cylinder evaluates from an expression tree. A bare number takes the design unit.
- Face names follow the `persistent_name` forms. Area order puts the side first when 2πrh ≥ πr².
- Nearest-face resolution uses the saved pick point.
- The STL tessellator uses the fewest segments whose sagitta is at most the chord, writes f32 millimetres, and fans the caps.
- The runner implements P(1)–P(12) and the four checks literally. Two observables are abstracted: the shape check reads the
  modelled feature output, and the hole check reads the resolved face role and position instead of STL vertices.

**Generator (replayable from this report).**

- The generator is xorshift64 with shifts 13, 7, 17: `x ^= x << 13; x ^= x >> 7; x ^= x << 17`, returning x.
- Seed for draw i (0–7): `0x5c0d121300000001 + 0x9e3779b97f4a7c15 × (i + 1)` mod 2^64.
- A grid value on [lo, hi] with step s takes n = round((hi − lo) / s) and k = next() mod (n + 1). It returns lo + k·s, rounded
  to the step's decimals.
- Draw i fixes the mm axis as [X, Y, Z][i mod 3] and the inch axis as [X, Y, Z][(i + 1) mod 3]. It fixes each design's last class
  from the cross table (X→d, Y→h, Z→E) or the height table (X→E, Y→d, Z→h): even i gives mm the cross class and inches the height
  class, odd i the reverse.
- Then it loops: draw the mm design, then the inch design, from the same stream. It stops when both are admitted.

**One design is drawn in this order.**

1. Three lengths w, d, h.
2. The prime value.
3. Three walk values for w, d, h.
4. A second value for a length class.
5. The cross value after reopen.
6. Two group values.

Lengths in steps 1–6 are on the mm grid of 0.001 in [2, 40], or the inch grid of 0.0001 in [0.08, 1.5].

7. Allowance on 0.001 in [0.1, 2].
8. Chord on 0.001 in [0.005, 0.2].
9. E walk value on 0.001 in [0.5, 10].
10. E second value on the same grid.
11. A Fisher–Yates shuffle of the three classes other than the last. For i = 2 then 1, j = next() mod (i + 1), swap. The last class
    is appended.

The walk values are (w, d, h, E). The second value is E's if the last class is E, otherwise the length drawn in step 4.

**Fixed witnesses.**

- With the cross class at its after-reopen value, R gives r and h. Then flip = floor((r/2 − 1) / unit / grid) × grid, and
  far = ceil((h + 2r + 1) / unit / grid) × grid, in the design's units.
- The cross class is d for X, h for Y and w for Z. The height class is w for X, d for Y and h for Z.

**Admission, in order** (a failure redraws both designs):

1. The three lengths differ pairwise by at least 0.5 mm.
2. The allowance is at least 0.1 mm.
3. The state sequence of P is built:
   1. baseline, prime, back;
   2. each walk step;
   3. Undo, Redo, Undo;
   4. the second value;
   4. the return in walk order;
   5. grouped, Undo, Redo, restore;
   6. reopen, cross, flip, far.

   w must not be the last class.
4. Every consecutive pair of states changes r or the height by more than 0.02 mm.
5. Every state has a height in [1.5, 130] mm and r at most 60 mm.
6. At baseline 2h > r + 1 mm.
7. At the flip 2h < r − 1 mm.
8. far − h after the cross edit > 2r + 0.5 mm.
9. No walk value of w equals the prime value, and the second value differs from the walked value.

**The eight admitted draws.** Field key:

- `user0` = (w, d, h) in design units.
- `a` = allowance in mm. `c` = chord in mm.
- `order` = class indices, w 0, d 1, h 2, E 3. `walk` = (w, d, h, E), E in mm.
- `undo_alt` = second value of the last class. `cross_val` = after-reopen cross value.
- `flip_val` and `far_val` are in design units. `group` = (cross class, height class).

```text
seed 0xfa448bcc7f4a7c16 tries 1
  Spec { unit: Mm, ax: X, user0: [39.861, 34.972, 29.851], a: 0.105, c: 0.016, prime_alt: 35.134, order: [3, 0, 2, 1], walk: [25.971, 8.056, 5.221, 5.446], undo_alt: 25.11, cross_val: 36.994, flip_val: 10.936, far_val: 88.607, group: [37.672, 9.679] }
  Spec { unit: In, ax: Y, user0: [1.062, 0.397, 0.7743], a: 0.954, c: 0.053, prime_alt: 0.5097, order: [0, 3, 2, 1], walk: [1.4095, 0.8351, 0.639, 6.956], undo_alt: 0.1267, cross_val: 0.6506, flip_val: 0.2907, far_val: 1.757, group: [0.2503, 0.1715] }
seed 0x987c0585fe94f82b tries 1
  Spec { unit: Mm, ax: Y, user0: [28.323, 36.989, 33.034], a: 0.336, c: 0.011, prime_alt: 20.397, order: [0, 3, 2, 1], walk: [3.582, 11.003, 7.0, 7.229], undo_alt: 17.058, cross_val: 27.293, flip_val: 9.001, far_val: 77.995, group: [25.582, 32.309] }
  Spec { unit: In, ax: Z, user0: [1.4213, 1.0005, 1.3407], a: 1.755, c: 0.191, prime_alt: 1.3975, order: [1, 2, 0, 3], walk: [1.1818, 1.4992, 1.4965, 2.034], undo_alt: 7.707, cross_val: 0.4977, flip_val: 0.2745, far_val: 2.6358, group: [1.1948, 1.1204] }
seed 0x36b37f3f7ddf7440 tries 2
  Spec { unit: Mm, ax: Z, user0: [34.013, 14.274, 12.519], a: 1.025, c: 0.112, prime_alt: 15.381, order: [1, 2, 0, 3], walk: [11.239, 9.813, 12.23, 8.905], undo_alt: 1.749, cross_val: 39.556, flip_val: 10.025, far_val: 57.622, group: [22.355, 36.349] }
  Spec { unit: In, ax: X, user0: [1.1412, 0.6317, 0.4311], a: 0.71, c: 0.07, prime_alt: 0.9812, order: [2, 1, 0, 3], walk: [0.2326, 0.6661, 0.9605, 7.794], undo_alt: 5.024, cross_val: 0.87, flip_val: 0.2173, far_val: 2.2075, group: [1.1292, 0.8519] }
seed 0xd4eaf8f8fd29f055 tries 1
  Spec { unit: Mm, ax: X, user0: [12.196, 17.827, 38.493], a: 1.291, c: 0.113, prime_alt: 3.803, order: [0, 2, 1, 3], walk: [31.799, 16.502, 39.338, 7.776], undo_alt: 1.681, cross_val: 15.276, flip_val: 9.998, far_val: 57.192, group: [31.279, 22.807] }
  Spec { unit: In, ax: Y, user0: [0.9647, 1.0972, 0.2199], a: 0.513, c: 0.11, prime_alt: 1.1974, order: [3, 1, 0, 2], walk: [0.9907, 1.0592, 0.6289, 2.245], undo_alt: 0.897, cross_val: 1.1982, flip_val: 0.3553, far_val: 2.7153, group: [0.7462, 0.8847] }
seed 0x732272b27c746c6a tries 1
  Spec { unit: Mm, ax: Y, user0: [36.29, 35.342, 14.385], a: 1.381, c: 0.165, prime_alt: 32.321, order: [1, 3, 0, 2], walk: [12.754, 20.739, 14.711, 2.526], undo_alt: 6.202, cross_val: 34.473, flip_val: 12.203, far_val: 89.158, group: [12.87, 19.16] }
  Spec { unit: In, ax: Z, user0: [0.8964, 0.3485, 0.7963], a: 0.241, c: 0.008, prime_alt: 0.6114, order: [1, 3, 0, 2], walk: [1.1753, 0.3979, 0.3385, 0.867], undo_alt: 0.1543, cross_val: 0.1612, flip_val: 0.0613, far_val: 1.2387, group: [1.3575, 0.8859] }
seed 0x1159ec6bfbbee87f tries 3
  Spec { unit: Mm, ax: Z, user0: [6.877, 12.849, 15.703], a: 0.596, c: 0.178, prime_alt: 24.566, order: [3, 1, 0, 2], walk: [20.564, 35.022, 14.413, 3.308], undo_alt: 27.123, cross_val: 33.923, flip_val: 8.366, far_val: 54.17, group: [10.987, 22.725] }
  Spec { unit: In, ax: X, user0: [1.0288, 0.7705, 1.2374], a: 1.599, c: 0.159, prime_alt: 0.5834, order: [2, 3, 0, 1], walk: [0.4359, 0.2286, 0.1943, 2.624], undo_alt: 0.8647, cross_val: 0.8541, flip_val: 0.3679, far_val: 2.6977, group: [0.6342, 0.0927] }
seed 0xaf9166257b096494 tries 1
  Spec { unit: Mm, ax: X, user0: [18.975, 23.465, 36.442], a: 0.28, c: 0.108, prime_alt: 27.725, order: [3, 2, 0, 1], walk: [29.804, 36.322, 39.392, 4.275], undo_alt: 20.558, cross_val: 3.727, flip_val: 8.298, far_val: 57.168, group: [11.207, 3.8] }
  Spec { unit: In, ax: Y, user0: [0.2116, 1.477, 0.9101], a: 1.409, c: 0.032, prime_alt: 1.228, order: [3, 2, 0, 1], walk: [0.4494, 0.8926, 1.258, 6.644], undo_alt: 1.0824, cross_val: 0.2201, flip_val: 0.0646, far_val: 1.9327, group: [0.7196, 0.1878] }
seed 0x4dc8dfdefa53e0a9 tries 4
  Spec { unit: Mm, ax: Y, user0: [13.011, 37.313, 5.803], a: 0.901, c: 0.142, prime_alt: 24.223, order: [2, 3, 0, 1], walk: [7.416, 21.427, 36.525, 1.343], undo_alt: 13.681, cross_val: 20.336, flip_val: 5.486, far_val: 64.258, group: [5.716, 29.889] }
  Spec { unit: In, ax: Z, user0: [1.1551, 0.6442, 0.7514], a: 1.266, c: 0.152, prime_alt: 0.7628, order: [2, 0, 1, 3], walk: [0.4215, 1.1664, 0.4615, 8.317], undo_alt: 9.887, cross_val: 0.7887, flip_val: 0.2401, far_val: 1.9089, group: [0.822, 0.9197] }
```

**Fixed cases** (reference host and guest, all pass, each admitted by the same rule except C1's allowance 0, which is the endpoint
witness):

| Case | Design | r₀ (mm) | Height (mm) | Base (mm) | Flip, far |
|---|---|---|---|---|---|
| C1 | mm, Z, w 6 d 8 h 12, a 0, c 0.2 | 5.000000000000 | 12 | (0, 0, −6) | h 2.201, 25.807 |
| C2 | C1 with a 0.5, order w h d E, E second 5, cross w 5 | 5.500000000000 | 12 | (0, 0, −6) | h 1.608, 23.434 |
| C3 | in, X, w 1.5 d 0.08 h 0.5 in, a 0.5 mm, c 0.01 | 6.930766361795 | 38.1 | (−19.05, 0, 0) | w 0.1162, 2.1619 in |
| C4 | mm, Y, w 2 d 40 h 30, a 2, c 0.005 | 17.033296378373 | 40 | (0, −20, 0) | d 9.762, 84.052 |

**Results.** All eight held draws give `fails={}` for the reference. The mutants:

```text
guest:Baked                  held 8/8  fixed 4/4  {K3WarmHit, K4Walk, K5History, K6Return, K8Reopen, K13HistoryOps}
guest:Inscribed              held 8/8  fixed 4/4  {K2Shape, K3WarmHit, K4Walk, K5History, K6Return, K8Reopen, K10StlGeometry, K13HistoryOps}
guest:OneDim                 held 8/8  fixed 4/4  {K2Shape, K3WarmHit, K4Walk, K5History, K6Return, K8Reopen, K10StlGeometry, K13HistoryOps}
guest:AlwaysZ                held 8/8  fixed 2/4  {K2Shape, K3WarmHit, K4Walk, K5History, K6Return, K8Reopen, K10StlGeometry, K13HistoryOps}
guest:HeightSwap             held 8/8  fixed 4/4  {K2Shape, K3WarmHit, K4Walk, K5History, K6Return, K8Reopen, K10StlGeometry, K13HistoryOps}
guest:UserParams             held 8/8  fixed 4/4  {K4Walk, K5History, K6Return, K13HistoryOps}
guest:BareAllowance          held 8/8  fixed 1/4  {K2Shape, K3WarmHit, K4Walk, K5History, K6Return, K8Reopen, K10StlGeometry, K13HistoryOps}
guest:NoAllowance            held 8/8  fixed 3/4  {K2Shape, K3WarmHit, K4Walk, K5History, K6Return, K8Reopen, K10StlGeometry, K13HistoryOps}
guest:Nudge                  held 8/8  fixed 4/4  {K2Shape, K3WarmHit, K4Walk, K5History, K6Return, K8Reopen, K13HistoryOps}
guest:Dumb                   held 8/8  fixed 4/4  {K7File, K8Reopen}
guest:Join                   held 8/8  fixed 4/4  {K2Shape}
guest:AtStart                held 8/8  fixed 4/4  {K1Insert, K7File}
guest:BaseZero               held 8/8  fixed 4/4  {K2Shape, K3WarmHit, K4Walk, K5History, K6Return, K8Reopen, K10StlGeometry, K13HistoryOps}
guest:AcceptNegative         held 8/8  fixed 4/4  {K11Refusal}
guest:DefaultAxis            held 8/8  fixed 4/4  {K11Refusal}
host:KeyOmitsD               held 8/8  fixed 4/4  {K4Walk, K5History, K6Return, K8Reopen, K13HistoryOps}
host:TextualDeps             held 8/8  fixed 4/4  {K3WarmHit, K4Walk, K5History, K6Return, K8Reopen, K13HistoryOps}
host:RevKey                  held 8/8  fixed 4/4  {K3WarmHit, K5History}
host:ParamKey                held 8/8  fixed 4/4  {K6Return}
host:UndoSplit               held 8/8  fixed 4/4  {K1Insert}
host:RedoKept                held 8/8  fixed 4/4  {K5History}
host:SaveBakes               held 8/8  fixed 4/4  {K8Reopen}
host:IndexFace               held 8/8  fixed 4/4  {K7File, K8Reopen}
host:NearestPick             held 8/8  fixed 4/4  {K8Reopen}
host:IndexNameStable         held 8/8  fixed 4/4  {K7File}
host:StlInch                 held 8/8  fixed 1/4  {K10StlGeometry}
host:StlCapsInward           held 8/8  fixed 4/4  {K9StlFields}
host:StlCoarse               held 8/8  fixed 4/4  {K10StlGeometry}
host:StlZeroNormals          held 8/8  fixed 4/4  {K9StlFields}
host:RedoStale               held 8/8  fixed 4/4  {K2Shape, K13HistoryOps}
host:GroupSplit              held 8/8  fixed 4/4  {K13HistoryOps}
host:CheckpointStale         held 8/8  fixed 4/4  {K13HistoryOps}
```

Guests:

- `Baked` writes evaluated numbers instead of expressions.
- `Inscribed` uses half the larger cross length.
- `OneDim` uses √2 times half of one cross length.
- `AlwaysZ` ignores the axis.
- `HeightSwap` takes the height from a cross length.
- `UserParams` links to w, d, h instead of the Box's model parameters, so it misses the E route.
- `BareAllowance` writes the allowance as a bare number.
- `NoAllowance` drops the allowance. `Nudge` adds 1e-6 mm to the radius.
- `Dumb` returns a solid without lineage.
- `Join` merges with the prism. `AtStart` inserts before F1. `BaseZero` omits the base offset.
- `AcceptNegative` and `DefaultAxis` skip the two refusals.

Hosts:

- `KeyOmitsD`: the cache key ignores d.
- `TextualDeps`: recomputes only features whose text names a changed user parameter.
- `RevKey`: keys on a revision counter that Undo decrements.
- `ParamKey`: also keys on the last changed parameter and its value.
- `UndoSplit`: the insert takes two undo steps.
- `RedoKept`: does not clear Redo after a new edit.
- `SaveBakes`: writes values on save.
- `IndexFace`, `NearestPick`, `IndexNameStable`: see the hard counterexample.
- STL writers: `StlInch` writes inches, `StlCapsInward` reverses the caps, `StlCoarse` uses half the segments,
  `StlZeroNormals` writes zero normals.
- `RedoStale`, `GroupSplit`, `CheckpointStale`: see X71.

`fixed n/4` counts how many of C1–C4 a mutant fails. `AlwaysZ`, `BareAllowance`, `NoAllowance` and `StlInch` fail fewer than 4
because C1 and C2 use axis Z, only C3 is in inches, and C1 has allowance 0. The held draws cover them all.

**Ablation** (one clause removed at a time; mutants that then pass, with draws passed out of 8):

| Removed | Escapes |
|---|---|
| K1 Insert | UndoSplit 8/8 |
| K2 Shape | Join 8/8 |
| K3 Warm hit | none |
| K4 Walk | none |
| K5 History | RedoKept 8/8 |
| K6 Return | ParamKey 8/8 |
| K7 File | IndexNameStable 8/8 |
| K8 Reopen | SaveBakes 8/8, NearestPick 8/8 |
| K9 STL fields | StlCapsInward 8/8, StlZeroNormals 8/8 |
| K10 STL geometry | StlInch 8/8, StlCoarse 8/8 |
| K11 Refusal | AcceptNegative 8/8, DefaultAxis 8/8 |
| K12 Two designs | BareAllowance 8/8, StlInch 8/8, AlwaysZ 2/8 |
| K13 History ops | GroupSplit 8/8, CheckpointStale 8/8 |

**Limits of the model (paper).**

- The probe does not run SolidCraft. Its host is my reading of the cited source.
- The positive control (X70 (6)) is therefore this model only.
- The hole check's STL-vertex rule is abstracted to "resolved role and position".
- The shape check assumes the runner can read F2's evaluated inputs at binary64 (`obs.native_state`). I did not trace how, and
  `parameters.list` may round for display.
- The tessellator is mine, not the kernel's. The STL check only bounds the deviation from above, so it does not depend on the
  segment count.

## CAD fault classes the checklist lacks

1. **Persistent naming under re-ranking.** A downstream reference stored by index, or re-found from a pick point, survives until an
   edit changes the faces' ranking or nearness. The checklist has no item that asks for a witness inverting each ranking a
   resolver might use (area, order, nearest face). The row adds the flip and far witnesses.
2. **Name text versus resolution.** A written name can differ from the pinned writer's form while the host resolves it correctly.
   Item 11 binds consumed fields, but nothing asks that the name **parse** to the pinned reader's meaning (`Base::Made`, role, no
   suffix).
3. **Link versus value.** A plan that writes evaluated numbers instead of expressions is right until the first upstream edit after
   reopen. Item 5 walks cached inputs, but nothing requires an edit after reopen of a saved, source-linked result.
4. **Indirect parameter routes.** The same length can change through a user parameter, a feature's own expression, a model parameter,
   a configuration row or a timeline marker. The checklist's "routes" are in item 1 only and are not required to be walked as
   separate classes.
5. **Units as a design property.** A bare number takes the design's or the parameter's unit (`expr.rs:1-9`). The checklist's units
   are value ranges. Unit is a design-level axis that must be crossed with every class (X71 (b) now forces the pair).
6. **Tessellation tolerance and orientation.** Chord and angle bounds, facet orientation, closedness and f32 collapse. These are file
   fields of a derived mesh whose lower bound depends on an untraced mesher. The checklist has no rule for one-sided bounds on a
   derived approximation.
7. **Coincident and degenerate contact.** Allowance 0 makes the stock touch the prism's edges. A guest that nudges or refuses
   contact passes every interior draw. Item 9's endpoint rule catches this only if the writer recognises that the endpoint
   is a geometric contact.

Also outside the checklist, and **uncredited** here: STEP round trips (exact geometry, `writer` choices, `cmd/file.rs:245`),
regeneration failures that leave a stale tessellation on screen (SO-06's risk), multi-body booleans with near-coincident faces,
and an Undo across a kernel switch.

## How the README recipe for adding an app measured

The recipe is MX3 item 1 first, then items 2–11. It took about 30 minutes, about 15 of them reading source, and it reached a row
that kills every mutant I could construct, on paper. Item 1 did the work: every CAD-specific clause came from it. Items 8–10 were
pixel-specific and had nothing to say here. I expect the first reviews to find new CAD classes the way MX3 class D predicts.

## Validation (scratch copy `~/.cache/p20-1213/val/plan`)

```text
xtask joins docs                                  installed report: exit 0
xtask joins docs <scratch>/joins                  exit 0; diff vs installed: SO-05 43→44, SO-27 12→13 (this row's seams), nothing else
xtask seams <scratch>/joins ..                    seams 780 verified
xtask joins docs --gates solidcraft <scratch>     exit 1: RB101-so-review.md, RB102-so-review.md not found
  with two stand-ins "Verdict SO121: accept ac269ec101c69216"   exit 0, gate SG1/SO-R1 rows 1 (stand-ins then deleted)
xtask joins docs --hash solidcraft SO121 docs/system/plan/work/P20-solidcraft-gates   ac269ec101c69216
```

The SolidCraft study line is unchanged: 48 paper, 52 partial, 106 missing operations, 100 distinct shapes, 0 repeated nulls.

**What changed in SO121.**

- Operations: `extrude` dropped. The plan inserts a Cylinder feature, not an extrusion.
- Seams: added SO-05 (grouped undo) and SO-27 (`change_many`).
- Refusal, saved and comparison: rewritten.
- Status: `partial+converted`.
- Evidence: appended.

## Not verified

- No SolidCraft binary, guest, runner or reviewer ran. The whole result is the probe's model of the cited source.
- `inspect.measure`'s bbox precision is not traced. Neither is whether `parameters.list` or another query returns binary64 values.
- The kernel mesher is not traced: no lower bound on mesh fineness is credited.
- `solid.hole` stores the picked face in `position.face` with the current name form. This comes from `document.rs:1761-1763` and
  `joints.rs:105`, not from a run.
- Whether `restore_checkpoint` is itself one undoable step: the row only requires the model after it to match R.
- Whether `timeline.edit` can set `w + E` on a centred Box in one step: the route is cited (`cmd/edit.rs:238`), and its parameters
  were not read.
