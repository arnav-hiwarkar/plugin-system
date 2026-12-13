# P23 · CadCraft first converted row: CC125 double offset

## Round 2 · closing RB164

**13 December 2026, 22:35–22:50 UTC · writer P23b (Opus High) · same paper model, extended probe.** The row changed
only in its `acceptance` field. New hash **`22b00e43f5ce4bfa`** (round 1 was `64a1203a1a36bf14`). The CadCraft source
was read only at `8273ef22d617` and craft-dxf only at craft-libs `85856141f162`, with `git --no-lazy-fetch show`. No
cargo ran in any app checkout, and no runner, guest or app ran. Host facts are **source** or **paper**. Probe results
are **measured** on the model only.

### Result

- **Yes, on the probe's model.** RB164's three passing wrong implementations now fail. Each one fails a single
  named clause and passes every clause once that clause is removed (table R2). The 31 round-1 faults give the same C1,
  C2, C3, C4 and H1 results as in round 1. The probe checked this by diffing the columns against round 1's
  `out.txt`. No fault escapes every clause.
- **Draws and admission are unchanged.** The generator, the admission rule and the H1 script were not touched. The
  first nine lines of the new `out.txt` (the eight draws) are byte-identical to round 1's. Section 5's printed
  values still hold, and RB165's D1 and D2 replay still holds.
- **Hard counterexample: yes, the net has both signs.** A writer that switches to exponent form only for negative
  reals with absolute value below 1e-6 (NegTinyExp) fails C5. It also fails C2 by accident, because C2's small
  elevation step from the z=0 state gives z=−1e-7. The same fault with a cut at 1e-8 (NegTinyExp8) misses C2's −1e-7.
  It fails only C5. With the net cut to positive values (`P23B_NET_POS_ONLY=1`), NegTinyExp8 passes **every** clause.
  So the negative half of the net is what catches it.
- **Validator:** `joins` accepts the study. The only diffs against the installed report are round 1's six seam-usage
  counts. `seams` verifies 780. `--gates cadcraft` exits 1 without reviews and 0 with two stand-ins.

### What changed in the row

1. **C1, history surface (RB164 fault 1).** After the round-1 sequence, C1 now also issues U, `MREDO Last`,
   `UNDO 2`, `MREDO 2`, `UNDO Back` with no mark left answered No, `UNDO Back` answered Yes, and `MREDO All`. Each is
   one command with a first-delivery observation. The expected results:
   - `MREDO Last` after U brings back both copies (2E, 2F).
   - `MREDO 2` after `UNDO 2` brings back the post-command store.
   - Back answered No changes nothing.
   - Back answered Yes undoes to the empty drawing before D0's setup step.

   Pin: `cmd/edit.rs:129-163` (count), `:208-235` (`undo_back`, the `confirm` branch) and `:399-401` (REDO count).
   MREDO's count, All and Last forms are at `:403-437`. The MredoM keyword `Last` maps to `{count: 1}`, and a number
   maps to `{count: n}`.

   **Declared uncredited on the hashed line:** UNDO BEgin/End, UNDO Auto, and UNDO Control None, One, Combine and
   Layer (`edit.rs:164-201`). OFFSET's in-command Undo (`offset.rs:491-506`) is uncredited too. Every history claim
   holds under UNDO Control All only.
2. **New C5, real-spelling net (RB164 fault 2 and X70(3)).**
   - **The net N:** for k = −11..16, the binary64 value parsed from `1e{k}` and its bit neighbours (`to_bits() ∓ 1`),
     each with both signs. That is 28 × 3 × 2 = 168 values, with no seed.
   - **Fixture:** D0 as in C3 (c=(12.5,−7.25), θ=0, r=5, d=1, World, `$INSUNITS` 4), both σ, store and DXF sinks.
   - **Group 38:** z=v for every v in N, on 2B, 2E and 2F.
   - **Group 39:** thickness t=v for every v in N.
   - **Group 43:** constant width v for the 84 positive v.
   - **Groups 10 and 20:** for the v in N with k ≤ 5, source 2B with first vertex (v, v) and second vertex (v−10, v).
     The decoy and P0 sit about c=(v−5, v).

   That gives 2 × (168 + 168 + 84 + 102) = **1,044 drawings**. The reference refuses none of them (0 of 2,088
   unit-sinks).

   **Why the bit-neighbour triple is enough.** Take a writer whose single lower switch s differs from 1e-10.
   - If s > 1e-10, the exact value 1e-10 falls below s, so that writer prints it in exponent form. The pinned writer
     prints it plain.
   - If s < 1e-10, the value just below 1e-10 falls at or above s, so that writer prints it plain. The pinned writer
     prints it in exponent form.

   The same argument works at 1e16, and for each sign separately.

   **Uncredited spellings:**
   - Group 42 is credited only at ±0.9999999999999999.
   - Groups 40 and 41 are never written, because vertex widths are zero.
   - Header, LINE and proxy reals are credited only at the row's own values.
   - −0.0 is uncredited: the writer omits group 38 at zero, so the sign of zero would not survive reopen.
   - Negative widths are uncredited.
3. **New C6, centre by ratio pairs (RB164 fault 3, X71 pairs).**
   - **Fixture:** D0 as in C2 (θ=0.3, r=5, z=2.5, UCS (100,−50) at π/6, `$INSUNITS` 4), both σ, store and DXF sinks.
   - **Grid:** the full product of cx and cy in {−1e5, −1e4, −1e3, −1, 0, 1, 1e3, 1e4, 1e5} with C2's 21 d/r levels.
     That is 81 × 21 × 2 = **3,402 drawings**.
   - **Coverage:** the grid gives every sign and decade of cx, cy and cx−cy up to 2e5. It includes RB164's witness
     region: c=(1e4,−1e4) or (1e5,0) at d/r 0.65–0.85.

   Centre bands narrower than a decade are uncredited, and so are ratio bands narrower than one 0.05 pitch.

### Table R2 · New wrong implementations (probe `out.txt`)

