# P12 · MaterialCraft MN112 converted under X66 and X67

**13 December 2026, 18:17–18:45 UTC.** Writer P12 (Opus Medium). Design only. No MaterialCraft build, guest or export ran.

## Answer

**Yes.** The X66 and X67 template carries over to a node-graph host. MN112 (BW Average Blending, a weighted average of two image inputs) is converted. Its output feeds a host blend node and an output node, and the row checks both the preview sink and the bake sink.

- The row is in `materialcraft.tsv`. Only line MN112 changes: acceptance, status (`paper+converted`) and an appended evidence note. Seams, operations, scopes and the other columns are unchanged.
- Row hash: **`830abc3bcf1cc720`**.
- Proposed gates: **MG1/MC-R1** (preview) and **MG2/MC-R1** (bake). Both are in `gates-materialcraft.tsv` and name `RB31-mc-review.md` and `RB32-mc-review.md`. Neither review exists yet.
- Nothing is installed.

One finding changes the P4 question. **On this host, the cache that keys on upstream IDs is not the host's own cache. It is the plugin entry's cache, if the kit lets it be one** (source, below). The host's node key chains upstream *result keys*, so it does not have the brief's hard counterexample for native nodes. But that key has no module digest. It is a 64-bit `DefaultHasher`, and a hit on it issues no receipt. The row therefore forbids serving the plugin node from the host key without a kit reuse receipt. It also adds a rebuild case.

## Which row and why

MN112 is in the study's 100-ID sample (row 50 of `joins/materialcraft.tsv`). It adds a custom node, a blend, whose output must feed further graph nodes and a preview. Its old acceptance asked for 0.5 from blending 0 and 1 at equal weights, and for refusal of a zero denominator. Two other candidates were considered and rejected:
- **MN141**, a normal-map directional mask: it needs a tangent basis and mesh input. That adds a scene sink this row does not need.
- **MN145**, a ten-mask blend: it has the same cache shape with more ports, and 16-bit storage would add a quantizer.

With a two-port average, the reference is one exact formula. Port order (swap) and port source (reconnect) are therefore both observable.

## Host trace at plugins-materialcraft 66008fcf601f (source, read with `git --no-lazy-fetch show`)

| What | Where | Consequence for the row |
|---|---|---|
| Node key | `crates/eval/src/node_execution.rs:269-299` | `hash_of` covers def, parameters as JSON, `(w, h)` after the preview cap, seed, tiling, format, size fields, `input_keys`, resource hash, subgraph digest, graph-input image key and variable key. No package or module digest. `DefaultHasher` is 64 bits. |
| Upstream part of the key | `node_execution.rs:70-80` | `input_keys` holds each upstream node's **result key** XOR its port index, in port order. An edit two nodes up changes that node's key, which changes every key downstream. So native nodes do **not** have the brief's upstream-ID counterexample. |
| Graph-input images | `crates/eval/src/cache_key.rs:12-55` | Content hash of the pixel bits, memoized by live allocation behind a `Weak`. G2 has no graph inputs and holds them out. |
| Hit path | `node_execution.rs:318-334`, `crates/eval/src/cook_reuse.rs:40-63` | A hit returns the stored outputs with `cached: true` and issues no receipt. |
| Failure | `node_execution.rs:37-40,163-174` | A failed node returns a magenta `error_image` with `error` set. Case 3 forbids crediting it. |
| Preview cap | `crates/eval/src/options.rs:19-20`, `node_execution.rs:162` | `max_size` limits `(w, h)` before keying. Preview and full results at different sizes therefore get different keys. |
| Bake path | `crates/engine/src/material_bake.rs:102-119` → `material_options.rs:81-131` → `file_cmds.rs:453-481` | Export cooks with `options.max_size = None`. It cooks against **the same `session.cache`** (`material_options.rs:126`) with fresh preview sampling, "using the same keys as a first preview" (`:116-117`). Equal-size entries are shared across sinks. That sharing is legitimate, but X67 (2) gives it no credit. |
| Export size | `material_options.rs:91-112` | `size` rewrites `graph.size` and sets output nodes to `RelativeToParent`. Input-free generators follow the parent. |
| Commands used by the walk | `graph.node.param` `node_cmds.rs:28-34`, `graph.function.edit` `embedded_edit_commands.rs:12`, `graph.connect` `connection_commands.rs:10`, `graph.wire.swap` `wire_cmds.rs:33`, `graph.size` `graph_cmds.rs:16`, `edit.undo` `document_history_commands.rs:45`, `file.export` `file_cmds.rs:37-41` (exr, depth 32, colorSpaces raw "write values unchanged") | Every walk edit is a host command. No guest operation is involved. |
| Oracle primitives | `$pos` = ((x+0.5)/w, (y+0.5)/h) at `crates/nodes/src/function/processor.rs:96-98`. sub, mul, add, abs and floor at `function/arithmetic.rs:97-110`. Switch blend `ops.rs:369-381`. Grey uniform `atomic/uniform.rs`. | The reference needs no host resampler. Every plane is evaluated by the host at the current size. |

