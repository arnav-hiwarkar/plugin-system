# RB41 · MaterialCraft MN112 round 2

**Reject MG1 and MG2.** Both directions of a false route receipt fail. A zero-weight shortcut, a near-zero flush and a cache rounding only its key survive the supplied draws. A correct implementation cannot literally supply the prior file requested in case 4. The forced fallback also lacks a second GPU operation.

**Scope · 13 December 2026 UTC.** I ran `tools/xtask/target/debug/xtask joins docs --hash materialcraft MN112 docs/system/plan/work/P12-materialcraft-gates` in plugins-home. It printed `7c7e194bb258e184`. Both [manifest entries](P12-materialcraft-gates/gates-materialcraft.tsv#L2) bind [line 40](P12-materialcraft-gates/materialcraft.tsv#L40) and name RB41 and RB42. I checked that directory against `2d373d8`. All case and held clause references below refer to that line. The rules at that commit are [joins/README.md:41](../joins/README.md#L41), [README.md:63–65](../README.md#L63) and LEDGER.md:449–451. X68 leaves the obligations in the row until a versioned mechanism runs. [MX1:26–44](MX1-finding-classes.md#L26) distinguishes a bad cache key, a missing endpoint, a false route and a missing check on the artifact.

Pass and fail below describe the observations a runner would get with the other requirements met. There is no running adapter here.

## Findings and paste-ready changes

### 1. The guest can return B whenever either weight is zero

**Always escapes.** Check zero total first. If either remaining weight is zero, return B. Otherwise run the real mean. Case 3 tests only (0,1) at the boundary. Case 4 refuses (0,0). All held weights are positive. The credited interval is [0,1] for each weight. At (1,0) the shortcut is wrong in two quadrants by 2 grey units. RB31's wider-weight concern is closed, but the opposite legal endpoint is missing under X67 (14).

**Paste.** Also run case 3 at (1,0) on both sinks and routes. Require N and the direct output to equal A exactly, −0.5 in the left half and 1.5 in the right half.

### 2. No fixed small output tests the 1e−5 tolerance

**Escapes all eight draws.** Replace any result of magnitude below 2e−5 with zero before returning it, or do this at the writer. In the independent replay the smallest nonzero absolute N and D were 0.0118311 and 0.0240034 grey units. The direct fixtures have either zero or magnitude at least 0.5. The signed stamps distinguish clipping but leave this band empty. A new draw might expose cancellation in a mixed stamp. X67 (14) requires a fixed witness. The report's evidence ends at (13).

**Paste.** On each sink and route add a fixed two-pixel witness to a separate F32 Switch control with h = 0.5, q = 0.75 and weights (0.25,0.75). At the first pixel set both inputs to f32(1.5e−5), at the second to f32(−1/6 + 2e−5). Require the first N and the second D to be strictly between 1e−5 and 2e−5 after storage in the reference and compare both planes at 1e−5. N is the normalized mean, the direct output copies N and the held output copies D from Switch. Errors never exceeding the stated numerical tolerance are uncredited.

The two references are about 1.50000e−5 and 1.50055e−5. The ordinary whole-plane checks still apply.

### 3. Rounding the cache key escapes even with exact weight receipts

**Escapes by construction.** Use the exact ordered inputs, extent, module, sink, route and wB, but index by wA rounded to 0.005. Compute and receipt the real weights on a miss. Within a draw any two distinct wA values are separated by at least 0.05. The fixtures do not collide either. The held quantizer test changes arithmetic. The reuse check catches a wrong predecessor only when a collision actually occurs. With the same input bytes and wB = 0.75 my added pair collided and returned a stale value off by 0.00149773 grey units at (A,B) = (1.5,−0.5).

**Paste.** With case 3 inputs fixed and wB = 0.75, prime and verify a warm hit at wA = f32(0.25025), then set wA = f32(0.25125) without clearing the cache. Compare the first delivery on each sink and route against the normalized mean and enforce the exact weight bits on dispatch and reuse.

### 4. The route comparison works, the negative control does not isolate N

**Decided both ways.** Case 1 and the held requirement that every route receipt equal the runner trace and route under test reject GPU execution receipted as host-kernel and kernel execution receipted as gpu-plan. The reverse route request also fails either mismatch. A guest-authored trace alone fails the runner ownership requirement. A silent fallback on the normal GPU run fails even with an honest kernel receipt. On a hit the decisive evidence is the cold producer's trace.

**Control gap.** A recorder that infers GPU from any GPU work in this cook can agree with all three cold observations if only N can run on GPU. They are kernel, GPU, kernel. With another GPU operation in the control the last inference is GPU and fails. The ban on graph counts is explicit, but G2 cannot produce that discriminating observation at this pin. The ordinary device branch covers blur, directional blur and directional warp. The grouped Switch path requires a directional warp. G2 has none. A literal demand that the other nodes run on GPU would fail a correct host. A warm fallback can also produce no new dispatch trace. The control must be an explicit exception to the normal GPU prohibition.

P12b's `probe/src/main.rs:871–881,949,1037–1039` assigns the requested route to the graph-counter fault even during the control. It supplies a trace on a cache hit too. That explains W14 without measuring another GPU operation. A queue submission alone also does not identify the bytes that completed. A host can submit the correct work and deliver a different, numerically close buffer without changing that observation.

**Paste.** In a separate cold control only, withhold N's plan and require a fresh host-kernel dispatch for N. Feed D to both ports of a second, independently identified placement at equal weights and export or preview its output. Require a fresh gpu-plan completion for that placement in the same cook and compare its result to D. For each dispatch the runner binds the actual completion and returned bytes to the sink, attempt, placement and route. On reuse verify the cold producer's trace without requiring a new submission.

### 5. File custody and the prior target are incomplete

**Correct-host blocker.** Case 4 requests the case 1 file. Case 1 only previews. Also, a literal string for `colorSpaces` fails parameter parsing. The raw choice belongs under the output identifier.

**Wrong writer passes.** Supply a correct hash in case 2 and omit the closed-file digest only for held bakes. Held checks decoded RGB, extent and N reuse, with no file digest check. Its RGB wording also leaves extra channels open. Case 1 binds the returned hash, but the held dispatch equality explicitly lists only consumed bytes. A wrong returned digest on a never-reused dispatch lacks the later predecessor check. [P12b's summary](P12-materialcraft-gates/report.md#L35) cannot add obligations to the hash.

**Paste.** Before case 4, bake G1 at (0.5,0.5) successfully and retain that file at the identical target name for the occupied-folder refusal. Set colorSpaces to a map from the actual output identifier to raw. On every successful bake including hits, require exactly R, G and B as equal F32 channels at the requested extent and match the receipted SHA-256 against the verifier's hash of the closed file. On every successful dispatch apply all case 1 fields and independently recompute both plane hashes, including for a result never reused.

## RB31 closure by clause

| Earlier finding | Round 2 decision |
|---|---|
| Backend, producer and control | Both receipt mismatches fail the held three-way comparison. Completion and the other GPU operation remain open in finding 4. |
| Clamped A, B, both or output | Closed by case 3 and held cells 0–3. The smallest maximum B-only clamp error in my replay was 0.136262 grey units. Cell 0 stays negative and cell 1 above one for N and D. |
| Weight clamp and six inputs | Closed for the stated scope by the held two-port subset and [0,1] weights with positive total. Inputs 3–6 and wider weights are uncredited. Finding 1 concerns a legal endpoint. |
| Stale exchange and its inverse | Closed by class 6, the second swap on return, ordered capture and both plane comparisons. The mixed stamps alone gave at least 0.179141 grey units of maximum swap error. An ordered key is correct. |
| Reconnect after exchange | Closed by class 5 following genB and the inverse following genC. The two named edges are asserted after each step. Five of eight orders exchange first. A stale source on the other port failed 64 of 64 forward and return checks. |
| Undo of request size and binary edits | Closed by class 7, the final-class redraw, one Undo, the third value and reverse return skipping restored classes. Bake size is restored by request. |
| Same cook, fresh targets and refusal | Held explicitly captures N before clearing, including on hits, and compares first deliveries after restore. Successful exports get fresh folders. Case 4 still needs finding 5. |
| RGB float, U8, half and direct staging | Case 2 fixes the channel conflict. Its second pair gives 0.915625 versus 0.91552734375 at the origin. That suffices for W18's unconditional direct-only staging. Held admission tests both reduced D writers. Rounding only cell 2 of D to half then widening failed 1,558 of 1,592 modeled bakes. File custody remains open. |
| X67 (1)–(8) | Held names eight classes, 1,024 forward transitions per sink, restoration, sink-specific reuse, recorded f32 values including three direct phases, first comparisons, Undo and eight draws. The fixed shifts test every lit column. |
| X67 (9)–(13) | Six signed shifts from six states cover all four settings of each of 21 pairs. Continuous levels, endpoint effects, the return pass and the exclusions for triples and adjacency are explicit. See findings 1–2 for (14). |
| X66, cold predecessors and rebuild | Held binds ordered input capture, echo, sink, route, module, weight bits and served bytes to a named cold attempt. Missing or substituted predecessors fail. Case 5 requires fresh dispatch after rebuild. See findings 4–5 for the remaining dispatch checks. |
| Arithmetic | The held f64 model and 1e−5 allowance permit different operation orders. The binary16 fault now specifies input, weight and result rounding. |
| Seams | MC-08, 13, 17, 21 and 22 are added. MC-07 is correctly excluded. The command paths are cited. The registered symbols remain incomplete. |

**Seam repair for the lead.** Register the outer swap, explicit reconnect and function edit at the paths below and add their IDs to the row and evidence. Give `set_param` its own symbol while preserving the move seam for other rows. [seams.tsv:588](../joins/seams.tsv#L588) still resolves MC-22 to `move_nodes`. These edits are host actions. Guest scope remains none.

## Pinned source checks

Paths below are in `plugins-materialcraft@66008fcf601f` under `crates/{engine,eval,nodes,formats}/src`, abbreviated E, V, N, F. These are source results.

- **Masked Switch works for these stamps.** N/atomic/blend.rs:26–31,85–105 bypasses the selector with a mask. N/atomic/input_resize.rs:77–86 preserves matching extents. For mode 7 and opacity 1, the complement twice preserves mask 0 and 1. N/ops.rs:369–387 evaluates the endpoint with a fused multiply-add and no F32 clamp. For these finite values the selected value is exact. This does not establish arbitrary signed-zero bit preservation.
- **The processor preserves −0.5 and 1.5.** N/function/processor.rs:7–29,74–80,94–117 puts the scalar in channel zero at pixel centers. N/function/arithmetic.rs:91–110 supplies the operations. V/node_execution.rs:457–465,518–527 applies N/output_precision.rs:23–28,43–52 via V/lib.rs:31. F32 skips half and normalized conversion. N/atomic/output.rs:15–18 passes the sized image through.
- **An occupied port is replaced.** E/connection_commands.rs:22–58,69–99,113–128 takes the explicit destination and validates the ports. `crates/core/src/graph.rs:253–261` removes exactly the matching destination pair and appends its new connection. E/wire_swap.rs:12–28, E/embedded_wire_commands.rs:5–10 and E/wire_cmds.rs:80–104 allow distinct compatible sources to feed the opposite ports in one edit. Starting at (S_A,B), swap then reconnect gives (B,S_A) then (C,S_A). Reconnect then swap reaches the same pair. The second swap resolves current sources. V/node_execution.rs:60–80,269–299 hashes in port order.
- **Undo and bake.** E/embedded_edit_commands.rs:43–68, E/node_cmds.rs:158–209 and E/graph_cmds.rs:149–162 edit the document. E/document_history.rs:13–22 and E/document_history_commands.rs:45–49 support the single Undo. The adapter must expose N's ports and parameters for validation. E/material_options.rs:81–129 changes a copy and checks errors before encoding. E/session.rs:654–665 lists node IDs and error text. A typed zero-total error still needs adapter support.
- **Capture and artifact.** E/session.rs:572–583 publishes the preview. V/node_execution.rs:318–332 and V/graph_execution.rs:125–139 retain the hit's output in the cook. E/material_bake.rs:102–119 calls E/material_options.rs:134–143, so a hook immediately after line 135 can see N before clearing. V/graph_output.rs:15–16 lists the output image. E/export_request.rs:52–76,109–124 parses the map. E/file_cmds.rs:471–487,499–522 stages after cooking and rejects an existing ordinary target. F/image.rs:114–145 repeats grey as RGB F32. Cargo.lock:1282–1284 pins `craft-libs@038a272f9c08`. Its `crates/image-codecs/src` format.rs:355, fidelity.rs:127–148,194 and codecs/exr.rs:437–465 preserve those float channels.
- **GPU evidence remains unbuilt.** E/session.rs:564–568, V/node_execution.rs:477–511, V/gray_filter_graph.rs:44–47,112–115 and V/gpu_work.rs:15–32 establish the device restriction in finding 4. The clean kit at `7c9c70be34e1` has only ext-core and ext-store under crates. I found no route trace or dispatch or reuse receipt there. An absent runner trace cannot earn GPU credit.

## Reproduction and limits

From `~/.cache/rb41-1213/` with TMPDIR and CARGO_TARGET_DIR set to its tmp and target subdirectories, I ran:

```text
cargo run --offline -j 3 --release --bin rb41 -- ~/.cache/p12b-1213/run-all.txt
cargo run --offline -j 3 --release --bin admission -- reference
```

The independent probe is `src/main.rs`, SHA-256 `acda5f6eabc712a9178f379a15ee7588f081af6f5e70004faea79bcbd26f2ea7`. Input SHA-256 is `c3c855bfbe6841fe58488acec0c7112368dc78681e130557917965e1476ad7de`. Results are in `run.txt`. I replayed 3,184 held deliveries and 81,018,880 pixel positions. The mask endpoint model had zero mismatches. The smallest change across 165,888 lit-row columns was 6.3870472e−5 grey units. The probe uses f64 references and f32 phase edits. Its topology, route and cache checks are models.

I separately copied P12b's probe and added admission counters at `src/bin/admission.rs:636–637`. The eight streams in [report.md:50–98](P12-materialcraft-gates/report.md#L50) took 108,842 candidates. Only 10 passed the draw rules. Two then failed the bake lit-row check and eight passed admission (`counts.txt`, `admission.txt`). Correct [report.md:116](P12-materialcraft-gates/report.md#L116) to attribute most rejections to the draw rules. This run reproduced the writer's reference pass. It is not an independent recomputation of all resampling margins.

I did not run a host, guest, GPU, actual cache, export or decoder. The route checks are conditional on independent runner instrumentation.

Verdict MN112: reject 7c7e194bb258e184