| # | Wrong implementation | C1 | C2 | C3 | C4 | C5 | C6 | H1 | Removing which clause frees it |
|---|---|---|---|---|---|---|---|---|---|
| 32 | MredoCountBroken: `MREDO n` and `Last` do nothing, `MREDO All` works (RB164 1) | fail | pass | pass | pass | pass | pass | 0/8 | C1's four new MREDO steps (`P23B_NO_MREDO_N=1`: passes all) |
| 33 | ElevExpEarly: group 38 switches to exponent form below 1e-8, not 1e-10 (RB164 2) | pass | pass | pass | pass | fail | pass | 0/8 | C5 |
| 34 | NegTinyExp: exponent form for negative reals with abs below 1e-6 (**hard counterexample**) | pass | fail | pass | pass | fail | pass | 0/8 | C2 and C5 together |
| 35 | NegTinyExp8: the same with the cut at 1e-8 | pass | pass | pass | pass | fail | pass | 0/8 | C5, or C5's negative half (`P23B_NET_POS_ONLY=1`: passes all) |
| 36 | OffDiagRatio: no inner copy when abs(cx−cy) ≥ 1e4 and 0.65 ≤ d/r ≤ 0.85 (RB164 3) | pass | pass | pass | pass | pass | fail | 0/8 | C6 |

**Spellings printed by the probe** (pinned `push_real` at `crates/dxf/src/lib.rs:765-787` against the fault):

- z=1e-9: the reference writes `0.000000001`. ElevExpEarly writes `1.0E-09`.
- z=−1e-10: the reference writes `-0.0000000001`. NegTinyExp writes `-1.0E-10`.
- z=−1e-9: the reference writes `-0.000000001`. NegTinyExp8 writes `-1.0E-09`.
- The value just below 1e-10 prints `9.999999999999999E-11` in both. The value just below 1e16 prints
  `9999999999999998.0`, and 1e16 prints `1.0E+16`.

**Ablation after round 2.**

| Clause | Faults only it catches |
|---|---|
| C1 | ChopTiny, MredoCountBroken |
| C2 | CacheRounded |
| C3 | UnitlessToInches |
| C4 | PartialCommit |
| C5 | ElevExpEarly, NegTinyExp8 |
| C6 | OffDiagRatio |
| H1 | CacheNoLayer, CacheNoDirection |

One change from round 1: BandF32SmallDistance is now caught by C6 as well as C2, because C6 repeats the 1e-4–1e-2
ratios. So C2 alone frees only CacheRounded. 25 of 36 faults fail all eight draws, as before. The 11 that fail none
are the six round-1 band faults and the five above.

### Probe (round 2)

`~/.cache/p23b-1213/probe` is a copy of round 1's probe. `geo.rs` is unchanged. Built with Rust 1.99.1, release,
`-j 3 --offline`, with TMPDIR and target inside the probe folder. The full run takes about 58 s.

| File | SHA-256 |
|---|---|
| `src/main.rs` | `7a1cdbeb999e6937c822b76f40e8237e197d6ec85f29ba733f0e1bb2b1a9cf7d` |
| `src/cad.rs` | `ef5a02a77486e0bc66c81a409e1d3115eb770ba454b5d294a7aacdfe19efbe21` |
| `src/geo.rs` | `e504eafe64c8d8f46c17a9516f60ef555b5e5145faba8b0aff14e2164ae1fba7` |
| `Cargo.toml` | `2f7a6472499ba05cfced686fd2124f067a2c06a2e522996f778d42ef57c9ce7d` |
| `out.txt` | `56c2af0f54085ceeb8f4c678081092ae7efdaa41e7aa305609be53beb45892da` |
| `out_pos_only.txt` (`P23B_NET_POS_ONLY=1`) | `5bf682339e7783aa0da9e752e16416f541c03fe75526c61563fb9dfdf82955bb` |
| `out_no_mredo_n.txt` (`P23B_NO_MREDO_N=1`) | `cf3f64301ca71d5a2d201d180d81dee87c54c147834563d001f6c16db834ac2d` |

**Positive controls, unchanged:** 1,024/1,024 states lie within τ of the closed form, the DXF round trip is exact on
every draw × combo, and the C1 canonical bits are as in section 6. The model's writer emits group 43 even at zero
width. The pinned writer emits it only when the width is above zero (`dxf_write/entity.rs:160-162`). C5 uses only
positive widths, so this difference does not touch C5's result.

### Validation (round 2, measured)

The scratch copy is `~/.cache/p23b-1213/val`: plugins-home's `joins` and `gates`, with this folder's `cadcraft.tsv`
installed as `joins/cadcraft.tsv` and `gates-cadcraft.tsv` installed as `gates/cadcraft.tsv`. Commands ran from
plugins-home with `tools/xtask/target/debug/xtask`.

| Command | Result |
|---|---|
| `joins docs` versus `joins docs <val>/joins` | both exit 0. The only diffs are the six seam-usage counts round 1 listed (CC-01 12→13, CC-02 3→4, CC-09 2→3, CC-42 14→15, CC-43 13→14, CC-44 1→2). The cadcraft study line is unchanged |
| `seams <val>/joins ..` | `seams 780 verified` |
| `joins docs --hash cadcraft CC125 <val>/joins` | `22b00e43f5ce4bfa`. The probe's FNV-1a over the row agrees |
| `joins docs --gates cadcraft <val>/joins`, no reviews | exit 1, "review RB193-cc-review.md: No such file", and the same for RB194 |
| the same with two stand-ins whose verdict line is `Verdict CC125: accept 22b00e43f5ce4bfa` | exit 0, `CG1/CC-R1 1`. The stand-ins were then deleted, and the check exits 1 again |

Nothing under `docs/system/plan/joins` or `docs/system/plan/gates` was edited.

### Not done in round 2 (RB164 notes outside its three faults)

These are still open, with the same status as in RB164:

- the native Save As version and hook, and the proxy record envelope across reopen (positive control owed);
- `OFFSETDIST` as a live side effect;
- non-unit source bulges, reflex joints and other segment counts (the fixture family is two semicircles);
- the post-edit envelope wording, and how q becomes a typed distance after a radius change;
- unitless × rotated UCS on reopen.