### Hard counterexample, decided

1. **Keying on the node's own parameters and upstream node IDs.** Native nodes don't have it (source, row 2 above). A plugin entry cache built that way would have it, because the kit decides the plugin's reuse. The row closes it in three ways. Walk classes 1–3 are edits one and two nodes upstream that keep every node ID and every size. Every reuse binds the SHA-256 of the full current port bytes. And a host-cache hit with no kit receipt fails. **Measured in the probe:** W1 fails on `walk phiA`, `walk o` and `walk g` on both sinks. It also fails on the phase witnesses.
2. **Reusing the preview-resolution result for the bake.** The host's key includes `(w, h)`, so the host itself does not do this. An adapter could. The row puts the baseline bake at 128 px and the preview at 64 px. The bake's first delivery after restore is compared at full size, and the resolution class must beat nearest and bilinear resampling of the old reference. **Measured:** W2 fails at `Bake first delivery after restore` (node plane off by 5.566e-2).

## The three graph decisions

1. **Closed list of cached inputs, and how each is varied.**
   - **Upstream node outputs** vary through three classes, each changing pixels while every ID and size stays the same:
     - class 1: genA's phase pA, two nodes up, through `graph.function.edit`;
     - class 2: the uniform level g, two nodes up on the other branch of M;
     - class 3: M's opacity o, one node up.
   - **Topology** varies through two classes:
     - class 5: a reconnect of port B from genB to genC, which has the same output size;
     - class 6: an exchange of the two links into N in one `graph.wire.swap`.
   - **Output resolution** is class 7, varied per sink: preview graph size 64 → 128 (third value 32), bake export size 128 → 256 (third value 64).
   - **Other classes:** N's own weight wA is class 4. A downstream parameter q is class 8. After a q edit, N's correct result is unchanged and a warm hit on N is correct. The class catches a downstream cache that ignores N's key.
   - **Held and uncredited:** wB, h, every genA, genB and genC slope and phase except pA, F32 storage, the default size mode, tiling, Switch mode with no mask, no graph inputs or exposed parameters, and the frozen package, entry and module.
2. **An edge reconnect between two upstream nodes of equal output size is an edit class** (class 5). The exchange of ports is a separate class (6), because a key over the unordered pair of upstream IDs survives a swap but not a reconnect. **Measured:** W3 (unordered IDs) fails on `walk swapAB`. W4 (upstream output sizes only) fails on `walk reconnectB` and on every content edit.
3. **Preview and bake are two sinks, each with its own receipts.**
   - **Preview:** `Session::cook`, observed in the 2D view of N and of the output node.
   - **Bake:** `file.export` as F32 EXR. The verifier decodes it itself.
   - **Per sink:** restore, compare the first delivery, run the phase witnesses, restore again, prime, check a warm hit whose receipt names that sink, walk, Undo plus a third value, then the return pass.
   - **Credit:** a hit or dispatch on the other sink earns none. This matters here because the host shares one cache across both sinks (`material_options.rs:116-126`).

## Feasibility witness (measured, probe draw 1)

Every value is an f32, printed in shortest round-trip form, so the print is exact. Admission found no tie. Draw 1 needed 912 candidate draws. That count includes both draw-rule and admission rejections, which the probe does not separate.

| Name | Value |
|---|---|
| seed | `0x2c2692ff77ed5c25` (runner root `0x5031323132313300`) |
| aA, bA | 2.03425, 3.473474 |
| pA, pA', pA'' | 0.1043266, 0.5583207, 0.25524834 |
| g, g', g'' | 0.34939295, 0.11270713, 0.54828817 |
| o, o', o'' | 0.5863732, 0.799078, 0.47588298 |
| wA, wA', wA'' | 0.22407709, 0.7381948, 0.51418185 |
| wB | 0.5717009 |
| genB a, b, p | 4.2838535, 4.739095, 0.54051805 |
| genC a, b, p | 3.3914936, 6.131787, 0.8907481 |
| h | 0.21718669 |
| q, q', q'' | 0.52087885, 0.34408146, 0.72363997 |
| order | swapAB, wA, phiA, o, g, reconnectB, q, resolution |
| sizes | preview 64 → 128 (third 32), bake 128 → 256 (third 64) |

**Smallest margins for draw 1.** The tolerance is 1e-5 and the admission bound is 2e-5.

| Margin | Smallest value | Where |
|---|---:|---|
| Change in output D over 2,048 directed transitions (1,024 per sink) | 1.340256e-2 | preview, state `01000000` + o |
| Change in node N, classes 1–7 | 3.895171e-2 | |
| Resolution against nearest and bilinear or box resample, both directions | 1.791823e-3 | |
| Every column under the six phase steps | 1.928303e-3 | |
| Quantizer guests: binary16, 0.01 grid, 0.005 grid, equal weights | 2.384811e-4 | |
| Third value against both earlier values | 9.247662e-3 | |

Draws 2–8 are in `~/.cache/p12-1213/probe-run.txt`. Their smallest margins across all eight draws:

| Margin | Smallest over 8 draws | Draw |
|---|---:|---|
| Output transition | 3.638269e-3 | 5 |
| Resample | 1.577738e-3 | 2 |
| Step column | 1.682650e-3 | 2 |
| Quantizer | 1.435683e-4 | 7 |
| Third value | 7.378679e-3 | 4 |

All are above 2e-5.

## Measured: probe p12-1213

**Location.** `~/.cache/p12-1213/probe/src/main.rs`, SHA-256 `5512936940d33e7b15fccf9c7aca40efd91a06cd98d1b334ee90cf2e8d0426b6`. It is dependency-free Rust (including its own SHA-256; `sha256("abc")` checks to `ba7816bf…15ad`) with no comments.

**Build and run.** Built with `cargo build --release -j 3 --offline` under scratch `CARGO_TARGET_DIR` and `TMPDIR`. A full run takes 8.9 s.

**Outputs.**
- `~/.cache/p12-1213/probe-run.txt` (witness and summary), SHA-256 `8775a59f…28e1`.
- `~/.cache/p12-1213/run-detail.txt` (every failing step of draw 1 per implementation), SHA-256 `d535e6b4…9c47`.

**What it models.**
- **Reference:** the row's f64 reference.
- **Host:** native nodes evaluated in f32 in the host's order: triangle wave via floor, Switch blend via `mul_add`.
- **Plugin cache:** a content-keyed kit cache shared across sinks, receipts as the row states, and an eight-draw admitted walk on both sinks.

It does not run MaterialCraft, decode EXR or exercise host scheduling.

**Results.** `p12probe <name>` exits 0 when the gate passes and 1 when it fails. `p12probe all` exits 0 only if the reference passes and every wrong implementation fails. It did: 11 of 11.

| Implementation | Exit | First failure (draw 1) | Shape |
|---|---:|---|---|
| reference | 0 | none. 528 compared deliveries over 8 draws | |
| W1-upstream-ids | 1 | preview phase step +1 px, node off by 7.406e-3. The walk fails on pA, o and g | brief's hard counterexample |
| W2-bake-reuses-preview | 1 | bake first delivery after restore, 5.566e-2 | brief's hard counterexample |
| W3-unordered-upstream | 1 | preview phase step +1 px. The walk also fails on swapAB | omitted dependency (MX1 class 2) |
| W4-upstream-sizes | 1 | preview phase step +1 px. The walk also fails on reconnectB | weaker identity (CV4 "reduced copy" adapted) |
| W5-lagging-first-delivery | 1 | preview restore after phase step | **P04/P06 stale shape:** CV8 and X67 (6), stale bytes on the first delivery after restore |
| W6-revision-counter | 1 | preview phase step −1 px. The walk also fails on swapAB | **P04/P06 stale shape:** CV10 J7, a counter restored by Undo collides |
| W7-binary16-guest | 1 | first delivery, 4.330e-4 | quantizer |
| W8-weights-on-0.005-grid | 1 | first delivery, 1.124e-3 | quantizer |
| W9-equal-weights | 1 | first delivery, 1.709e-1 | algorithm |
| W10-first-input-only | 1 | first delivery, 5.622e-1 | null |
| W11-weights-on-0.01-grid | 1 | first delivery, 2.428e-3 | quantizer |