Some limits are new in round 2:

- C5's groups 10 and 20 net is placed on the source's first vertex. The copies' vertices land near, not at, the
  boundaries. A writer that spells a group differently per entity is uncredited.
- Everything here is still the paper model. A runner must confirm the twin's bits.

## Round 1

**13 December 2026, 21:53–22:18 UTC · writer P23 (Opus High) · paper design plus a dependency-free Rust probe.**
CadCraft source read only at `8273ef22d617` (the seam pin, `git --no-lazy-fetch show`), craft-dxf at craft-libs
`85856141f162` (the rev CadCraft's `Cargo.toml:19` pins, read from the plugins-craft-libs mirror). No cargo ran in any
app checkout. No runner, guest or app ran. Every host fact below is **source** (read at the pin) or **paper** (my
model of it). The probe results are **measured** on that model only.

## Result

- **Yes, on the probe's model.** CC125 converts to a row that the reference host passes and all 31 wrong
  implementations I built fail. 25 of them fail all eight admitted draws. The other 6 are band or refusal faults that
  the draws never trigger by design, and each is caught by a fixed case (C1–C4).
- **The hard counterexample is caught twice.** A host that places both copies correctly but records them as two undo
  steps fails C1, because the undo depth grows by two and U leaves `2E`. It also fails all eight held draws. With the
  history observations removed (undo depth and the six history commands), it passes all eight draws and C2–C4. So the
  history clause is its only catcher.
- **Ablation:** every clause has at least one fault that no other clause catches (table 4).
- **Validator:** `xtask joins` accepts the study, `seams` verifies 780, and `--gates cadcraft` accepts the manifest
  with two stand-in reviews and rejects it without them. The row hash is `64a1203a1a36bf14`.
- **Checklist fit:** items 1, 2, 4, 5, 7 and 11 apply directly. Items 3, 6, 9 and 10 apply in part. Item 8 is
  raster-only and says nothing about vector geometry. The checklist has no item for 11 CAD fault classes (section 7),
  including the counterexample's own class: one command must be exactly one undo step.

## 1. Choice

I chose **CC125 (Double Offset)**: offset one closed path by the same distance to both sides, as one command that
leaves "two paths together" (installed row: `command,offset,insert`, no `missing:` operation). Its result is two
stored entities that the host draws, undoes as one transaction, writes to DXF, reopens and plots. It is also the
smallest unmissed row whose command places **more than one entity**, so it tests the hard counterexample directly.
CC112 (3-point rectangle) was the other candidate, but it places one entity, so a split-undo host would have nothing
to split.

## 2. Trace (checklist item 1)

All paths are at cadcraft `8273ef22d617` unless marked.

**Routes that change a cached input (the source path or the distance).**

| Route | Where | Row use |
|---|---|---|
| Programmatic command, one undo step per call | `session/execute.rs:11` `execute`, `:28` `execute_guarded`, step pushed `:74-90` | Walk edits run natively, one step each |
| Interactive command, one undo step per command run | `session/interactive.rs:556` `finish`, `:567-626` (`push_undo` at `:625`) | Native twin: both OFFSET picks inside one command |
| LISP routine: commands join the routine's single step | `execute.rs:72,80-90`, `interactive.rs:609-617` | Not exercised: **uncredited** |
| In-command OFFSET Undo keyword | `cmd/modify/offset.rs:491-506` | Native only, not offered by the guest command |
| History commands | `cmd/edit.rs:16` U, `:17` UNDO (count, mark, back, begin, end, control), `:23` REDO count, `:24` MREDO count or all; `execute.rs:106-138` undo and redo | All issued (table 3) |
| Reopen | `cmd/file.rs:519` `read_file_with`, `io/src/dxf_read.rs:273-274` (`$INSUNITS` set to 0 before the header is read) | DXF sink |
| Peer messages, MCP or collaboration | not traced | **uncredited** |

**Caches and keys.** Undo snapshots are whole `Arc<Drawing>` values. `execute.rs:76` uses `Arc::ptr_eq` to detect a
change (`doc_state.rs:5-22`). `push_undo` clears redo (`undoctl.rs:80-81`). `SnapIndex` (`assoc.rs:186`, seam CC-10)
sorts snap candidates per space. This row selects by pickfirst handle, so the index never decides the source.
**Uncredited.** I found no extents or display cache in the files I read. The probe models one plausible host extents
cache as a wrong implementation (StaleExtents). Whether the pinned host has one is **unverified**.

**Conversions.**

- Offset geometry: `offset_kind` (`offset.rs:23`, polyline branch `:60-74`) chooses the side from the nearest
  segment's tangent at 0.5.
- `offset_polyline` (`offset.rs:142-206`) offsets each arc by changing its radius (`geom/src/curve.rs:418-429`).
  Joints use `join_point` (`offset.rs:242-247`, first branch when the ends meet within 1e-9). Each bulge is recomputed
  as `tan(sweep/4)` (`offset.rs:183-196`, `arc_to_bulge` `curve.rs:479`).
- Arcs come from `bulge_to_arc` (`curve.rs:455-477`). Points come from `Vec2::polar` (`geom/src/vec.rs:24-26`).
- `add_offset` (`offset.rs:290-311`) clones the source's common properties. It puts the copy on `$CLAYER` only when
  OFFSETLAYER is 1 (`:298-300`, sysvar default 0 at `sysvars/table.rs:72`). `keep_z` (`:271-284`) keeps elevation.
  Polylines keep their thickness.
- DXF reals: `W::f` (`io/src/dxf_write.rs:85`) uses craft-dxf `format_real` (craft-libs `85856141f162`
  `crates/dxf/src/lib.rs:756-787`). That writes Rust's shortest round-trip digits in [1e-10, 1e16) and `m.0E±xx`
  outside that range.
- LWPOLYLINE fields: `dxf_write/entity.rs:155-186`, with elevation negated when the extrusion faces −Z
  (`:162-169`).

**History and reopen.** One command is one undo step, both interactive (`interactive.rs:620-626`) and programmatic
(`execute.rs:74-90`). `refuse_non_finite` (`execute.rs:69`, `interactive.rs:574-577`) restores the drawing on
non-finite geometry. RefEdit undo barriers are at `execute.rs:115`. Save goes through `commit_save` (`cmd/file.rs:1107`)
and `dxf_write::write` (`dxf_write.rs:153`). Reopen goes through `read_file_with` (`cmd/file.rs:519`), which reaches
the LWPOLYLINE reader at `dxf_read/entities.rs:194,313`.

**File fields written for each copy** (`dxf_write/entity.rs:155-186`, header list `dxf_write/header.rs:23,41-52`):

- entity: 0, 5, owner, 8, any non-ByLayer 62/6/370, 39 thickness, 90, 70 (closed, plus plinegen 128), 43 when
  constant width > 0, 38 when elevation ≠ 0;
- per vertex: 10, 20, 40/41 when widths ≠ 0, 42 when bulge ≠ 0, 91 vertex ids (R2010 and later, only when kept);
- header: `$CLAYER`, `$UCSNAME`, `$UCSORG`, `$UCSXDIR`, `$UCSYDIR`, `$INSUNITS`.

The row binds the whole text against the twin's and every reader-consumed field through the reopened store. A grep of
`header.rs` found no date or GUID variables, so I expect byte equality with the twin. That is **paper**, until a
runner saves twice.

**Plot.** `plotter::plot_noted` (`io/src/plotter.rs:30`) handles SVG at `:52-58`. `fit_scale` is at `:67-69`.
Lineweights default on in model space (`:147`).

## 3. Checklist, item by item

| Item | Verdict for CAD | How CC125 applies it |
|---|---|---|
| 1 Trace | applied | Section 2 |
| 2 Scope | applied | Closed list of seven cached classes (centre, radius, rotation, direction, elevation, layer, distance). Thickness, constant width, decoy, proxy, layer table, UCS, `$INSUNITS` and plot scale are held per drawing. Credited ranges are c ∈ [−1e5,1e5]², r ∈ [0.5,1e4], d/r ∈ [1e-4,0.9], z ∈ [0.5,100] ∪ {0}, lineweight {13,25,35,50,70}, color 1–255, plot scale [0.01,100]. Faults of three or more classes and adjacency faults are uncredited |
| 3 Admission | applied in part | Reference-only, > 2τ change per transition, third value for the last class (direction excluded). "Geometric edit changes every crossed band" and "padding versus repeat and reflection" are raster ideas: **not applicable** |
| 4 Draws and replay | applied | Eight draws, generator in the row and section 5, every value printed |
| 5 Per-sink walk | applied, with one CAD reading | Three sinks (store, DXF, plot), each from a restored D0. "Prime a warm hit on the persisting consumer" has no CAD meaning here: the persisting consumer is the store itself. The DXF reopen is a cold reader (MX3 N5) |
| 6 Reuse binding | applied in part | The runner records SHA-256 of each saved DXF per draw. The adapter's in-memory reuse of offset results has no pinned surface to receipt, so cache coverage is checked by behaviour (walk and C2 small steps), not by receipt. Receipts **uncredited** |
| 7 History and return | applied, extended | X71: every history command the pin exposes as one command (table 3), compared at first delivery, plus U-then-third-value and a reverse return pass |
| 8 Geometric and boundary | small steps applied | Small steps of three sizes in both signs from six states (C2). Dense lit row, padding strips, tile seams and corners, near-tolerance across tiles and transparent leading column: **not applicable** (no raster plane is compared; PNG plots are uncredited) |
| 9 Value witnesses | applied in part | Range endpoints (C2 nets, C3 lineweights 13 and 25, colors 1 and 255). Levels not exact in binary32 (every draw, and the F32Geometry and BandF32 faults). Rounding-regime witnesses at the format_real thresholds (C3: 1.0E-11, -7.0E-12, 3.0E+16). Near-tolerance witnesses are **not applicable**: the comparison is bit-exact against the twin, and τ only bounds the closed-form positive control. Out-of-range input becomes a refusal (C4), not storage |
| 10 Two-point delivery | applied in part | Store (pre-conversion) versus DXF text (the pinned format_real conversion) plus the reopened store. Plot bytes versus the twin. Viewport presentation **uncredited** until X69 destination custody exists |
| 11 Written files | applied | Every reader-consumed field bound through bit-equal reopen and byte-equal text (`obs.file_fields`) |

## 4. X71 tables

**Table 3 · History commands the pin exposes as one command** (`cmd/edit.rs:14-26`)

| Command | Where | Issued in |
|---|---|---|
| U (single undo) | `edit.rs:16`, `run_u` `:238` | C1, H1 after every walk step, H1 end |
| UNDO n | `edit.rs:17`, `run_undo` `:129` | C1 (n=2), H1 end (n back to just after P0) |
| UNDO Mark / Back | `edit.rs:17` (needs Control All, `:135-137`) | C1, H1 |
| REDO n | `edit.rs:23`, `run_redo` `:399` | C1 (1 and 2), H1 (1 and n) |
| MREDO n / All | `edit.rs:24`, `run_mredo` `:404-410` | C1, H1 (All) |
| UNDO BEgin/End, Control Combine/Layer, Auto | `edit.rs:17` | **not issued, uncredited** |
| OFFSET's in-command Undo | `offset.rs:491-506` | native only, the guest command offers none |

**Table 5 · Axes and pairs**

| Axis | Levels | Closure |
|---|---|---|
| σ direction | +1, −1 | full product with z level, UCS and `$INSUNITS` in C1 and in every draw (24 drawings) |
| z level | 0, 2.5 (C1) or drawn | same product |
| UCS | World, rotated | same product |
| `$INSUNITS` | 1, 4, 6 | same product. Level 0 is in C3 only, by the invariant below |
| source layer | SRC, SRC2, SRC3 | SRC: product. SRC2: every draw's walk runs it on all 24 drawings. SRC3: C3 only (both σ, z on, World, units 4) |
| four binary axes in C2 small steps | σ, z, UCS, layer SRC/SRC2 | strength-2 covering array 0000, 0111, 1011, 1101, 1110. The probe checks all four value pairs on all six axis pairs |
| continuous classes (centre, radius, rotation, elevation, distance) | drawn | pairs not enumerated: each draw visits states where earlier classes keep drawn values. Interactions of three or more classes and adjacency are uncredited |

**Invariant (checkable) for the pairs that are not products.** `add_offset` copies the layer, ByLayer properties and
thickness by cloning the source's common properties (`offset.rs:294-303`). It reads `$CLAYER` only under OFFSETLAYER.
Neither it nor `offset_kind` reads `$INSUNITS` or the UCS: `grep -n "INSUNITS\|ucs" offset.rs` at the pin returns
nothing. So layer level × (UCS, `$INSUNITS`, z) factorises in the native twin. A wrong host that breaks it only for
SRC3 or `$INSUNITS` 0 under a rotated UCS is **uncredited**.

## 5. Generator and the eight draws

**Generator** (also inline in the row's `held:` clause):

1. SplitMix64. The state adds `0x9e3779b97f4a7c15`, then is mixed with `0xbf58476d1ce4e5b9` and `0x94d049bb133111eb`
   after shifts 30 and 27, with a final shift of 31. `unit = (next >> 11) / 2^53`.
2. The seed for draw k is the 64-bit FNV-1a of the ASCII text `CC125/H1/draw/k`.
3. Values are drawn in this order:
   - cx, cy ~ U[−1e5,1e5];
   - r = 10^U[log10 0.5, 4];
   - q ~ U[0.05,0.5], with d = q·r;
   - θ ~ U[0,2π);
   - UCS origin x, y ~ U[−1e4,1e4], then UCS angle ~ U[0,2π);
   - z ~ U[0.5,100] and t ~ U[0.1,10];
   - plot scale s = 10^U[−2,2];
   - three lineweights from {13,25,35,50,70} at index `next mod 5`, then three colors `1 + next mod 255`;
   - the walk order: Fisher–Yates over (centre, radius, rotation, direction, elevation, layer, distance) with
     `j = next mod (i+1)` for i = 6..1, reshuffled in place until the last class is not direction;
   - the move: magnitude U[0.05,0.2]·r, then angle U[0,2π);
   - k ~ U[0.9,1.3];
   - rotation U[0.05,3], made negative when `next` is odd;
   - z2 ~ U[0.5,100] and q2 ~ U[0.05,0.5];
   - the third values in the same order: move, k3, rotation, z3, q3.
4. Admission evaluates only the reference, in this order:
   - every reached state yields both native copies, with joints in `join_point`'s first branch;
   - every walk, third-value and return transition moves some reference vertex, bulge or elevation by more than
     2τ (τ = 1e-9·(1+max(|cx|,|cy|)+r)), or changes layer or direction.

   Otherwise the stream draws again. Admission never sees a fault.

Legality comes from construction, not admission. With k ≥ 0.9 and q ≤ 0.5 the inner radius stays at least 0.4·r. The
move is at most 0.2·r and the decoy radius is 0.1·r, so the decoy and P0 stay inside every inner copy. All eight
draws were admitted at the first attempt. The probe does not count in-place order reshuffles.

**Draws** (probe output, verbatim):

```text
D1 seed=cbbc01e8f1ea822a attempts=1 c=(-9.393436919410512e4,-8.416184834424463e4) r=2.678201514883592e3 q=0.41827766358180801 d=1.1202318722467678e3 theta=4.64007256291652403 ucs_o=(-4.297287093293845e3,-2.347266377482769e3) ucs_a=1.94393324704288983 z=75.74778366306786381 t=3.04596166582151895 s=1.5093868681059988e1 lw=[13, 35, 13] col=[117, 161, 243] order=[Elev, Dir, Radius, Center, Layer, Dist, Rot] m=(1.6763921357801206e2,2.2018048029940633e1) k=1.01280073242664215 dth=-2.92653422498091009 z2=56.76065616501778521 q2=0.31503988633178864 m3=(1.8512756205576227e2,-9.456303320690141e1) k3=0.92558875008809516 dth3=2.23540792557566226 z3=93.87246466020044977 q3=0.05584992301006159
D2 seed=cbbc00e8f1ea8077 attempts=1 c=(3.2248346940219606e4,1.6135544605185118e4) r=4.0209947755669173e3 q=0.16945349449327832 d=6.813716160590295e2 theta=0.81638890006312181 ucs_o=(3.413359609295874e3,6.551578844903288e2) ucs_a=5.84045718864178287 z=61.37919659946958006 t=8.13335402073655622 s=2.3758230146528617e-2 lw=[35, 25, 25] col=[171, 246, 224] order=[Center, Dist, Dir, Rot, Layer, Radius, Elev] m=(-1.7494655718414253e2,4.6354269650586286e2) k=1.21335854058137382 dth=-2.81414985641831983 z2=67.54364015019866940 q2=0.45951293848579894 m3=(-3.401894055232676e2,-2.938102543129833e2) k3=1.24714667460475725 dth3=-0.76801705020602906 z3=73.09446305775527719 q3=0.27410789272185571
D3 seed=cbbbffe8f1ea7ec4 attempts=1 c=(-1.253141854589645e4,-7.531622876902035e4) r=2.2278995233706862e1 q=0.34652593885990962 d=7.7202497402157215e0 theta=4.77952798517247768 ucs_o=(2.25843029843592e3,4.572476381708206e3) ucs_a=3.22718822627195046 z=45.92066524366369151 t=6.35963661816827841 s=1.5689869493804638e-2 lw=[35, 13, 35] col=[173, 201, 206] order=[Center, Rot, Dist, Layer, Elev, Dir, Radius] m=(-2.3669348298548605e0,-2.761708729207642e0) k=1.02193213629763613 dth=1.46619635094556577 z2=81.08157754678860840 q2=0.19920849172226052 m3=(-2.657437015573936e0,-1.1361541935014237e0) k3=1.03510332048972264 dth3=2.21484322376764187 z3=80.91152773353913119 q3=0.15686907569711891
D4 seed=cbbbfee8f1ea7d11 attempts=1 c=(4.663343326049764e4,-5.11681405799657e4) r=1.5628648279229864e1 q=0.38714383343356934 d=6.050534806206007e0 theta=6.03717414857232892 ucs_o=(7.414721775140366e3,9.39691673548802e3) ucs_a=3.63857488814346741 z=86.75650585129729109 t=9.97909731499047936 s=2.6817721135580072e1 lw=[13, 13, 35] col=[126, 141, 51] order=[Layer, Dir, Dist, Center, Elev, Radius, Rot] m=(-3.039495206861785e0,-3.475495216521475e-1) k=1.24801376972554534 dth=-2.57480210023452383 z2=57.29171994466097573 q2=0.38852993701541233 m3=(-2.843906268970035e-1,1.4308116417303076e0) k3=1.09672190364092681 dth3=0.58781245061286824 z3=23.70420520996089309 q3=0.46668620980114389
D5 seed=cbbbfde8f1ea7b5e attempts=1 c=(8.5523213194193e4,6.027532915574146e4) r=3.8042738748855993e2 q=0.27255626318179726 d=1.0368786714589551e2 theta=2.24711590103539649 ucs_o=(-1.515419377266293e3,-2.106583829452051e3) ucs_a=2.59382030422427334 z=88.69951495867928770 t=1.74554565534519468 s=2.564443920207104e0 lw=[25, 50, 25] col=[73, 7, 118] order=[Center, Dist, Elev, Dir, Layer, Rot, Radius] m=(-2.0632865601896246e1,1.607275903338266e1) k=1.22797076329642763 dth=0.07099780952622407 z2=59.47138082758659294 q2=0.13142650416673152 m3=(-3.0113966211368048e1,-6.513779393310445e1) k3=1.22537795381041548 dth3=-2.96103727209411582 z3=7.43702210418913978 q3=0.10237253232889519
D6 seed=cbbbfce8f1ea79ab attempts=1 c=(-3.7488331046660096e4,3.872015247858621e4) r=2.333757742002197e3 q=0.46873113654639442 d=1.093904918832637e3 theta=2.87182934062893924 ucs_o=(7.4562314502658155e3,-4.031690582340372e3) ucs_a=3.31590313015448679 z=34.54280532134377779 t=2.81588052100805708 s=6.910332145230221e0 lw=[50, 35, 13] col=[179, 253, 89] order=[Layer, Elev, Center, Radius, Dir, Dist, Rot] m=(3.6198866535975463e2,2.0506104549050764e2) k=1.03754765874291222 dth=2.44652117946507364 z2=27.56703750589525370 q2=0.38470937488114815 m3=(1.3908917036489035e2,1.7371615954621302e2) k3=1.06620774352143566 dth3=1.00211221061505662 z3=79.67798800624161970 q3=0.47094414104848864
D7 seed=cbbbfbe8f1ea77f8 attempts=1 c=(-4.919438923161841e4,2.1248343608875468e4) r=8.219440111047333e-1 q=0.37781636832792759 d=3.105439012444801e-1 theta=5.69785979517437546 ucs_o=(4.5162460305587265e3,2.8941416379697876e2) ucs_a=0.29438215119274158 z=81.90129938761988626 t=5.48259069933817234 s=6.4633163669719975e0 lw=[70, 35, 25] col=[109, 46, 190] order=[Dir, Layer, Rot, Center, Dist, Radius, Elev] m=(-1.190607439721831e-2,4.706784421359364e-2) k=1.18534927840109505 dth=2.27932718954679725 z2=12.80872217002705149 q2=0.18035585923234654 m3=(-5.698309466683204e-2,2.7137243324892854e-2) k3=0.99847612094868454 dth3=-2.38485839021914314 z3=26.94305145816886338 q3=0.44026487141278270
D8 seed=cbbbfae8f1ea7645 attempts=1 c=(5.0490527731015434e4,-9.66816813915861e4) r=2.102597350869736e2 q=0.07742810322460156 d=1.628001247229157e1 theta=6.25494974021746675 ucs_o=(-3.939610922895964e3,1.8133640587771424e3) ucs_a=4.22152539169666774 z=80.33527793691865782 t=7.27964455885903483 s=2.8845880403047978e-2 lw=[13, 70, 25] col=[83, 95, 218] order=[Dir, Radius, Rot, Elev, Layer, Center, Dist] m=(1.278558333585401e1,-9.288377809596136e0) k=0.97523027236154092 dth=-1.04478961262152770 z2=50.78179036617260778 q2=0.10655346670607452 m3=(1.7573486194782255e1,-1.23941961370934e1) k3=1.22459869297675117 dth3=1.59180407939406532 z3=14.40677354107177521 q3=0.25341328799359175
```

`m`, `dth`, `z2` and `q2` are the walk values. `m3`, `dth3`, `z3` and `q3` are the third values, used only for the
order's last class. Lineweights and colors are listed for SRC, SRC2 and SRC3. No draw has layer as its last class, so
SRC3 is exercised only by C3 (table 5).

## 6. Probe

**Location and identity.** `~/.cache/p23-1213/probe` (Rust 1.99.1, no dependencies, built `-j 3 --offline`, TMPDIR
and target inside). SHA-256:

| File | SHA-256 |
|---|---|
| `src/main.rs` | `0e91d8529a857865c17a8e101b94c8eac8fc34e0f05e08d05265bc993aa0ca2a` |
| `src/cad.rs` | `c848e97caa343653c5ab013094c0073f78613b392666ce87ce2e16a21dbda3ee` |
| `src/geo.rs` | `e504eafe64c8d8f46c17a9516f60ef555b5e5145faba8b0aff14e2164ae1fba7` |
| `out.txt` | `828dce86530d28fcd6610c63c309ac4d02c9d0d9fe4dbacbfd7c127c756ef215` |
| `out_nohist.txt` | `26e6bea1fe6165811eab8c3ae509555177a1930070ff74d2958ee2bb8836be17` |

**What the probe models (paper).**

- `geo.rs` ports, line for line, the pinned functions the twin runs: `norm_angle`, `ccw_sweep`, `angle_in_sweep`,
  `Arc::new`/`closest`/`at`, `Segment::start`/`end`/`tangent`/`offset`, `bulge_to_arc`, `segments`, the polyline
  branch of `offset_kind`, and `offset_polyline`. The intersection branch of `join_point` is not ported; admission
  refuses any draw that would reach it.
- `cad.rs` models the store, the snapshot undo and redo stacks with marks, and a DXF writer and reader using
  `format_real`. It also models a plot as text (scaled coordinates with resolved lineweights, at fixed scale and
  fitted to 420×297).
- The reference host and the native twin are the same model, so **the probe cannot show that the real twin and a
  correct adapter agree**. That is X70(6)'s positive control, owed to the runner.

**Positive controls (measured on the model).**

- The reference passes C1–C4 and all eight draws.
- All 1,024 reference states lie within τ of the closed form (radius r∓d, bulge σ).
- DXF write and reopen are bit-exact on every draw × drawing.
- At the canonical values, the copies' vertices are as the row states, and both bulges are `0.9999999999999999`.

**Fixed units.** C1 runs 24 drawings × 3 sinks. C2 has 174 drawings, C3 has 12 and C4 has 14.

**Table 4 · Results** (fail = at least one observation differs from the reference)

| # | Wrong implementation | Class | C1 | C2 | C3 | C4 | H1 draws failed |
|---|---|---|---|---|---|---|---|
| 1 | SplitUndo: each insert its own undo step (**hard counterexample**) | undo grouping | fail | fail | fail | pass | 8/8 |
| 2 | SplitUndoCounted: U and REDO pop the group, counted UNDO/REDO pop raw steps | undo grouping | fail | fail | fail | pass | 8/8 |
| 3 | RedoRecompute: REDO reruns the guest with a session-wide handle counter | handles | fail | pass | pass | pass | 8/8 |
| 4 | UcsApplied: guest coordinates mapped through the current UCS | UCS vs WCS | fail | fail | pass | pass | 8/8 |
| 5 | CurrentLayer: copies on `$CLAYER` | layer | fail | fail | fail | pass | 8/8 |
| 6 | ByLayerResolved: explicit color and lineweight written | ByLayer | fail | fail | fail | pass | 8/8 |
| 7 | DxfSixDecimals: reals written `{:.6}` | group-code precision | fail | fail | fail | pass | 8/8 |
| 8 | InsunitsDropped: reopen sets `$INSUNITS` 0 | units | fail | fail | fail | pass | 8/8 |
| 9 | UnknownDropped: save filters the proxy entity | proxy | fail | fail | fail | pass | 8/8 |
| 10 | F32Geometry: insert ABI in binary32 | conversion | fail | fail | fail | pass | 8/8 |
| 11 | ElevationDropped | keep_z | fail | fail | fail | pass | 8/8 |
| 12 | ThicknessDropped | properties | fail | fail | fail | pass | 8/8 |
| 13 | DecoySelected: offsets the first closed path, not the picked one | selection | fail | fail | fail | fail | 8/8 |
| 14 | PlotNoLineweight | plot | fail | pass | fail | pass | 8/8 |
| 15 | PlotScaleIgnored: plots at 1:1 | plot scale | fail | pass | fail | pass | 8/8 |
| 16 | StaleExtents: extents not refreshed after history commands | plot cache | fail | pass | pass | pass | 8/8 |
| 17 | GuestClosedForm: guest computes exact ±1 bulges itself | oracle | fail | fail | fail | pass | 8/8 |
| 18 | CacheHandleDistance: reuse keyed by (handle, distance) | cache key | pass | fail | pass | pass | 8/8 |
| 19 | CacheNoLayer: key omits layer | cache key | pass | pass | pass | pass | 8/8 |
| 20 | CacheNoDirection: key omits bulge sign | cache key | pass | pass | pass | pass | 8/8 |
| 21 | ReopenFreshHandles: reader renumbers handles | handles | fail | fail | fail | pass | 8/8 |
| 22 | DoNothing (null) | null | fail | fail | fail | fail | 8/8 |
| 23 | PassThrough: two copies of the source | null | fail | fail | fail | fail | 8/8 |
| 24 | OuterOnly | partial | fail | fail | fail | pass | 8/8 |
| 25 | UndoBackIgnoresMark: UNDO Back undoes everything | history | fail | pass | pass | pass | 8/8 |
| 26 | BandF32SmallDistance: binary32 offset when d < 0.01·r | value band | pass | fail | pass | pass | 0/8 |
| 27 | PartialCommit: places the outer copy when the inner collapses | atomicity | pass | pass | pass | fail | 0/8 |
| 28 | DxfNoExponent: `{:.10}` below 1e-10 | real regime | fail | pass | fail | pass | 0/8 |
| 29 | ChopTiny: coordinates below 1e-12 set to 0 | value band | fail | pass | pass | pass | 0/8 |
| 30 | UnitlessToInches: reopen maps `$INSUNITS` 0 to 1 | units | pass | pass | fail | pass | 0/8 |
| 31 | CacheRounded: reuse keyed on values rounded to 1e-6 | cache key | pass | fail | pass | pass | 0/8 |

25 of 31 fail all eight draws. Faults 26–31 fail none, by design. Their triggers lie outside the drawn ranges: a
d/r band below 0.01, a refusal, reals below 1e-10, coordinates below 1e-12, unitless drawings and steps below 1e-6.
Each is caught by the fixed case written for it, so this probe repeats the TG174 lesson: draws cannot reach what
they never issue.

**Table 4b · Ablation** (removing one clause frees these faults, since no other clause catches them)

| Clause removed | Faults that then pass everything |
|---|---|
| C1 | ChopTiny |
| C2 | BandF32SmallDistance, CacheRounded |
| C3 | UnitlessToInches |
| C4 | PartialCommit |
| H1 | CacheNoLayer, CacheNoDirection |
| history observations (depth field plus the six commands, removed in every clause, `P23_NOHIST=1`) | SplitUndo, SplitUndoCounted, RedoRecompute, StaleExtents and UndoBackIgnoresMark pass H1 0/8 and C2–C4. Only C1's own history steps still catch them, and removing those frees all five |

No fault escaped every clause. The ablation is at clause level. Many faults are caught by several clauses, so
removing a single sub-check inside a clause frees nothing unless the table says so.

**The hard counterexample, stated.** The clause is C1's "the undo depth grows by exactly one" plus "U restores D0 plus
P0 bit for bit with both 2E and 2F gone". H1 repeats it after every walk step on drawn inputs. A host that places
both copies correctly but makes two steps fails on the depth at the first delivery, and again at U, which leaves `2E`.
The compensating variant (SplitUndoCounted) passes U and single REDO but fails at UNDO 2. That shows why X71's
"every history command as one command" matters here: U alone would have let it through.

## 7. CAD fault classes the checklist lacks

Each class below has no checklist item. The probe fault that exercises it is named in brackets.

1. **Command-to-step granularity.** One guest command must be exactly one native undo step, and its depth must be
   bound. X71 lists history operations, but not that a command maps to one step [1, 2].
2. **Handle identity.** Handles must be stable through Undo, Redo, save and reopen, and `$HANDSEED` must advance
   exactly [3, 21].
3. **Selection identity.** The object acted on must be the picked one, not the first or the nearest of its kind
   [13].
4. **Coordinate frame of guest geometry.** Guest geometry is in WCS while a UCS is current [4]. Paper space versus
   model space is the same class and was not exercised.
5. **Property inheritance on created entities.** This covers source layer versus current layer, ByLayer kept as
   ByLayer, and elevation and thickness carried over [5, 6, 11, 12].
6. **Opaque pass-through on save.** Unknown and proxy records must survive the host's save path [9].
7. **Header variables on reopen.** `$INSUNITS`, including the unitless 0, must not take a template's value
   [8, 30].
8. **Real-formatting regimes in text formats.** Shortest round-trip digits, the exponent switch at 1e-10 and
   1e16, and fixed-decimal writers [7, 28]. Item 9's "tie per rounding rule" does not cover a regime switch.
9. **Atomic refusal of a multi-part command.** No partial commit when one part fails [27].
10. **Output-derived caches after history.** Extents that feed plot fitting must refresh after U and REDO [16].
    X67 covers input caches, not derived state that history restores.
11. **Native-twin oracles.** When the reference is the host's own command, X70(6)'s positive control becomes the
    whole oracle, and a guest with more exact geometry fails [17]. No item says when a twin is a fair oracle.

**Brief classes not exercised by this row.** These are uncredited, with reasons:

- **Snap priority and aperture:** the row selects by pickfirst handle and resolves no point.
  `pick_object` (`session/picking.rs:171-182`) and `SnapIndex` are not on its path.
- **Block insertion scale and rotation:** the row has no blocks.
- **LISP-routine and UNDO BEgin/End grouping** of a guest command: not issued.
- **PNG and PDF plots, and the viewport frame:** not compared.

A pick-driven row (CC112) is the natural next row for snaps.

## 8. Validation (measured)

I validated on a scratch copy in `~/.cache/p23-1213/val`: `joins` and `gates` were copied from plugins-home, then
this folder's `cadcraft.tsv` and `gates-cadcraft.tsv` were installed. All commands ran from plugins-home with
`tools/xtask/target/debug/xtask`.

| Command | Result |
|---|---|
| `joins docs` (installed) versus `joins docs <val>/joins` | both exit 0. The only differences are seam-usage counts for the seams the row adds (CC-01 12→13, CC-02 3→4, CC-09 2→3, CC-42 14→15, CC-43 13→14, CC-44 1→2). The cadcraft line is unchanged: 100 rows, 25 paper, 69 partial, 1 blocked, 5 host-only, 110 missing operations, 98 distinct shapes, 0 repeated nulls |
| `seams <val>/joins ..` | `seams 780 verified` |
| `joins docs --hash cadcraft CC125 <val>/joins` | `64a1203a1a36bf14` (the probe's FNV-1a agrees) |
| `joins docs --gates cadcraft <val>/joins` without reviews | exit 1, "review RB164-cc-review.md: No such file" and the same for RB165 |
| the same with two stand-ins whose only verdict line is `Verdict CC125: accept 64a1203a1a36bf14` | exit 0, `CG1/CC-R1 1` |

The stand-ins were then deleted, and `<val>/work` is empty. Nothing under `docs/system/plan/joins` or
`docs/system/plan/gates` was edited.

**README recipe measurement.** The recipe for adding an app worked as written for the validator. There was one
friction point: the `--gates` and `--hash` flags come **before** the joins directory (`joins docs --gates cadcraft
<dir>`), not after it as the brief's wording suggests.

## 9. Not verified

- **Every expected bit is the twin's, not mine.** The probe's native port is paper. The three bit patterns in C1
  (for example `6.123233995736766e-16`) are what my port of the pinned functions prints. A runner must confirm them
  against the real twin.
- **Plot bytes.** I did not confirm that SVG plots are deterministic at the pin, or that `lineweights` changes them.
  I also did not confirm that the native writer emits no time-dependent header variable (grep evidence only). If
  either fails, C1's byte equality must narrow to the geometry and header fields.
- **The extents cache is hypothetical.** I found no extents cache in the files read, so StaleExtents is a plausible
  host fault, not a pinned one.
- **Thickness on saved LWPOLYLINE,** through `thickness(w, e)` (`dxf_write/entity.rs:1015`), is read but not
  traced to the reader.
- **The guest command's API shape** (`command` with pickfirst, typed distance and two `offset` calls in one
  transaction) follows the row and cadcraft.md. It is not checked against an SDK build.
- **The MCP and LISP routes** that change the source were not traced (uncredited).
- **Strength of the measured results.** One writer built the model and the faults. A reviewer can build a 32nd fault
  outside this catalogue, and X70(7) says such a fault goes into the catalogue without a new round.