The falsifiable test is met. Eleven named wrong implementations exit nonzero, including two P04/P06 stale-cache shapes adapted to this host (W5, W6) and both hard counterexamples. The reference exits zero.

## MX1 class checklist

| # | MX1 class | Closed by (row clause) or why not |
|---|---|---|
| 1 | Known fixtures admit a lookup | Held: post-freeze draws from the runner's generator, replay from recorded values, eight independent draws. Cases 1–2 alone are a finite family and are not trusted alone. |
| 2 | Key omits a dependency | Held: closed list of eight classes walked in a seeded order, with reuse bound to SHA-256 of the full current port bytes at the current extent. Case 4 covers the module digest the host key omits. Measured W1, W3, W4. Open: a dependency outside the closed list (for example an exposed parameter read through `variable_key`) is uncredited, not tested. |
| 3 | Partial refresh or one direction skipped | Whole-plane comparison of N and D after every step. Six phase steps of ±1, ±2 and ±3 px, each admitted only if every column changes. Resolution up and down (walk and return pass). N is a pointwise node, so the class is narrower here than for kernels. |
| 4 | Undo restores a counter that collides | Held: edit.undo, then a third value. A class without one undoes once more. Measured W6. |
| 5 | History boundaries collapse, failed draft poisons | Partly. Case 3 requires a refused export to leave the prior target unchanged. The walk has no failed step by design (every edit valid), so retry after failure is open. |
| 6 | A hit returns damaged bytes hidden by the mix | N's plane is compared separately from D at every step. q ≥ 0.2 also keeps N visible in D. |
| 7 | A legal edit has no observable effect | Admission: every transition changes D, and for classes 1–7 also N, by more than 2e-5 on each sink. Measured smallest 3.64e-3. |
| 8 | Value on the rounding grid | g, h, o, q, wA and wB are at least 0.0005 off the 0.005 grid and not exact in binary16. Admission requires binary16, 0.01, 0.005 and equal-weight guests to miss. Measured W7, W8, W11. |
| 9 | Wrong arithmetic within tolerance, zero sign | Tolerance 1e-5 against the smallest quantizer gap of 1.44e-4. Zero sign is not observable: N is at least 0 and the grey F32 compare is by value. Uncredited. |
| 10 | Missing side, seam or limit | N has no spatial reach, so there is no border case. Limits: zero total weight (case 3), resolution third values 32 and 256. Open: one zero weight with the other positive is not tested. |
| 11 | Declaration stands in for consumption | Consumed-input hash recomputed by the verifier from the planes the host handed over, plus a guest echo. A runner-side capture (MX1 mechanism 4) is not yet built. |
| 12 | A guard ignores one identity | The reuse receipt binds sink, extent and both ports in order. The swap and reconnect classes isolate port identity. |
| 13 | Wrong sink or missing positive run | Two sinks, each restored, primed and warm-checked with sink-named receipts. Other-sink hits earn no credit. Measured W2. |
| 14 | Payload agrees, header unchecked | The verifier decodes the EXR and checks 128x128 (or the current size), one channel and 32-bit float. The file's SHA-256 is receipted. Open: other EXR header fields such as the channel name are unchecked. |
| 15 | Gate route absent from the declared surface | The guest uses only `material.node` and `g.mix`. Walk edits are host commands. **Open:** the compute column lists `host-kernel,gpu-plan`, and the row does not require a route receipt. A second round should require one and credit `gpu-plan` only where a receipt names it, as PR071 case 2 does. |
| 16 | Oracle outside the reviewed line | Oracle, draw rules, closed list, walk, admission and receipts are all inline in the row. This report holds only the witness. |
| 17 | No replayable joint witness | Draw 1 is printed exactly, with seed, order and margins. The probe replays all eight draws. |
| 18 | Ambiguous expected behaviour or units | One f64 formula, absolute tolerance 1e-5 on linear grey values, sizes in px. Host Switch blend flushes subnormals and uses `mul_add` (`ops.rs:370-381`). Those differences are below 1e-6 here (measured: the f32 host model passes). |
| 19 | Fixtures cannot separate algorithms | Case 2 separates the equal-weight guest (0.859375 vs 0.9296875) and the first-input guest (0.71875). Admission requires the named wrong guests to miss at every draw. |

## Capability trace

| Source evidence → user workflow | SDK operation | App seam (plugins-materialcraft 66008fcf601f) | Permission | Falsifiable test and null |
|---|---|---|---|---|
| paper MN112, plugin listing "BW Average Blending", cited in the study's evidence column. Workflow: average two material maps by weight inside a graph, see it in the 2D preview, then export the map. | `material.node`, `g.mix` | `crates/eval/src/node_execution.rs:511` built-in cook attach point (apps/materialcraft.md §4), keyed at `:269-299`. Export through `crates/engine/src/material_bake.rs:102` `export_to` and `file_cmds.rs` `encode_outputs`. Seams MC-03, MC-05, MC-06, MC-25. | none | Case 2: 0.9296875 at (0,0) of the 128 px EXR. The held walk on both sinks. Null: a pass-through leaves D = (1−q)h + qX. |

## Validation

Run from `plugins-home` with `tools/xtask/target/debug/xtask`. The scratch copy of `plan/joins` and `plan/gates` is in `~/.cache/p12-1213/copy/plan/`.

- **Grammar.** `joins docs <copy>/joins` without the manifest fails only on "converted rows need a gate manifest". The row grammar is accepted: 5 semicolons give 6 clauses, 4 cases and 1 held each have one `=>`, and `null:` comes last.
- **Report.** With `gates/materialcraft.tsv` in the copy, `joins docs <copy>/joins` exits 0. Its report is byte-identical to the baseline report of the installed tree, including the materialcraft line (100, 76 paper, 83 shapes, 0 repeated nulls).
- **Gates without reviews.** `joins docs --gates materialcraft <copy>/joins` exits 1, naming the two missing reviews for both gate lines.
- **Gates with stand-ins.** With two stand-in files in `<copy>/work/` containing `accept 830abc3bcf1cc720`, it exits 0 and lists MG1/MC-R1 and MG2/MC-R1. The stand-ins and the `work/` folder were deleted afterwards.
- **Hash.** `joins docs --hash materialcraft MN112 <copy>/joins` prints `830abc3bcf1cc720`.

## Not verified

- No MaterialCraft cook, export or EXR decode ran. Every host behaviour above is read from source at 66008fcf601f.
- Three host behaviours are assumed from source, not observed:
  - That `file.export` with `colorSpaces raw` and depth 32 writes the grey F32 values unchanged comes from its help text at `file_cmds.rs:41`.
  - That a single-channel EXR results for a grey output is unverified.
  - The size behaviour of input-free generators under `size` comes from source comments at `material_options.rs:106` and `size_mode.rs` defaults.
- The probe's host model uses f32 arithmetic in a plausible order. The real pixel processor may fuse or reorder operations. The tolerance margin (smallest admitted gap 1.44e-4 against 1e-5) leaves room, but the order is not pinned.
- The kit reuse receipt, guest echo and route receipt are row obligations. The clean kit at 7c9c70be34e1 has none of them (X68 mechanisms 3 and 4 are unbuilt).
- The probe does not separate draw-rule rejections from admission rejections. Candidate counts per admitted draw ranged from 44 to 3,073.

## For the lead

- **Seams.** Seams are unchanged under the P10 rule (product needs only, never drop). The walk relies on MC-07 (`edit_links`), MC-08 (history), MC-13, MC-17 and MC-21 (export) and MC-22 (`set_param`). These are product needs of any placed node, and adding them is the lead's call.
- **Kit and adapter.** The host's node key omits the module digest, and its 64-bit key gives no receipt. A plugin `material.node` must be reused only through the kit constructor (X68 mechanism 3), or this host stale-hits after a rebuild with an unchanged def string. This is an adapter requirement for P4: on a graph host, the plugin's cache identity must come from the kit, not from the host's structural key.
