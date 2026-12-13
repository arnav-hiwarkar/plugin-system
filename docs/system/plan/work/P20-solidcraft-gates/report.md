# P20 · SolidCraft SO121 as a gating row (SG1/SO-R1)

## Round 6 · 13 December 2026 UTC · P20f

[SO121](solidcraft.tsv) has fingerprint `42b429b8db1486c6`. The
[manifest](gates-solidcraft.tsv) calls for RB205 correctness and RB206
recomputation. [RB177](../RB177-so-review.md) rejected Round 5: the
Shells clause counts only face shells, so a host that leaves a wire or
vertex shell inside Stock passes with p = 1.
[RB178](../RB178-so-review.md) accepted the recomputation. Round 6
changes only SO121's comparison, acceptance and evidence fields. The
workflow, P, the generator, admission, fixed controls and all eight
draws are as in Rounds 4 and 5.

**What changed in the row.** Five edits, all on line 65 of the study copy:

1. A **Counts** clause after the Shells clause. At the same deliveries
   (every first delivery of Stock from P(2) on), require
   `kernel.faces`, `kernel.edges`, `kernel.vertices` and the merged
   `faces`, `edges` and `vertices` to equal the six integers the pinned
   native control reports: one six for bare Stock before F3, one for
   drilled Stock after F3. The live control records them on C1 and
   must report the same six on every fixed control. Any differing
   native value blocks credit.
2. The mesh shell partition now states its key: edges are keyed by
   their two endpoints' f32 coordinate bits after signed-zero
   normalization, as the pairing check keys them.
3. The reject list adds "wire and vertex shells, embedded wire edges,
   partitions between material regions, vertex merges".
4. Scope adds one residual: record edits that keep all six counts, one
   face shell, `closed`, volume, area and every listed sample and face
   check (see the hard counterexample).
5. Evidence names Round 6, P20f and the count sources.

### Source for the counts

Citations are at `solidcraft@979804475607c41c923b03001259d636a620a88f`
under `crates/` unless marked. Checkout HEAD `2979eefe299d`, read with
`git --no-lazy-fetch show`.

| Fact | Pin |
|---|---|
| A record shell is `Faces` (with embedded `wires`), `Wire` or `Vertex`. A wire or vertex shell lies in one region. | `solidcore/crates/solidcore-record/src/brep.rs:98–125` |
| Every record edge names two vertices, `[start, end]`, equal for a closed edge. A wire edge has no uses. | `solidcore/…/brep.rs:190–210` |
| `face_count`, `edge_count` and `vertex_count` are the record's full lists, every shell kind included. `face_shell_count` keeps only `Faces`. | `kernel-api/src/topology.rs:424–472` |
| `measure` fills `faces`, `edges`, `vertices` from those counts, `shells` from `shell_count`, and `merged` from `merged_topology` | `kernel-solidcore/src/measure.rs:20–56` |
| `merged_topology` walks **every** record edge, wire edges included, welds vertices by position and edges by ends and mid point, merges faces on the same surface, and counts vertices only where edges end | `kernel-solidcore/src/topo.rs:575–736` |
| `inspect.measure` reports merged `faces`, `edges`, `vertices` and `kernel` {faces, edges, vertices, shells} | `engine/src/cmd/inspect.rs:291–310` (302–306), `engine/src/schema/inspect.rs:1056–1058,1093–1097` |

So a vertex shell adds one to `kernel.vertices` and nothing to the
merged counts. A wire shell or embedded wire adds to `kernel.edges`,
`kernel.vertices` and the merged edges. A partition between material
regions is a face, so it adds at least one to `kernel.faces`. A merge
of two real vertices removes one welded position from the merged
vertices.

The six native values are not stated in the row. They come from the
pinned live control, because the probe below models the record, not
SMLib. They do not depend on r or H across the held domain: the 1 mm
hole stays inside the top cap (r − 0.5 mm > 0 in every admitted state)
and above the bottom (H ≥ 1.5 mm), so no face, edge or vertex appears
or merges as R moves. **Unverified:** that SMLib keeps the same face
split and seam edges for every r and H. The row makes this
falsifiable: a differing native six on any fixed control blocks credit.

### Closure, finding by finding

| RB177 item | Round 6 closure | Measured (model) |
|---|---|---|
| Vertex shell inside Stock (any place) | Enumerated: `kernel.vertices` +1 | Fails bare and drilled. Passes with the kernel counts removed. |
| Wire shell, open or closed | Enumerated: `kernel.edges` +1, `kernel.vertices` +1 or +2, merged edges +1 | Fails bare and drilled, on kernel and merged counts each alone |
| Embedded wire edge in the face shell | Same counts as a wire shell | Same as the open wire row |
| Second escape: Stock split into two material regions sharing a face | Enumerated: the partition is a face, and the side splits | Plane at mid-height: kernel 7/8/5 against 5/6/4 drilled; merged faces 6 against 5. Fails. |
| Shell partition key unstated | Row states f32 bits after signed-zero normalization, as pairing | RB177's 1-ulp and 2π seam splits fail pairing as before. Index-only splits with equal bits are the same file, so not a fault. |
| Report gloss "half-size 0.15 mm" | Corrected below | RB177's bounds quoted, not recomputed |

The Round 5 count of face shells stays. So RB170's voids still fail.

### Hard counterexample · a stray vertex plus a removed real vertex

The brief's host adds a vertex shell and removes one real vertex, so
`kernel.vertices` is unchanged. In the pinned record every edge names
two vertices (`brep.rs:203`). So removing a real vertex means either
removing its edges, which changes `kernel.edges`, or retargeting them to
another real vertex. Retargeting keeps all three kernel counts. But the
retargeted edges now end at an existing welded position, so
`merged_topology` sees one fewer vertex: bare 2→1, drilled 4→3 (rim top
onto rim bottom, or hole top onto hole bottom). **Merged vertices catch
it; the face and edge counts do not.**

A host can go further. In drilled Stock, remove the side seam edge,
add one open wire shell (two new vertices) and merge two pairs of real
vertices. The probe gives kernel 5/6/4 and merged 5/6/4, equal to the
native model. `closed` stays true (no single-use edge), one face shell
remains, and volume, area and every sample are untouched if SMLib
integrates the faces unchanged (**unverified**). This is the new
residual in item 4. It needs four coordinated record edits and an
invalid geometric record (edges whose vertex is not at their curve
end). No count clause can close it, because the counts are equal.
Only a record or face-graph comparison would.

### Model probe

**Measured, model only.** `~/.cache/p20f-1213/probe` is a new
dependency-free Rust probe. It builds symbolic records for native bare
Stock (faces side, top, bottom; edges top circle, bottom circle, seam;
two vertices) and drilled Stock (adds hole wall, hole floor, hole top
and bottom circles and hole seam; two vertices). It computes kernel
counts as list lengths and merged counts with a line-by-line port of
`merged_topology`'s welding, face union, degree and closed-loop steps
(`topo.rs:575–736`), positions as symbols. Cone apexes and pinches are
absent and left out. **Assumed:** `edge_faces` returns each face once,
so a seam counts as one merged edge on its face. The native merged
values printed depend on that; the pass and fail verdicts compare a
host with the native model under the same rule.

```sh
cd ~/.cache/p20f-1213/probe
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo build -j 3 --offline --release
TMPDIR="$PWD/tmp" ./target/release/p20f > out
```

| File | SHA-256 |
|---|---|
| `Cargo.toml` | `73d46eeace8f2855e47e746e1b8a6c70ebe137f41891a19ed94b06ff659c72b1` |
| `Cargo.lock` | `58c9ccca6e1d444aee838778d7f7ae0c3a62ef443bfaa6321fe29168130b85f3` |
| `src/main.rs` | `436eb44bc80ab3e8524e2ab4b4768c327fb194990042e6480392c0713b398380` |
| `out` | `a0edf914063307666b814c758d16998c5884e5cf968aee600f19cccd81fb3748` |

Complete `out`. Columns: kernel faces, edges, vertices; merged faces,
edges, vertices; face shells; verdict with both count sets, kernel
counts only, merged counts only.

```text
record                                            kernel fev  merged fev shell   both kernel merged
native bare                                        3   3   2   3   3   2     1   pass   pass   pass
bare + vertex shell                                3   3   3   3   3   2     1   FAIL   FAIL   pass
bare + open wire shell                             3   4   4   3   4   4     1   FAIL   FAIL   FAIL
bare + closed wire shell                           3   4   3   3   4   3     1   FAIL   FAIL   FAIL
bare split in two regions                          5   5   3   4   5   3     1   FAIL   FAIL   FAIL
bare: rim_top onto rim_bot + stray vertex          3   3   2   3   3   1     1   FAIL   pass   FAIL
bare: seam removed + wire on c_bot                 3   3   2   3   2   2     1   FAIL   pass   FAIL
native drilled                                     5   6   4   5   6   4     1   pass   pass   pass
drilled + vertex shell                             5   6   5   5   6   4     1   FAIL   FAIL   pass
drilled + open wire shell                          5   7   6   5   7   6     1   FAIL   FAIL   FAIL
drilled + closed wire shell                        5   7   5   5   7   5     1   FAIL   FAIL   FAIL
drilled split in two regions                       7   8   5   6   8   5     1   FAIL   FAIL   FAIL
drilled: rim_top onto rim_bot + stray vertex       5   6   4   5   6   3     1   FAIL   pass   FAIL
drilled: seam removed + wire on c_bot              5   6   4   5   5   4     1   FAIL   pass   FAIL
drilled: hole_top onto hole_bot + stray vertex     5   6   4   5   6   3     1   FAIL   pass   FAIL
drilled: seam out, wire in, two vertex merges      5   6   4   5   6   4     1   pass   pass   pass
```

The "seam removed + wire on c_bot" host welds an embedded wire onto the
bottom circle and drops the seam. Under the assumed `edge_faces` rule
merged edges fall by one. If `edge_faces` instead lists the side face
twice, the seam is skipped and this host passes all six counts; it is
then inside the item 4 residual.

### Ablations

Every host is draw-independent: the native six are constant over the
held domain, and RB177 showed the vertex and wire shells pass every
other clause at every state. So each verdict below holds in all 592
sessions (336 fixed, 256 drawn) or in none. This is derived from the
model rows above, not enumerated per session.

| Host | Full row | Counts removed | Kernel counts only | Merged counts only |
|---|---|---|---|---|
| Vertex shell, bare or drilled | 592 fail | 592 pass | 592 fail | 592 pass |
| Open or closed wire shell, embedded wire | 592 fail | 592 pass | 592 fail | 592 fail |
| Two material regions | 592 fail | Fails `kernel.shells` only if the partition forms a second face shell (unverified); else 592 pass | 592 fail | 592 fail |
| Vertex merge plus stray vertex | 592 fail | 592 pass | 592 pass | 592 fail |
| Seam out, wire in, two merges | 592 pass (residual) | 592 pass | 592 pass | 592 pass |
| Native reference | 0 fail | 0 fail | 0 fail | 0 fail |

Each half decides something. Without the kernel counts the vertex shell
passes. Without the merged counts the vertex merge passes. Without the
whole clause both pass, as RB177 found.

### Earlier faults and RB178's figures

The Counts clause only adds a conjunct, and the native reference passes
it by definition. So no implementation that failed in Rounds 1–5 can
pass. Nothing in the generator, fixed controls, P or admission changed.

| Figure RB178 reproduced | Round 5 | Round 6 |
|---|---|---|
| Eight seed words, 16 specs, all on attempt 1 | As in the transcript below | Unchanged |
| Draw 0 and draw 1 full specs | As printed in RB178 | Unchanged, same transcript |
| C1 drilled V, A | 941.692397913541 mm³, 537.212343763855 mm² | Unchanged |
| RB170 void ΔV, ΔA, shells | 0.0045 mm³, 0.155884572681 mm², 2 against 1 | Unchanged |
| `body.rs` `shell_count` | 5316–5320 here, 5222–5226 at seam pin | Unchanged |
| Seams | 780 verified | 780 verified |

**Round 5 probe rerun.** A copy of `~/.cache/p20e-1213/probe` in
`~/.cache/p20f-1213/p20e-rerun` (`src/main.rs` SHA-256 `70ef14d8…7faf`,
the Round 5 value) built and ran twice. 152 of 158 lines match Round 5's
`out` byte for byte. The six others are the C1 mesh cavity lines. They
differ only in the last digits of the per-shell volume and area sums
(for example 899.2500458030174 against 899.2500458030172 mm³), and the
two runs differ from each other too (`out` `07a7a355…b8ca`, `out2`
`4db715f3…6077`). Every count, `count_ok` and `orient_ok` value is the
same. So Round 5's `out` hash `d4204166…828f` is **not** byte-for-byte
reproducible: the per-shell summation order follows a hash map. The
fault verdicts are. RB178 did not rely on that hash.

**Changed figures.**

| Figure | Old | New |
|---|---|---|
| SO121 fingerprint | `e63a4a36714f0537` | `42b429b8db1486c6` |
| Study copy SHA-256 | `f8b2c26fef1285ab0efd35a3214f093ba316517c639c0c36b0462a1111bc95db` | `127d0da4d7efcf4d9f8014fb3786625e4697006f2466ecbee74638170abe079d` |
| Manifest reviews | RB177, RB178 | RB205 (correctness), RB206 (recomputation) |

### Correction · the Round 5 residual gloss

Round 5 said: "a cap dent of half-size 0.15 mm is still caught; a
smaller one may not be". That holds for the octahedral dent only.
RB177's bounds (source reading and model, not recomputed here) show a
flat pocket 1e−5 mm deep can cover at least 0.39·r of radius, about 15%
of the cap, in every state, and a smooth dent can be up to 0.078 mm
deep. So faults inside the residual can be millimetres wide when they
are shallow. The row's wording (area within 1e−6·A, volume within
1e−6·V, missing every sample) is unchanged and already exact.

### Replay from this section

The generator and draws are Round 4's. They are repeated here so this
section replays alone.

**Reference.** Label classes 0=w, 1=d, 2=h and 3=E. User lengths are in the design unit.
Use binary64 and s=1 mm or 25.4 mm per unit. E and allowance a are always in mm.
Set L=(s·w+E,s·d,s·h). For axis k from 0=X,1=Y,2=Z, set p=(k+1) mod 3, q=(k+2) mod 3.
R gives r=hypot(Lp/2,Lq/2)+a, H=Lk, base −H/2 on k and zero elsewhere, axis +k.
The single class table is X→(d,w), Y→(h,d), Z→(w,h) in (cross,height) order.
This applies to group, reopen, witnesses **and** last-class selection. E changes the Box
length expression. It never names a user parameter or replaces w in that table.

**Generator.** After candidate freeze use a runner-private 64-bit word B, recorded with the
draws. This replay uses B=`0x5c0d121300000001`. For i=0 through 7 set x to
B + `0x9e3779b97f4a7c15` × (i+1) modulo 2⁶⁴. Block a zero seed. Each next word uses unsigned
64-bit x, truncating each left shift. XOR x with x shifted left 13, then with the updated x
shifted right 7, then with the updated x shifted left 17. Return x. For grid [lo,hi] with
step g take k=next mod (1+round((hi−lo)/g)). Snap lo+k·g by rounding to the nearest
integer count of steps, then rounding the product with g to its grid decimals. Positive
ties round up. Equivalently select an integer grid tick and divide by 1000 or 10000.
No off-grid half tick is drawn.

1. Draw mm on axis i mod 3 and then inches on (i+1) mod 3 from that stream. Even i
   ends the mm walk on cross and the inch walk on height. Odd i reverses those roles.
2. Per design the first 11 words select baseline w,d,h, prime w, walked w,d,h, the
   last-class alternative, reopen cross and grouped cross,height. Use steps 0.001 mm in
   [2,40] mm or 0.0001 in in [0.08,1.5] in.
3. The next four select a in [0.1,2] mm, chord c in [0.005,0.2] mm, walked E and a
   spare E alternative each in [0.5,10] mm. All four steps are **0.001 mm**.
   Consume the spare even though no generated walk ends on E.
4. Remove the chosen last class from [0,1,2,3]. Using zero-based indexing, swap slot
   2 with next mod 3 then slot 1 with next mod 2. Append the chosen last class.
   Each pair consumes 34 words, including on rejection.
5. At baseline with only reopen cross replaced compute r and H. Set
   flip=floor((r/2−1)/s/g)·g and far=ceil((H+2r+1)/s/g)·g, snapped back to the
   design grid. These are **absolute height values**. When w is last use a second prime
   d′=d±2 mm or d±0.08 in, plus if s·d<20 mm and minus otherwise, snapped to the grid.
6. Generate both designs before testing either. Test in the order below. If either fails,
   consume the next pair from the same stream without resetting axes, last roles or seed.
   Block after 500 attempts. The reference checks below decide admission.

**Fixed values.** Columns after axis are [w,d,h], a, c, w prime, walk order, walked
[w,d,h,E], last alternative, reopen cross, group [cross,height], flip and far.

```text
C1 mm Z [6,8,12]       0   0.2   10  [0,1,2,3] [7,9,14,1.5]   2.5 10  [9,16]    2.201  25.807
C2 mm Z [6,8,12]       0.5 0.2   10  [0,2,1,3] [7,9,14,1.5]   5   5   [9,16]    1.608  23.434
C3 in X [1.5,.08,.5]   0.5 0.01  1.1 [1,3,0,2] [1,.35,.6,2]    .7  .3  [.4,1.4]  .1162   2.1619
C4 mm Y [2,40,30]      2   0.005 3   [2,0,3,1] [4,30,20,10]   25  39  [20,35]   9.762  84.052
C6 mm Z [30,40,3]       0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      9.557  47
C6 in Z [1.2,1.5,.125]  0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .3585 1.7562
C7 mm Z [20,19.75,30]   0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      4.784  54.138
C7 mm Z [20,20,30]      0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      4.84   54.361
C7 mm Z [20,20.25,30]   0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      4.896  54.585
C7 in Z [0.8,.79,1.2]   0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .1918 2.1643
C7 in Z [0.8,.8,1.2]    0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .1940 2.1732
C7 in Z [0.8,.81,1.2]   0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .1963 2.1822
```

Let b(n) be the parity of the set bits in j AND n. For C5 start from C1
for each axis X,Y,Z, allowance a=0,0.5,2 mm and index j=0..15. Rotate [0,1,2,3] **right**
by (j+1) mod 4. Use alternative [11,11,17,2.5] indexed by the resulting last class.
Use mm for b(9)=0 and inches for b(9)=1. Set c=0.005 mm for b(10)=0
and c=0.2 mm for b(10)=1. For inches multiply each baseline and walked user value,
w prime, any user alternative, reopen cross and both group values by 0.04 and round to four
decimals. This defines a second fixture. E, a, c and hole dimensions stay in mm.
Recompute witnesses and d′. Use mode j only. Draw i owns the 18 C5 controls with
j=i or i+8, one of each unit and chord per axis and allowance. Count these controls once.
Use each C6 and C7 design at each mode j=0..15. Assign j=i or i+8 to draw i
and count those four C6 and twelve C7 sessions once. Run all 16 modes of each
C1–C4 and drawn design.
Mode j uses b(4) for return order, b(5) for checkpoint Redo, b(6) for cap
traversal and b(8) for E edit route. For zero use walk order, empty Redo,
bottom-first traversal and timeline edit, respectively. For one use the
other branch.

**Procedure P for replay.** Start each mode with a fresh solidcore root, certification off,
no configurations and the pinned default evaluation cache budgets. Set explicit
units on the user parameters. Make an axis-aligned Box
centred at the origin, named Prism, with inputs w,d,h. Baseline B₀ is [w,d,h,0].
Every state below requires its actual first result. Keep all prior edits until explicitly reset.

1. Refuse missing axis and negative allowance −0.1 mm separately without mutation.
2. Insert the editable new body Stock using F1's named inputs for R. Undo to Prism alone
   and Redo to the saved post-insert state.
3. Export only Stock as binary STL at c. Reimport in mm without moving the origin into a
   disposable session and close it. The source retains two bodies.
4. Add a simple 1 mm diameter, 1 mm deep flat hole with explicit `targets: ["Stock"]`,
   numeric top-centre pick and direction −k. Undo to the bare cylinder and Redo.
5. Set w to prime, then reset. If w is last, also set d to d′, then reset. Require a real
   F2 reuse on each reset. Let T be the excursion just before the final reset.
6. For populated Redo set w to prime again and Undo. Checkpoint at B₀ with zero or one
   Redo as selected.
7. Set each walked value by class. After each edit Undo once and Redo once. Use
   `parameters.change` for user lengths. For E set F1's length to `w + <E> mm` by the
   mode route, or to `w` for E=0.
8. Undo the last once more, apply its alternative and require unchanged refusal of Redo.
9. Return nonbaseline classes individually in the original order or its reverse per mode.
10. Set both group values in one command, Undo, Redo, restore the checkpoint. Compare
    both logical stacks. Undo to T and Redo back to B₀. For populated Redo take the extra
    Redo to w prime then Undo to B₀. Otherwise require an unchanged Redo refusal.
11. Save plain JSON with no model cache and no preview. Freeze and check B. Set and record
    the runner-owned destination's mtime for P(12–13).
12. Open B alone in a new process and empty profile, with an enabled private cache. Require
    cold rebuild. Set cross, height to flip and height to far. Undo and Redo after each edit.
    Compare the drilled export on the first reopened state and those nine deliveries.
13. Still in that process, set height to flip and Undo to far. Wait for the completed cache
    write produced by P(12). Revert B and require a kept-model adoption and empty stacks.
    Set cross and then height to far. Save to B's absolute path with the same JSON flags.
    Freeze the new generation F and set the same mtime. Retain both receipts and prove
    distinct hashes. Undo the height edit to cross. Revert F and require a cold rebuild
    and empty stacks. Both reverts begin with both stacks populated. Score the delivered
    document, stacks and full model, name, cut and STL at every step.

**Admission in order.** For drawn designs evaluate only the independent reference R. Require
initial pairwise length gaps ≥0.5 mm. Require walked w different from prime,
walked d different from d′ when used and both group members changed. Include
the alternative versus the walked endpoint in the minimum gap. Check the
constructed witnesses in physical units. Require 2H<r−1 mm at flip and
H(far)−H(cross)>2r(cross)+0.5 mm. These inequalities follow from step 5 for the
generated witnesses. For baseline, both checkpoint states and both return
orders require H in [1.5,130] mm and r≤60 mm throughout. The lower H bound
includes flip and leaves stock below the 1 mm hole. Cap traversal and E
route leave R invariant. Require max(|Δr|,|ΔH|)>0.02 mm for each directed edit
edge in P(5–10,12), including the prime edits and resets, checkpoint preparation
and Undo, all successful length Undo and Redo, group to checkpoint restore,
post-restore stack probes and the walked versus alternative gap. Check the
unchanged R separately on checkpoint capture, refused Redos, export, save and
first reopen. Insertion and removal in P(2,4) change the feature set.
P(13) uses states already in P(12). Its outcomes and the two save digests are
scored after admission. C7 runs outside the initial gap filter. The smallest
C7 transition gap is 0.352800264552 mm.

**Measured admitted values.** The eight seeds, 16 specs, two spare E values
and swap indices per draw appear below. The columns are the fixed table's
columns without the case id, followed by d′ (also printed when unused)
and minimum gap in mm. All eight pairs enter on the first attempt.
Every field below matches the Round 3 draw transcript. The Round 2 to
Round 3 change concerned only draws 2, 5 and 7, which moved from attempts
2, 3 and 4 respectively to attempt 1.

```text
discarded E alternatives and swaps 6.807 [1, 0] 9.481 [1, 1]
draw 0 0xfa448bcc7f4a7c16 tries 1
Mm X [39.861, 34.972, 29.851] 0.105 0.016 35.134 [3, 0, 2, 1] [25.971, 8.056, 5.221, 5.446] 25.11 36.994 [37.672, 9.679] 10.936 88.607 d'=32.972 min=0.778029568
In Y [1.062, 0.397, 0.7743] 0.954 0.053 0.5097 [0, 3, 2, 1] [1.4095, 0.8351, 0.639, 6.956] 0.1267 0.6506 [0.2503, 0.1715] 0.2907 1.757 d'=0.477 min=0.664709093
discarded E alternatives and swaps 5.624 [1, 1] 7.707 [0, 0]
draw 1 0x987c0585fe94f82b tries 1
Mm Y [28.323, 36.989, 33.034] 0.336 0.011 20.397 [0, 3, 2, 1] [3.582, 11.003, 7.0, 7.229] 17.058 27.293 [25.582, 32.309] 9.001 77.995 d'=34.989 min=0.765212376
In Z [1.4213, 1.0005, 1.3407] 1.755 0.191 1.3975 [2, 3, 1, 0] [1.1818, 1.4992, 1.4965, 2.034] 0.4559 0.4977 [1.1948, 1.1204] 0.2745 2.6358 d'=0.9205 min=0.246470066
discarded E alternatives and swaps 1.121 [2, 1] 7.29 [1, 0]
draw 2 0x36b37f3f7ddf7440 tries 1
Mm Z [19.288, 13.172, 5.97] 1.906 0.117 20.061 [1, 2, 3, 0] [29.01, 23.75, 2.494, 7.797] 18.778 17.037 [33.435, 35.217] 5.336 32.318 d'=15.172 min=0.190936296
In X [0.7636, 1.3928, 0.7313] 0.772 0.193 1.1113 [3, 1, 2, 0] [0.2285, 1.3028, 0.502, 3.238] 0.2343 0.5314 [1.1956, 1.2237] 0.2018 1.7678 d'=1.3128 min=0.147320000
discarded E alternatives and swaps 1.681 [1, 1] 3.485 [0, 1]
draw 3 0xd4eaf8f8fd29f055 tries 1
Mm X [12.196, 17.827, 38.493] 1.291 0.113 3.803 [1, 3, 2, 0] [31.799, 16.502, 39.338, 7.776] 15.845 15.276 [31.279, 22.807] 9.998 57.192 d'=19.827 min=0.264921483
In Y [0.9647, 1.0972, 0.2199] 0.513 0.11 1.1974 [3, 1, 0, 2] [0.9907, 1.0592, 0.6289, 2.245] 0.897 1.1982 [0.7462, 0.8847] 0.3553 2.7153 d'=1.0172 min=0.243306867
discarded E alternatives and swaps 6.018 [0, 0] 7.561 [0, 0]
draw 4 0x732272b27c746c6a tries 1
Mm Y [36.29, 35.342, 14.385] 1.381 0.165 32.321 [1, 3, 0, 2] [12.754, 20.739, 14.711, 2.526] 6.202 34.473 [12.87, 19.16] 12.203 89.158 d'=33.342 min=0.112394284
In Z [0.8964, 0.3485, 0.7963] 0.241 0.008 0.6114 [1, 3, 0, 2] [1.1753, 0.3979, 0.3385, 0.867] 0.1543 0.1612 [1.3575, 0.8859] 0.0613 1.2387 d'=0.4285 min=0.184954287
discarded E alternatives and swaps 6.271 [2, 1] 6.305 [2, 1]
draw 5 0x1159ec6bfbbee87f tries 1
Mm Z [21.237, 28.424, 7.823] 0.497 0.043 10.36 [0, 1, 3, 2] [7.984, 18.482, 16.957, 7.256] 17.107 7.6 [5.56, 12.393] 6.604 39.24 d'=26.424 min=0.150000000
In X [0.5586, 0.8517, 0.7032] 1.195 0.2 0.5216 [0, 2, 3, 1] [0.451, 0.8332, 0.9992, 7.13] 0.6051 0.5523 [0.2646, 0.6491] 0.2076 1.5863 d'=0.7717 min=0.151444568
discarded E alternatives and swaps 3.845 [0, 1] 2.847 [0, 1]
draw 6 0xaf9166257b096494 tries 1
Mm X [18.975, 23.465, 36.442] 0.28 0.108 27.725 [3, 2, 0, 1] [29.804, 36.322, 39.392, 4.275] 20.558 3.727 [11.207, 3.8] 8.298 57.168 d'=21.465 min=0.708726998
In Y [0.2116, 1.477, 0.9101] 1.409 0.032 1.228 [3, 2, 0, 1] [0.4494, 0.8926, 1.258, 6.644] 1.0824 0.2201 [0.7196, 0.1878] 0.0646 1.9327 d'=1.397 min=1.024046649
discarded E alternatives and swaps 1.818 [1, 1] 8.28 [0, 0]
draw 7 0x4dc8dfdefa53e0a9 tries 1
Mm Y [31.763, 28.222, 18.185] 0.277 0.061 6.243 [0, 3, 2, 1] [37.251, 34.751, 36.358, 3.373] 22.798 5.934 [8.314, 39.481] 7.216 62.089 d'=26.222 min=1.141498076
In Z [0.3166, 1.3746, 0.2505] 1.509 0.198 0.8877 [2, 3, 1, 0] [0.4164, 1.2441, 1.1292, 1.075] 0.1962 0.8454 [0.2501, 0.1567] 0.3937 2.0225 d'=1.2946 min=0.092494783
```


### What stays uncredited

- Record edits that keep all six counts, one face shell, `closed`,
  volume, area and every listed sample and face check, such as the
  seam-out, wire-in, two-merge host above (new residual, in the row).
- Faults on the single outer shell within 1e−6·A and 1e−6·V that miss
  every sample and face check (Round 5 residual; see the correction
  above for their size).
- Per-shell orientation still earns no independent kill at SO121.
- Everything uncredited in Rounds 4 and 5 stays uncredited.

### Scratch validation

V is `~/.cache/p20f-1213/val/plan`: copies of the installed joins and
gates with the candidate study and manifest substituted. Run from the
plugins-home root.

| `tools/xtask/target/debug/xtask` arguments | Result |
|---|---|
| `joins docs --hash solidcraft SO121 V/joins` | `42b429b8db1486c6` |
| `joins docs` and `joins docs V/joins` | Both exit 0. Same differences as Rounds 4 and 5: SolidCraft missing operations 106→107, SO-05 uses 43→44, SO-27 uses 12→13. Nothing else differs. |
| `seams V/joins ..` | 780 verified |
| `joins docs --gates solidcraft V/joins`, reviews absent | Exit 1 naming RB205 and RB206 |
| Same with two stand-ins in `V/work` | Exit 0, `SG1/SO-R1 1`. Each stand-in held only `Verdict SO121: accept 42b429b8db1486c6`. Both were deleted afterward. |

A first candidate wrote "; any differing native value" inside the
Counts clause. The validator split acceptance on the semicolon and
refused it ("converted acceptance needs held: …"). The installed row
uses a full stop there.

**Limits.** The count model, source reading and validator run are
planning evidence. Not verified: the six native values; that they are
constant over r and H; that `inspect.measure` succeeds on a body with a
wire or vertex shell; how `edge_faces` lists a seam; whether SMLib
measures the seam-out residual host unchanged; whether a material
partition forms its own face shell. Everything Round 5 listed as owed
still needs the live control. No web sources were used. RB205 and RB206
are pending.

---

## Round 5 · 13 December 2026 UTC · P20e

[SO121](solidcraft.tsv) has fingerprint `e63a4a36714f0537`. The
[manifest](gates-solidcraft.tsv) calls for RB177 correctness and RB178
recomputation. [RB170](../RB170-so-review.md) rejected Round 4: a host
whose Hole leaves a sealed inner shell in Stock passed every session.
[RB171](../RB171-so-review.md) accepted the recomputation. Round 5
changes only SO121's comparison and evidence fields. The workflow, P,
the generator, admission, fixed controls and all eight draws are as in
Round 4.

**What changed in the row.** Four edits, all on line 65 of the study copy:

1. A **Shells** clause after the `inspect.measure` body check. At every
   first delivery of Stock from P(2) on (each Undo, Redo, reset,
   restore, reopen and both reverts), run full `inspect.measure` on
   Stock. Require `measured_by` smlib, `closed` true, `kernel.shells`
   exactly 1, and `volume_mm3` and `area_mm2` within 1e−6 relative of
   the reference. Before F3, V=πr²H and A=2πr(H+r). After F3,
   V=πr²H−π/4 mm³ and A=2πr(H+r)+π mm² (the 1 mm hole removes π/4 mm³;
   its wall adds π mm², its floor replaces the opening's π/4 mm²). A
   refused or missing measurement fails. On every exported and imported
   mesh the runner splits facets into edge-connected shells, requires
   exactly one with positive signed volume, and states per-shell
   orientation: a shell inside an odd number of others must be negative,
   every other shell positive.
2. One residual added to Scope (see "What stays uncredited").
3. "extra closed shells of either orientation" added to the reject list.
4. Evidence names Round 5 and the shell sources.

### Source for the clause

Citations are at `solidcraft@979804475607c41c923b03001259d636a620a88f`
under `crates/`.

| Fact | Pin |
|---|---|
| `measure` returns `shells: b.shell_count()` for an exact body and `shells: 1` for a mesh body | `kernel-solidcore/src/measure.rs:20–53` |
| Exact volume and area are SMLib's integration at relative accuracy 1e−8 | `kernel-solidcore/src/measure.rs:10–14` (doc comment and `ACCURACY`) |
| `shell_count` counts face shells; a mesh body is 1 | `kernel-solidcore/src/body.rs:5316–5320` |
| `inspect.measure` reports `closed`, `volume_mm3` (null unless closed), `area_mm2`, `kernel.shells`, `measured_by` | `engine/src/cmd/inspect.rs:291–310`, `engine/src/schema/inspect.rs:1043–1049,1093–1098` |

A mesh body always reports one shell, so the mesh routes count shells
from the STL bytes in the runner, not from `inspect.measure`. The 1e−6
tolerance is 100 times the requested SMLib accuracy. That accuracy is a
source doc comment, not a measurement: the pinned live control
(X70(6)) must show the reference within the tolerance, or the row
blocks. **Unverified:** that the pinned kernel reports exactly one
shell for the correct drilled Stock. RB170 read the same source and the
model assumes it; only the live control proves it.

At the seam pin `fbbba21c490a` the same `measure.rs` and both
`inspect.rs` ranges are identical by line. `shell_count` sits at
`body.rs:5222–5226` there (a 94-line shift). This round does not move
either pin or edit [seams.tsv](../../joins/seams.tsv).

### Closure, finding by finding

| RB170 finding | Round 5 closure | Measured (model) |
|---|---|---|
| Hole leaves a sealed void A, centred (p,d)=(0,1.25) mm, half-size 0.15 mm, below the floor | Enumerated: shell count is an integer compared exactly, so any number of extra closed shells of any size, place or orientation fails. Area and volume back it up. | Fails 592/592 sessions, 66 in each of eight blocks. With the clause removed it passes 592/592, as RB170 found. |
| Same with void B at (1,0.5) mm, beside the bore | Same | Same: 592/592 fail, 0/592 without the clause |
| X69 can bind the wrong result; the row never states an expected shell count, face set or volume | Expected count 1, V and A are now stated and computed from R alone. A refused measurement fails. | Reference with ±1e−8 relative error passes 592/592 in every configuration |
| "A claim covering all other exact shape errors would need a stronger invariant or a stated residual" | Volume and area bound shape errors on the single outer shell; below that bound a stated residual | A 0.15 mm half-size dent in the bottom cap (one shell) fails 592/592 on area alone |
| RB144 reload, C7, C6, admission and RB145 corrections (closed in Round 4) | Unchanged | All 16 RB170 host and guest faults (First to Null) print the same counts as RB170's `out` (diffed; see Probe) |

### Hard counterexample · a second outer shell inside the first

The host writes the same octahedral void with outward normals, so Stock
holds a nested outer shell. Its mesh still has every edge once each
way, total signed volume positive (899.254546 mm³ for C1 against
899.250046 mm³) and unchanged rings and floor hit. Every classification
sample misses it, as for RB170's voids.

- **Shell count:** 2 against 1 on the exact body and on every mesh.
  Count alone fails it in 592/592 sessions. A correct SO121 Stock has no
  cavity, so no correct mesh shares its count.
- **Orientation:** the inner shell is enclosed by one shell and has
  signed volume +0.0045 mm³, so per-shell orientation fails it alone in
  592/592. Orientation alone passes the inward voids (they are
  correctly wound cavities).
- **Volume:** +0.0045 mm³ is above 1e−6·V only for V<4,500 mm³. Volume
  alone fails 160/256 drawn sessions, so it is not the closure.
- **Area:** +0.155885 mm² (4√3·0.15²). The largest reference area in
  any admitted state is 19,178.359419 mm², so the largest tolerance is
  0.019178 mm². Area alone fails 592/592.

### Ablations

Configurations drop one check, or keep one. Counts are failing sessions
out of 336 fixed and 256 drawn; "every block" means each of the eight
blocks has at least one failure. Micro voids have half-size 0.02 mm
(area 0.002771 mm², volume 1.07e−5 mm³).

| Fault | Full clause | Clause removed | No count | Count only | Orientation only | Volume only | Area only |
|---|---|---|---|---|---|---|---|
| Void A inward | 336, 256 | 0, 0 | 336, 256 | 336, 256 | 0, 0 | 320, 144 | 336, 256 |
| Void B inward | 336, 256 | 0, 0 | 336, 256 | 336, 256 | 0, 0 | 320, 144 | 336, 256 |
| Void A outward | 336, 256 | 0, 0 | 336, 256 | 336, 256 | 336, 256 | 320, 160 | 336, 256 |
| Void B outward | 336, 256 | 0, 0 | 336, 256 | 336, 256 | 336, 256 | 320, 160 | 336, 256 |
| Micro void inward | 336, 256 | 0, 0 | 320, 208 | 336, 256 | 0, 0 | 0, 0 | 320, 208 |
| Micro void outward | 336, 256 | 0, 0 | 336, 256 | 336, 256 | 336, 256 | 0, 0 | 320, 208 |
| Bottom-cap dent, one shell | 336, 256 | 0, 0 | 336, 256 | 0, 0 | 0, 0 | 320, 64 | 336, 256 |
| Reference, error ±1e−8 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 |

Each sub-check decides something. Removing the shell count lets the
inward micro void pass 16 fixed and 48 drawn sessions. Removing area
lets the dent pass 16 fixed and 192 drawn sessions. Orientation is the
only per-shell sign check on the mesh routes; at SO121 it kills nothing
that the count misses, because the expected count is 1. Volume decides
nothing alone here and stays as a stated comparison. Removing the whole
clause lets every cavity and the dent pass all 592 sessions. Every
complete block fails for every fault under the full clause.

### Admission under amended X70(7)

Admission is unchanged and reads only R on legal inputs. V and A are
functions of the reference r and H, and the new checks are scored
after admission. No draw is conditioned on a fault. All eight pairs
still enter on attempt 1, and the probe regenerates the same
transcript as RB170's probe (diffed, line for line).

### X71 history and load commands

The inventory is Round 4's, unchanged. The Shells clause runs at the
first delivery of every issued command below, so each Undo, Redo,
restore and revert also compares shell count, volume and area.

| Command | Pin | Coverage in P |
|---|---|---|
| `edit.undo` | `engine/src/cmd/edit.rs:81–88,396–414` | Issued in P(2,4,6–8,10,12–13). One history entry per request. |
| `edit.redo` | `edit.rs:89–96,416–426` | Issued in P(2,4,7–8,10,12). Include refusals in P(8,10). One history entry per request. |
| Multi-step Undo or Redo with a requested count | `edit.rs:81–96,396–426` | Uncredited. One native entry can report multiple steps. The pin has no separate count request. |
| `edit.checkpoint` | `edit.rs:105–110,631–634` | Issued in P(6) with empty and populated Redo modes. |
| `edit.restore_checkpoint` | `edit.rs:111–116,636–660` | Default restore issued in P(10). Compare both stacks and restored `redo_watch`. `keep`, `forget` and restoration of a checkpoint across design replacement are uncredited. |
| `doc.open` | `engine/src/cmd/file.rs:2559–2648,2925–2937` | Cold native file open in P(12). |
| `file.revert_saved` | `file.rs:106–115,518–521,2925–2937`, `engine/src/lib.rs:2581–2600,2767–2857` | Issued twice in P(13), after editing the open design. Each enters with both stacks populated and must clear both. |
| `doc.recover` | `file.rs:233,6467–6502` | Crash recovery is uncredited. It needs a recovery package and id. |
| `timeline.rollback`, `timeline.roll_to`, `timeline.step_back`, `timeline.step_forward`, `timeline.roll_to_start`, `timeline.roll_to_end` | `edit.rs:175–204` | Marker changes are uncredited. |

### Figures RB171 reproduced

Nothing in the generator, fixed controls, P or admission changed, so no
figure RB171 checked moves.

| Figure | Round 4 | Round 5 |
|---|---|---|
| C7 mm radii at d=19.75, 20, 20.25 | 14.55402522411284139, 14.64213562373095101, 14.73079846670593618 mm | Unchanged |
| C7 inch radii at d=0.79, 0.8, 0.81 | 14.77888962769864634, 14.86840979371064542, 14.95849124217323123 mm | Unchanged |
| C6 mm insertion r, H, base z, r−2H | 25.5, 3, −1.5, 19.5 mm | Unchanged |
| C6 inch r, H, base z | 24.89590334461914978, 3.17499999999999982, −1.58749999999999991 mm | Unchanged |
| P(13) reload B and far F | H 3 mm and 47 mm at r 25.5 mm; path-and-mtime error 44 mm | Unchanged |
| Draws 2 and 5, both units | As printed in RB171 | Unchanged, same transcript below |
| Seams | 780 verified | 780 verified |

**Changed figures.**

| Figure | Old | New |
|---|---|---|
| SO121 fingerprint | `7a5529be2b06b98d` | `e63a4a36714f0537` |
| Study copy SHA-256 | `e8292b57f49707187fc6580f22ba7d872b785b68a919e97ddaf5fa78469db7c1` | `f8b2c26fef1285ab0efd35a3214f093ba316517c639c0c36b0462a1111bc95db` |
| Manifest reviews | RB170, RB171 | RB177 (correctness), RB178 (recomputation) |

### Replay from this section

The generator and draws are Round 4's. They are repeated here so this
section replays alone.

**Reference.** Label classes 0=w, 1=d, 2=h and 3=E. User lengths are in the design unit.
Use binary64 and s=1 mm or 25.4 mm per unit. E and allowance a are always in mm.
Set L=(s·w+E,s·d,s·h). For axis k from 0=X,1=Y,2=Z, set p=(k+1) mod 3, q=(k+2) mod 3.
R gives r=hypot(Lp/2,Lq/2)+a, H=Lk, base −H/2 on k and zero elsewhere, axis +k.
The single class table is X→(d,w), Y→(h,d), Z→(w,h) in (cross,height) order.
This applies to group, reopen, witnesses **and** last-class selection. E changes the Box
length expression. It never names a user parameter or replaces w in that table.

**Generator.** After candidate freeze use a runner-private 64-bit word B, recorded with the
draws. This replay uses B=`0x5c0d121300000001`. For i=0 through 7 set x to
B + `0x9e3779b97f4a7c15` × (i+1) modulo 2⁶⁴. Block a zero seed. Each next word uses unsigned
64-bit x, truncating each left shift. XOR x with x shifted left 13, then with the updated x
shifted right 7, then with the updated x shifted left 17. Return x. For grid [lo,hi] with
step g take k=next mod (1+round((hi−lo)/g)). Snap lo+k·g by rounding to the nearest
integer count of steps, then rounding the product with g to its grid decimals. Positive
ties round up. Equivalently select an integer grid tick and divide by 1000 or 10000.
No off-grid half tick is drawn.

1. Draw mm on axis i mod 3 and then inches on (i+1) mod 3 from that stream. Even i
   ends the mm walk on cross and the inch walk on height. Odd i reverses those roles.
2. Per design the first 11 words select baseline w,d,h, prime w, walked w,d,h, the
   last-class alternative, reopen cross and grouped cross,height. Use steps 0.001 mm in
   [2,40] mm or 0.0001 in in [0.08,1.5] in.
3. The next four select a in [0.1,2] mm, chord c in [0.005,0.2] mm, walked E and a
   spare E alternative each in [0.5,10] mm. All four steps are **0.001 mm**.
   Consume the spare even though no generated walk ends on E.
4. Remove the chosen last class from [0,1,2,3]. Using zero-based indexing, swap slot
   2 with next mod 3 then slot 1 with next mod 2. Append the chosen last class.
   Each pair consumes 34 words, including on rejection.
5. At baseline with only reopen cross replaced compute r and H. Set
   flip=floor((r/2−1)/s/g)·g and far=ceil((H+2r+1)/s/g)·g, snapped back to the
   design grid. These are **absolute height values**. When w is last use a second prime
   d′=d±2 mm or d±0.08 in, plus if s·d<20 mm and minus otherwise, snapped to the grid.
6. Generate both designs before testing either. Test in the order below. If either fails,
   consume the next pair from the same stream without resetting axes, last roles or seed.
   Block after 500 attempts. The reference checks below decide admission.

**Fixed values.** Columns after axis are [w,d,h], a, c, w prime, walk order, walked
[w,d,h,E], last alternative, reopen cross, group [cross,height], flip and far.

```text
C1 mm Z [6,8,12]       0   0.2   10  [0,1,2,3] [7,9,14,1.5]   2.5 10  [9,16]    2.201  25.807
C2 mm Z [6,8,12]       0.5 0.2   10  [0,2,1,3] [7,9,14,1.5]   5   5   [9,16]    1.608  23.434
C3 in X [1.5,.08,.5]   0.5 0.01  1.1 [1,3,0,2] [1,.35,.6,2]    .7  .3  [.4,1.4]  .1162   2.1619
C4 mm Y [2,40,30]      2   0.005 3   [2,0,3,1] [4,30,20,10]   25  39  [20,35]   9.762  84.052
C6 mm Z [30,40,3]       0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      9.557  47
C6 in Z [1.2,1.5,.125]  0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .3585 1.7562
C7 mm Z [20,19.75,30]   0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      4.784  54.138
C7 mm Z [20,20,30]      0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      4.84   54.361
C7 mm Z [20,20.25,30]   0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      4.896  54.585
C7 in Z [0.8,.79,1.2]   0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .1918 2.1643
C7 in Z [0.8,.8,1.2]    0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .1940 2.1732
C7 in Z [0.8,.81,1.2]   0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .1963 2.1822
```

Let b(n) be the parity of the set bits in j AND n. For C5 start from C1
for each axis X,Y,Z, allowance a=0,0.5,2 mm and index j=0..15. Rotate [0,1,2,3] **right**
by (j+1) mod 4. Use alternative [11,11,17,2.5] indexed by the resulting last class.
Use mm for b(9)=0 and inches for b(9)=1. Set c=0.005 mm for b(10)=0
and c=0.2 mm for b(10)=1. For inches multiply each baseline and walked user value,
w prime, any user alternative, reopen cross and both group values by 0.04 and round to four
decimals. This defines a second fixture. E, a, c and hole dimensions stay in mm.
Recompute witnesses and d′. Use mode j only. Draw i owns the 18 C5 controls with
j=i or i+8, one of each unit and chord per axis and allowance. Count these controls once.
Use each C6 and C7 design at each mode j=0..15. Assign j=i or i+8 to draw i
and count those four C6 and twelve C7 sessions once. Run all 16 modes of each
C1–C4 and drawn design.
Mode j uses b(4) for return order, b(5) for checkpoint Redo, b(6) for cap
traversal and b(8) for E edit route. For zero use walk order, empty Redo,
bottom-first traversal and timeline edit, respectively. For one use the
other branch.

**Procedure P for replay.** Start each mode with a fresh solidcore root, certification off,
no configurations and the pinned default evaluation cache budgets. Set explicit
units on the user parameters. Make an axis-aligned Box
centred at the origin, named Prism, with inputs w,d,h. Baseline B₀ is [w,d,h,0].
Every state below requires its actual first result. Keep all prior edits until explicitly reset.

1. Refuse missing axis and negative allowance −0.1 mm separately without mutation.
2. Insert the editable new body Stock using F1's named inputs for R. Undo to Prism alone
   and Redo to the saved post-insert state.
3. Export only Stock as binary STL at c. Reimport in mm without moving the origin into a
   disposable session and close it. The source retains two bodies.
4. Add a simple 1 mm diameter, 1 mm deep flat hole with explicit `targets: ["Stock"]`,
   numeric top-centre pick and direction −k. Undo to the bare cylinder and Redo.
5. Set w to prime, then reset. If w is last, also set d to d′, then reset. Require a real
   F2 reuse on each reset. Let T be the excursion just before the final reset.
6. For populated Redo set w to prime again and Undo. Checkpoint at B₀ with zero or one
   Redo as selected.
7. Set each walked value by class. After each edit Undo once and Redo once. Use
   `parameters.change` for user lengths. For E set F1's length to `w + <E> mm` by the
   mode route, or to `w` for E=0.
8. Undo the last once more, apply its alternative and require unchanged refusal of Redo.
9. Return nonbaseline classes individually in the original order or its reverse per mode.
10. Set both group values in one command, Undo, Redo, restore the checkpoint. Compare
    both logical stacks. Undo to T and Redo back to B₀. For populated Redo take the extra
    Redo to w prime then Undo to B₀. Otherwise require an unchanged Redo refusal.
11. Save plain JSON with no model cache and no preview. Freeze and check B. Set and record
    the runner-owned destination's mtime for P(12–13).
12. Open B alone in a new process and empty profile, with an enabled private cache. Require
    cold rebuild. Set cross, height to flip and height to far. Undo and Redo after each edit.
    Compare the drilled export on the first reopened state and those nine deliveries.
13. Still in that process, set height to flip and Undo to far. Wait for the completed cache
    write produced by P(12). Revert B and require a kept-model adoption and empty stacks.
    Set cross and then height to far. Save to B's absolute path with the same JSON flags.
    Freeze the new generation F and set the same mtime. Retain both receipts and prove
    distinct hashes. Undo the height edit to cross. Revert F and require a cold rebuild
    and empty stacks. Both reverts begin with both stacks populated. Score the delivered
    document, stacks and full model, name, cut and STL at every step.

**Admission in order.** For drawn designs evaluate only the independent reference R. Require
initial pairwise length gaps ≥0.5 mm. Require walked w different from prime,
walked d different from d′ when used and both group members changed. Include
the alternative versus the walked endpoint in the minimum gap. Check the
constructed witnesses in physical units. Require 2H<r−1 mm at flip and
H(far)−H(cross)>2r(cross)+0.5 mm. These inequalities follow from step 5 for the
generated witnesses. For baseline, both checkpoint states and both return
orders require H in [1.5,130] mm and r≤60 mm throughout. The lower H bound
includes flip and leaves stock below the 1 mm hole. Cap traversal and E
route leave R invariant. Require max(|Δr|,|ΔH|)>0.02 mm for each directed edit
edge in P(5–10,12), including the prime edits and resets, checkpoint preparation
and Undo, all successful length Undo and Redo, group to checkpoint restore,
post-restore stack probes and the walked versus alternative gap. Check the
unchanged R separately on checkpoint capture, refused Redos, export, save and
first reopen. Insertion and removal in P(2,4) change the feature set.
P(13) uses states already in P(12). Its outcomes and the two save digests are
scored after admission. C7 runs outside the initial gap filter. The smallest
C7 transition gap is 0.352800264552 mm.

**Measured admitted values.** The eight seeds, 16 specs, two spare E values
and swap indices per draw appear below. The columns are the fixed table's
columns without the case id, followed by d′ (also printed when unused)
and minimum gap in mm. All eight pairs enter on the first attempt.
Every field below matches the Round 3 draw transcript. The Round 2 to
Round 3 change concerned only draws 2, 5 and 7, which moved from attempts
2, 3 and 4 respectively to attempt 1.

```text
discarded E alternatives and swaps 6.807 [1, 0] 9.481 [1, 1]
draw 0 0xfa448bcc7f4a7c16 tries 1
Mm X [39.861, 34.972, 29.851] 0.105 0.016 35.134 [3, 0, 2, 1] [25.971, 8.056, 5.221, 5.446] 25.11 36.994 [37.672, 9.679] 10.936 88.607 d'=32.972 min=0.778029568
In Y [1.062, 0.397, 0.7743] 0.954 0.053 0.5097 [0, 3, 2, 1] [1.4095, 0.8351, 0.639, 6.956] 0.1267 0.6506 [0.2503, 0.1715] 0.2907 1.757 d'=0.477 min=0.664709093
discarded E alternatives and swaps 5.624 [1, 1] 7.707 [0, 0]
draw 1 0x987c0585fe94f82b tries 1
Mm Y [28.323, 36.989, 33.034] 0.336 0.011 20.397 [0, 3, 2, 1] [3.582, 11.003, 7.0, 7.229] 17.058 27.293 [25.582, 32.309] 9.001 77.995 d'=34.989 min=0.765212376
In Z [1.4213, 1.0005, 1.3407] 1.755 0.191 1.3975 [2, 3, 1, 0] [1.1818, 1.4992, 1.4965, 2.034] 0.4559 0.4977 [1.1948, 1.1204] 0.2745 2.6358 d'=0.9205 min=0.246470066
discarded E alternatives and swaps 1.121 [2, 1] 7.29 [1, 0]
draw 2 0x36b37f3f7ddf7440 tries 1
Mm Z [19.288, 13.172, 5.97] 1.906 0.117 20.061 [1, 2, 3, 0] [29.01, 23.75, 2.494, 7.797] 18.778 17.037 [33.435, 35.217] 5.336 32.318 d'=15.172 min=0.190936296
In X [0.7636, 1.3928, 0.7313] 0.772 0.193 1.1113 [3, 1, 2, 0] [0.2285, 1.3028, 0.502, 3.238] 0.2343 0.5314 [1.1956, 1.2237] 0.2018 1.7678 d'=1.3128 min=0.147320000
discarded E alternatives and swaps 1.681 [1, 1] 3.485 [0, 1]
draw 3 0xd4eaf8f8fd29f055 tries 1
Mm X [12.196, 17.827, 38.493] 1.291 0.113 3.803 [1, 3, 2, 0] [31.799, 16.502, 39.338, 7.776] 15.845 15.276 [31.279, 22.807] 9.998 57.192 d'=19.827 min=0.264921483
In Y [0.9647, 1.0972, 0.2199] 0.513 0.11 1.1974 [3, 1, 0, 2] [0.9907, 1.0592, 0.6289, 2.245] 0.897 1.1982 [0.7462, 0.8847] 0.3553 2.7153 d'=1.0172 min=0.243306867
discarded E alternatives and swaps 6.018 [0, 0] 7.561 [0, 0]
draw 4 0x732272b27c746c6a tries 1
Mm Y [36.29, 35.342, 14.385] 1.381 0.165 32.321 [1, 3, 0, 2] [12.754, 20.739, 14.711, 2.526] 6.202 34.473 [12.87, 19.16] 12.203 89.158 d'=33.342 min=0.112394284
In Z [0.8964, 0.3485, 0.7963] 0.241 0.008 0.6114 [1, 3, 0, 2] [1.1753, 0.3979, 0.3385, 0.867] 0.1543 0.1612 [1.3575, 0.8859] 0.0613 1.2387 d'=0.4285 min=0.184954287
discarded E alternatives and swaps 6.271 [2, 1] 6.305 [2, 1]
draw 5 0x1159ec6bfbbee87f tries 1
Mm Z [21.237, 28.424, 7.823] 0.497 0.043 10.36 [0, 1, 3, 2] [7.984, 18.482, 16.957, 7.256] 17.107 7.6 [5.56, 12.393] 6.604 39.24 d'=26.424 min=0.150000000
In X [0.5586, 0.8517, 0.7032] 1.195 0.2 0.5216 [0, 2, 3, 1] [0.451, 0.8332, 0.9992, 7.13] 0.6051 0.5523 [0.2646, 0.6491] 0.2076 1.5863 d'=0.7717 min=0.151444568
discarded E alternatives and swaps 3.845 [0, 1] 2.847 [0, 1]
draw 6 0xaf9166257b096494 tries 1
Mm X [18.975, 23.465, 36.442] 0.28 0.108 27.725 [3, 2, 0, 1] [29.804, 36.322, 39.392, 4.275] 20.558 3.727 [11.207, 3.8] 8.298 57.168 d'=21.465 min=0.708726998
In Y [0.2116, 1.477, 0.9101] 1.409 0.032 1.228 [3, 2, 0, 1] [0.4494, 0.8926, 1.258, 6.644] 1.0824 0.2201 [0.7196, 0.1878] 0.0646 1.9327 d'=1.397 min=1.024046649
discarded E alternatives and swaps 1.818 [1, 1] 8.28 [0, 0]
draw 7 0x4dc8dfdefa53e0a9 tries 1
Mm Y [31.763, 28.222, 18.185] 0.277 0.061 6.243 [0, 3, 2, 1] [37.251, 34.751, 36.358, 3.373] 22.798 5.934 [8.314, 39.481] 7.216 62.089 d'=26.222 min=1.141498076
In Z [0.3166, 1.3746, 0.2505] 1.509 0.198 0.8877 [2, 3, 1, 0] [0.4164, 1.2441, 1.1292, 1.075] 0.1962 0.8454 [0.2501, 0.1567] 0.3937 2.0225 d'=1.2946 min=0.092494783
```

### Probe

**Measured, model only.** The probe is RB170's dependency-free probe
copied to `~/.cache/p20e-1213/probe` (RB170's `src/main.rs` SHA-256
`5ec84f33…a0c6`) and extended. It adds the outward variant, the micro
voids, per-shell signed volume, area and bounding boxes, nesting by
strict bounding-box containment, an exact-body model (V and A from R,
host error ±1e−8 relative, cavity and dent deltas in closed form), and
the ablation table. The exact model covers the post-F3 states of each
session; the mesh checks cover the 251 distinct reopened (r,H,c)
triples. It does not run SolidCraft, SMLib or the runner.

From `~/.cache/p20e-1213/probe`:

```sh
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo build -j 3 --offline --release
TMPDIR="$PWD/tmp" ./target/release/p20e > out
```

| File | SHA-256 |
|---|---|
| `Cargo.toml` | `dd91df2260034274ce0a533798d1bdc72e0d8bf4a99caa389baeb948942e5315` |
| `Cargo.lock` | `b4c9aec1eeb8438f2820c68a532775e3242d7621634dc54c04dd39c3735cc326` |
| `src/main.rs` | `70ef14d84c0d454a1091f56b373c61f4ca3200029c0ff164c80ca8ef39a17faf` |
| `out` | `d42041662624f83d31ac447aa54f6417ca56ab44876d5eea858ecfd7f2d4828f` |

Its draw, pin-comparison, C5, C6, C7, synthetic-file and fault-count
lines are identical to RB170's `out`. The Round 4 probe
(`probe.rs` `fed2730a…b2c7`), rebuilt from a copy in
`~/.cache/p20e-1213/p20d-rerun`, printed `out` with SHA-256
`c0eb0674cac998a20516115f2cbe8475e1adfa2c816c575f70e9d04a817f5871`,
the Round 4 value. So the 69 catalogue faults, the RB144 reload faults
and the Round 4 controls still fail as recorded. The Shells clause only
adds a conjunct to acceptance, and the reference passes it, so no
earlier failing implementation can pass.

### What stays uncredited

- Faults on Stock's single outer shell that change exact area by at
  most 1e−6·A and volume by at most 1e−6·V and miss every listed
  classification sample and face check (new residual, in the row).
  With the largest admitted A of 19,178.359419 mm², a cap dent of
  half-size 0.15 mm is still caught; a smaller one may not be.
- Per-shell orientation earns no independent kill at SO121 (expected
  count 1). Its nesting test in the model uses bounding boxes; a runner
  needs a point-in-shell test for shells that overlap in box only.
- Everything uncredited in Round 4 stays uncredited.

### Scratch validation

V is `~/.cache/p20e-1213/val/plan`: copies of the installed joins and
gates with the candidate study and manifest substituted. Run from the
plugins-home root.

| `tools/xtask/target/debug/xtask` arguments | Result |
|---|---|
| `joins docs --hash solidcraft SO121 V/joins` | `e63a4a36714f0537` |
| `joins docs` and `joins docs V/joins` | Both exit 0. Same differences as Round 4: SolidCraft missing operations 106→107, SO-05 uses 43→44, SO-27 uses 12→13. Nothing else differs. |
| `seams V/joins ..` | 780 verified |
| `joins docs --gates solidcraft V/joins`, reviews absent | Exit 1 naming RB177 and RB178 |
| Same with two stand-ins | Exit 0 for SG1/SO-R1. Each stand-in held only `Verdict SO121: accept e63a4a36714f0537`. Both were deleted afterward. |

**Limits.** The model, source reading and validator run are planning
evidence. The pinned kernel's shell count for the correct drilled
Stock, the actual SMLib volume and area error, the runner's mesh shell
partition, and everything Round 4 listed as owed still need the live
control. No web sources were used. RB177 and RB178 are pending.

---

## Round 4 · 13 December 2026 UTC · P20d

[SO121](solidcraft.tsv) has fingerprint `7a5529be2b06b98d`. The
[manifest](gates-solidcraft.tsv) calls for RB170 correctness and RB171
recomputation. [RB144](../RB144-so-review.md) found three stale-load hosts
and a near-square guest that passed Round 3. [RB145](../RB145-so-review.md)
checked the C5 pairs, C6 geometry and selected draw fields. Round 4 adds
two same-process reverts and fixed square-stock samples. The generator
and class-a/b admission keep all eight pairs from Round 3.

**Measured model.** The reference passes 336 fixed and 256 drawn sessions.
All 69 inherited catalogue faults fail the fixed suite and each of eight
complete draw blocks. The three RB144 reload faults, a path-and-mtime
variant, both new integer-height controls and the near-square guest also
fail every complete block. These results are from a dependency-free model.
The native reference, SDK guest and trusted runner still need a live run.

**Workflow.** Read a selected Box, plan round stock sized to its cross
section, insert an editable Cylinder and follow its top with a Hole as
the stock changes and reloads. The SDK edit is `cad.feature` through
`tx.cad()?.insert`. Planning the Cylinder still needs
`missing:model.cylinder`. The guest has `document.read` and
`document.edit`. The reference uses native `solid.cylinder`. Save, reload,
history and cache custody use host commands under the runner's authority.
A do-nothing guest leaves Prism alone with no F2 or Stock at P(2).
[SDK §5.4](../../../sdk.md#54-vectoreffect-vectorgenerator-mesheffect-cadfeature),
[document-api.md:2127–2131](../../../document-api.md#L2127).

### X71 history and load commands

**Source.** Citations are at `solidcraft@979804475607c41c923b03001259d636a620a88f`
under `crates/`. Checkout HEAD at inspection was `185db6fb8ce0`.
Each issued command requires its actual first delivery and ordered
logical Undo and Redo snapshots under X69. The snapshots cover labels,
counts, parts and changes to the saved document.

| Command | Pin | Coverage in P |
|---|---|---|
| `edit.undo` | `engine/src/cmd/edit.rs:81–88,396–414` | Issued in P(2,4,6–8,10,12–13). One history entry per request. |
| `edit.redo` | `edit.rs:89–96,416–426` | Issued in P(2,4,7–8,10,12). Include refusals in P(8,10). One history entry per request. |
| Multi-step Undo or Redo with a requested count | `edit.rs:81–96,396–426` | Uncredited. One native entry can report multiple steps. The pin has no separate count request. |
| `edit.checkpoint` | `edit.rs:105–110,631–634` | Issued in P(6) with empty and populated Redo modes. |
| `edit.restore_checkpoint` | `edit.rs:111–116,636–660` | Default restore issued in P(10). Compare both stacks and restored `redo_watch`. `keep`, `forget` and restoration of a checkpoint across design replacement are uncredited. |
| `doc.open` | `engine/src/cmd/file.rs:2559–2648,2925–2937` | Cold native file open in P(12). |
| `file.revert_saved` | `file.rs:106–115,518–521,2925–2937`, `engine/src/lib.rs:2581–2600,2767–2857` | Issued twice in P(13), after editing the open design. Each enters with both stacks populated and must clear both. |
| `doc.recover` | `file.rs:233,6467–6502` | Crash recovery is uncredited. It needs a recovery package and id. |
| `timeline.rollback`, `timeline.roll_to`, `timeline.step_back`, `timeline.step_forward`, `timeline.roll_to_start`, `timeline.roll_to_end` | `edit.rs:175–204` | Marker changes are uncredited. |

`replace_design` installs the fresh session from the reader and retains
checkpoints with evaluations stripped. P(13) checks cleared Undo and Redo
entries. It makes no claim about restoring a carried checkpoint.
`engine/src/lib.rs:2807–2809,2823–2824,2852–2857`.

### The two reverts and the kept model

**Source.** The plain JSON reader hashes its bytes and parsed format to
produce `DesignFile::content`. It returns no bundled model.
`OpenedEvaluation::find` combines the content digest and absolute path
with the pinned cache format, producer and kernel route. It tries the
`opened-designs` tier when the import cache is enabled, the file has no
usable saved model, and `reuse_import` is at its default. The matching
entry still has to pass adoption. A cold rebuild can write its kept
model asynchronously. A read for a pending key joins its writer, and the
pin also exposes `wait_for_kept_designs`. Require the observed completed
artifact produced by this cold open. An elapsed time or a host-reported
count supplies no fill or use evidence.
`io/src/design.rs:1511–1524,1643–1663`,
`io/src/design/import_cache.rs:122–150`,
`io/src/design/native_cache.rs:52–64`,
`engine/src/cmd/file.rs:452–475,2567–2642,2664–2757`,
`engine/src/lib.rs:2401–2454,2555–2562`.

**Procedure.** The runner provisions a private writable import cache for
the fresh P(12) process, leaves `SOLIDCRAFT_NO_MODEL_CACHE` unset and
tracks the initial writer. P(13) remains in that same process and its
active session. Let B be the P(11) baseline file and F the new far file.
P(12) has already compared baseline, cross, flip and far. Set height
back to flip and Undo it once to return to far with both stacks populated.
Use the first revert below. After it, reapply cross and then far, so F
has the same cross and height as P(12)'s far state. Save F with the
original JSON options to the same path. The pin makes an atomic replacement
and retains the old generation in `document.json.bak`. Observe those
writer effects under runner custody. P(13) reads the live path. Undo the
height edit to cross, again leaving both stacks populated, and issue the
second revert. Compare the first document, live units, analytic F2 and F3
target lineage, owner, wall, floor and drilled STL and both logical stacks
at each revert. Score every intervening delivery as well.
`engine/src/cmd/file.rs:518–521,3595–3643,4483–4503`,
`io/src/safe_write.rs:523–546`.

| Event | Live stock before the read | File read | Required first delivery |
|---|---|---|---|
| P(12) `doc.open` | Fresh process | B | Cold rebuild, baseline geometry, then observed fill from B |
| P(13) first `file.revert_saved` | Far, both stacks populated | B at its original path and mtime | Baseline geometry from the exact kept model, with both stacks empty |
| P(13) second `file.revert_saved` | Cross, both stacks populated | F at the same path and mtime as B | Kept-model miss and cold far rebuild, with both stacks empty |

**Timestamp counterexample.** Set and read back the exact same mtime,
Unix 1,700,000,000 s with 0 ns, after each writer closes and before the
next read. Record it from the file handle actually consumed.
The runner freezes and retains both generations and recomputes full-file
SHA-256 at each read. It binds the pinned key and the actual adopted
model to the read, lookup and use under `obs.file_fields@1`,
`obs.native_state@1`, `obs.handoff@1`, `obs.route_trace@1` and
`obs.first_delivery@1`. Receipt SHA-256 binds the bytes for review.
The native cache's content-derived key distinguishes the two saves.
A path-and-mtime host now collides deterministically. The second revert
has to drill at the far cap even though that host supplies B's kept
model. Equal times and different contents were also reproduced with two
ordinary scratch files written by atomic replacement. That exercise
establishes the timestamp control on this filesystem.

**Positive control.** P(5) still demands an observed F2 adoption at each
prime reset. The Round 3 retention replay covers the pin's store policy
at supplied byte costs. A live trace must show lookup, eligible baseline
producer and actual use for every required F2 reset and for the first revert. A cold
evaluation with equal output fails the adoption requirement. The disk
write, cache decode, adopted name provenance and first native deliveries
remain pending.

### Fixed controls and preserved measurements

C6 remains on Z with allowance 0.5 mm and chord 0.2 mm. In the mm
fixture, round the calculated far witness up to a whole mm. Its legal
insertion has `2H≤r` and H is exactly 3 mm. At far the side's area
exceeds either cap's area, shifting the stored cap rank by one in both
cap tie orders. The 3.175 mm inch fixture still exercises fractional
heights. The integral-only and fractional-only squat faults each have
a deciding fixture in every block.

| C6 mm measurement | Round 3 | Round 4 |
|---|---:|---:|
| Baseline [w,d,h] (mm) | [30,40,3.125] | [30,40,3] |
| Baseline H (mm) | 3.125 | 3 |
| Base z (mm) | −1.5625 | −1.5 |
| Insertion r−2H (mm) | 19.25 | 19.5 |
| Actual far H (mm) | 46.357 | 47 |
| Far base z and cap z (mm) | −23.1785, +23.1785 | −23.5, +23.5 |

The usual far computation for C6 mm now gives 46.232 mm before rounding
up to 47 mm. Its insertion radius stays 25.5 mm and flip stays 9.557 mm.
The inch radius stays 24.895903344619 mm and its r−2H stays
18.545903344619 mm. The smallest session edge gaps in C1–C4, C5, C6
and the drawn designs are respectively 0.041517053308, 0.178509966765,
0.352800264552 and 0.092494783201 mm. The C6 total stays 32 sessions.
The inherited three squat draw members stay draw 2 (mm), draw 5 (mm) and draw 7 (inches),
with (H, r) respectively (5.970, 13.584276071407),
(7.823, 18.237729586181) and (6.3627, 19.423477567844) mm.

C7 adds three insertions per unit. It samples signed cross gap
`L_y−L_x` at −0.25, 0, +0.25 mm and at −0.254, 0, +0.254 mm.
On each one-dimensional slice the widest unsampled interval in
[−0.5,+0.5] mm is at most 0.254 mm, including the gaps to the endpoints.
Bands narrower than 0.255 mm and stock combinations outside the fixed
slices and sampled draw domain are uncredited. The smallest cross gap
at insertion across fixed and drawn designs changes from 2 mm to 0 mm.
The absolute difference between R and the inscribed radius exceeds
4 mm at every C7 insertion. C7 supplies both sides of the excluded band
even for a guest that gets the exact-square point right. All 96 sessions
use the live guest path in the proposed procedure. Their earliest
reference check is P(2), where the modeled mutant changes radius.

C5 stays at 144 runs and all 213 level pairs. Dropping X leaves 194
pairs and dropping rotation 0 leaves 195, in separate ablations.
P(13) runs after every existing mode and every C7 mode, so both reload
outcomes accompany every covered pair. C7 tests axis Z, allowance
0.5 mm, chord 0.2 mm and the two listed length slices.

**Replay discrepancies in the prior reviews.** The Round 3 draw record
has the correct orders. RB145 printed three different orders because
its scratch generator passed the role indices 0 and 1 directly as
class indices, omitting the axis mapping. All previously matching
draw fields and RNG words remain as recorded.

| Draw and unit | RB145 printed order | Round 3 and Round 4 replay |
|---|---|---|
| 2 in, X | [3,0,2,1] | [3,1,2,0] |
| 5 mm, Z | [0,2,3,1] | [0,1,3,2] |
| 5 in, X | [1,2,3,0] | [0,2,3,1] |

The seven linked seam entries still certify `fbbba21c490a`, and the
row's citations refer to `979804475607`. A fresh same-line comparison of
the original 24 source ranges yields 9 differences and 15 matches. The
nine ranges listed in [Round 3](#source-line-comparison) and RB144 are
correct. RB144's summary count said ten. This recount does not move
either pin or edit [seams.tsv](../../joins/seams.tsv).

### Replay from this section

**Reference.** Label classes 0=w, 1=d, 2=h and 3=E. User lengths are in the design unit.
Use binary64 and s=1 mm or 25.4 mm per unit. E and allowance a are always in mm.
Set L=(s·w+E,s·d,s·h). For axis k from 0=X,1=Y,2=Z, set p=(k+1) mod 3, q=(k+2) mod 3.
R gives r=hypot(Lp/2,Lq/2)+a, H=Lk, base −H/2 on k and zero elsewhere, axis +k.
The single class table is X→(d,w), Y→(h,d), Z→(w,h) in (cross,height) order.
This applies to group, reopen, witnesses **and** last-class selection. E changes the Box
length expression. It never names a user parameter or replaces w in that table.

**Generator.** After candidate freeze use a runner-private 64-bit word B, recorded with the
draws. This replay uses B=`0x5c0d121300000001`. For i=0 through 7 set x to
B + `0x9e3779b97f4a7c15` × (i+1) modulo 2⁶⁴. Block a zero seed. Each next word uses unsigned
64-bit x, truncating each left shift. XOR x with x shifted left 13, then with the updated x
shifted right 7, then with the updated x shifted left 17. Return x. For grid [lo,hi] with
step g take k=next mod (1+round((hi−lo)/g)). Snap lo+k·g by rounding to the nearest
integer count of steps, then rounding the product with g to its grid decimals. Positive
ties round up. Equivalently select an integer grid tick and divide by 1000 or 10000.
No off-grid half tick is drawn.

1. Draw mm on axis i mod 3 and then inches on (i+1) mod 3 from that stream. Even i
   ends the mm walk on cross and the inch walk on height. Odd i reverses those roles.
2. Per design the first 11 words select baseline w,d,h, prime w, walked w,d,h, the
   last-class alternative, reopen cross and grouped cross,height. Use steps 0.001 mm in
   [2,40] mm or 0.0001 in in [0.08,1.5] in.
3. The next four select a in [0.1,2] mm, chord c in [0.005,0.2] mm, walked E and a
   spare E alternative each in [0.5,10] mm. All four steps are **0.001 mm**.
   Consume the spare even though no generated walk ends on E.
4. Remove the chosen last class from [0,1,2,3]. Using zero-based indexing, swap slot
   2 with next mod 3 then slot 1 with next mod 2. Append the chosen last class.
   Each pair consumes 34 words, including on rejection.
5. At baseline with only reopen cross replaced compute r and H. Set
   flip=floor((r/2−1)/s/g)·g and far=ceil((H+2r+1)/s/g)·g, snapped back to the
   design grid. These are **absolute height values**. When w is last use a second prime
   d′=d±2 mm or d±0.08 in, plus if s·d<20 mm and minus otherwise, snapped to the grid.
6. Generate both designs before testing either. Test in the order below. If either fails,
   consume the next pair from the same stream without resetting axes, last roles or seed.
   Block after 500 attempts. The reference checks below decide admission.

**Fixed values.** Columns after axis are [w,d,h], a, c, w prime, walk order, walked
[w,d,h,E], last alternative, reopen cross, group [cross,height], flip and far.

```text
C1 mm Z [6,8,12]       0   0.2   10  [0,1,2,3] [7,9,14,1.5]   2.5 10  [9,16]    2.201  25.807
C2 mm Z [6,8,12]       0.5 0.2   10  [0,2,1,3] [7,9,14,1.5]   5   5   [9,16]    1.608  23.434
C3 in X [1.5,.08,.5]   0.5 0.01  1.1 [1,3,0,2] [1,.35,.6,2]    .7  .3  [.4,1.4]  .1162   2.1619
C4 mm Y [2,40,30]      2   0.005 3   [2,0,3,1] [4,30,20,10]   25  39  [20,35]   9.762  84.052
C6 mm Z [30,40,3]       0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      9.557  47
C6 in Z [1.2,1.5,.125]  0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .3585 1.7562
C7 mm Z [20,19.75,30]   0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      4.784  54.138
C7 mm Z [20,20,30]      0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      4.84   54.361
C7 mm Z [20,20.25,30]   0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      4.896  54.585
C7 in Z [0.8,.79,1.2]   0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .1918 2.1643
C7 in Z [0.8,.8,1.2]    0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .1940 2.1732
C7 in Z [0.8,.81,1.2]   0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .1963 2.1822
```

Let b(n) be the parity of the set bits in j AND n. For C5 start from C1
for each axis X,Y,Z, allowance a=0,0.5,2 mm and index j=0..15. Rotate [0,1,2,3] **right**
by (j+1) mod 4. Use alternative [11,11,17,2.5] indexed by the resulting last class.
Use mm for b(9)=0 and inches for b(9)=1. Set c=0.005 mm for b(10)=0
and c=0.2 mm for b(10)=1. For inches multiply each baseline and walked user value,
w prime, any user alternative, reopen cross and both group values by 0.04 and round to four
decimals. This defines a second fixture. E, a, c and hole dimensions stay in mm.
Recompute witnesses and d′. Use mode j only. Draw i owns the 18 C5 controls with
j=i or i+8, one of each unit and chord per axis and allowance. Count these controls once.
Use each C6 and C7 design at each mode j=0..15. Assign j=i or i+8 to draw i
and count those four C6 and twelve C7 sessions once. Run all 16 modes of each
C1–C4 and drawn design.
Mode j uses b(4) for return order, b(5) for checkpoint Redo, b(6) for cap
traversal and b(8) for E edit route. For zero use walk order, empty Redo,
bottom-first traversal and timeline edit, respectively. For one use the
other branch.

**Procedure P for replay.** Start each mode with a fresh solidcore root, certification off,
no configurations and the pinned default evaluation cache budgets. Set explicit
units on the user parameters. Make an axis-aligned Box
centred at the origin, named Prism, with inputs w,d,h. Baseline B₀ is [w,d,h,0].
Every state below requires its actual first result. Keep all prior edits until explicitly reset.

1. Refuse missing axis and negative allowance −0.1 mm separately without mutation.
2. Insert the editable new body Stock using F1's named inputs for R. Undo to Prism alone
   and Redo to the saved post-insert state.
3. Export only Stock as binary STL at c. Reimport in mm without moving the origin into a
   disposable session and close it. The source retains two bodies.
4. Add a simple 1 mm diameter, 1 mm deep flat hole with explicit `targets: ["Stock"]`,
   numeric top-centre pick and direction −k. Undo to the bare cylinder and Redo.
5. Set w to prime, then reset. If w is last, also set d to d′, then reset. Require a real
   F2 reuse on each reset. Let T be the excursion just before the final reset.
6. For populated Redo set w to prime again and Undo. Checkpoint at B₀ with zero or one
   Redo as selected.
7. Set each walked value by class. After each edit Undo once and Redo once. Use
   `parameters.change` for user lengths. For E set F1's length to `w + <E> mm` by the
   mode route, or to `w` for E=0.
8. Undo the last once more, apply its alternative and require unchanged refusal of Redo.
9. Return nonbaseline classes individually in the original order or its reverse per mode.
10. Set both group values in one command, Undo, Redo, restore the checkpoint. Compare
    both logical stacks. Undo to T and Redo back to B₀. For populated Redo take the extra
    Redo to w prime then Undo to B₀. Otherwise require an unchanged Redo refusal.
11. Save plain JSON with no model cache and no preview. Freeze and check B. Set and record
    the runner-owned destination's mtime for P(12–13).
12. Open B alone in a new process and empty profile, with an enabled private cache. Require
    cold rebuild. Set cross, height to flip and height to far. Undo and Redo after each edit.
    Compare the drilled export on the first reopened state and those nine deliveries.
13. Still in that process, set height to flip and Undo to far. Wait for the completed cache
    write produced by P(12). Revert B and require a kept-model adoption and empty stacks.
    Set cross and then height to far. Save to B's absolute path with the same JSON flags.
    Freeze the new generation F and set the same mtime. Retain both receipts and prove
    distinct hashes. Undo the height edit to cross. Revert F and require a cold rebuild
    and empty stacks. Both reverts begin with both stacks populated. Score the delivered
    document, stacks and full model, name, cut and STL at every step.

**Admission in order.** For drawn designs evaluate only the independent reference R. Require
initial pairwise length gaps ≥0.5 mm. Require walked w different from prime,
walked d different from d′ when used and both group members changed. Include
the alternative versus the walked endpoint in the minimum gap. Check the
constructed witnesses in physical units. Require 2H<r−1 mm at flip and
H(far)−H(cross)>2r(cross)+0.5 mm. These inequalities follow from step 5 for the
generated witnesses. For baseline, both checkpoint states and both return
orders require H in [1.5,130] mm and r≤60 mm throughout. The lower H bound
includes flip and leaves stock below the 1 mm hole. Cap traversal and E
route leave R invariant. Require max(|Δr|,|ΔH|)>0.02 mm for each directed edit
edge in P(5–10,12), including the prime edits and resets, checkpoint preparation
and Undo, all successful length Undo and Redo, group to checkpoint restore,
post-restore stack probes and the walked versus alternative gap. Check the
unchanged R separately on checkpoint capture, refused Redos, export, save and
first reopen. Insertion and removal in P(2,4) change the feature set.
P(13) uses states already in P(12). Its outcomes and the two save digests are
scored after admission. C7 runs outside the initial gap filter. The smallest
C7 transition gap is 0.352800264552 mm.

**Measured admitted values.** The eight seeds, 16 specs, two spare E values
and swap indices per draw appear below. The columns are the fixed table's
columns without the case id, followed by d′ (also printed when unused)
and minimum gap in mm. All eight pairs enter on the first attempt.
Every field below matches the Round 3 draw transcript. The Round 2 to
Round 3 change concerned only draws 2, 5 and 7, which moved from attempts
2, 3 and 4 respectively to attempt 1.

```text
discarded E alternatives and swaps 6.807 [1, 0] 9.481 [1, 1]
draw 0 0xfa448bcc7f4a7c16 tries 1
Mm X [39.861, 34.972, 29.851] 0.105 0.016 35.134 [3, 0, 2, 1] [25.971, 8.056, 5.221, 5.446] 25.11 36.994 [37.672, 9.679] 10.936 88.607 d'=32.972 min=0.778029568
In Y [1.062, 0.397, 0.7743] 0.954 0.053 0.5097 [0, 3, 2, 1] [1.4095, 0.8351, 0.639, 6.956] 0.1267 0.6506 [0.2503, 0.1715] 0.2907 1.757 d'=0.477 min=0.664709093
discarded E alternatives and swaps 5.624 [1, 1] 7.707 [0, 0]
draw 1 0x987c0585fe94f82b tries 1
Mm Y [28.323, 36.989, 33.034] 0.336 0.011 20.397 [0, 3, 2, 1] [3.582, 11.003, 7.0, 7.229] 17.058 27.293 [25.582, 32.309] 9.001 77.995 d'=34.989 min=0.765212376
In Z [1.4213, 1.0005, 1.3407] 1.755 0.191 1.3975 [2, 3, 1, 0] [1.1818, 1.4992, 1.4965, 2.034] 0.4559 0.4977 [1.1948, 1.1204] 0.2745 2.6358 d'=0.9205 min=0.246470066
discarded E alternatives and swaps 1.121 [2, 1] 7.29 [1, 0]
draw 2 0x36b37f3f7ddf7440 tries 1
Mm Z [19.288, 13.172, 5.97] 1.906 0.117 20.061 [1, 2, 3, 0] [29.01, 23.75, 2.494, 7.797] 18.778 17.037 [33.435, 35.217] 5.336 32.318 d'=15.172 min=0.190936296
In X [0.7636, 1.3928, 0.7313] 0.772 0.193 1.1113 [3, 1, 2, 0] [0.2285, 1.3028, 0.502, 3.238] 0.2343 0.5314 [1.1956, 1.2237] 0.2018 1.7678 d'=1.3128 min=0.147320000
discarded E alternatives and swaps 1.681 [1, 1] 3.485 [0, 1]
draw 3 0xd4eaf8f8fd29f055 tries 1
Mm X [12.196, 17.827, 38.493] 1.291 0.113 3.803 [1, 3, 2, 0] [31.799, 16.502, 39.338, 7.776] 15.845 15.276 [31.279, 22.807] 9.998 57.192 d'=19.827 min=0.264921483
In Y [0.9647, 1.0972, 0.2199] 0.513 0.11 1.1974 [3, 1, 0, 2] [0.9907, 1.0592, 0.6289, 2.245] 0.897 1.1982 [0.7462, 0.8847] 0.3553 2.7153 d'=1.0172 min=0.243306867
discarded E alternatives and swaps 6.018 [0, 0] 7.561 [0, 0]
draw 4 0x732272b27c746c6a tries 1
Mm Y [36.29, 35.342, 14.385] 1.381 0.165 32.321 [1, 3, 0, 2] [12.754, 20.739, 14.711, 2.526] 6.202 34.473 [12.87, 19.16] 12.203 89.158 d'=33.342 min=0.112394284
In Z [0.8964, 0.3485, 0.7963] 0.241 0.008 0.6114 [1, 3, 0, 2] [1.1753, 0.3979, 0.3385, 0.867] 0.1543 0.1612 [1.3575, 0.8859] 0.0613 1.2387 d'=0.4285 min=0.184954287
discarded E alternatives and swaps 6.271 [2, 1] 6.305 [2, 1]
draw 5 0x1159ec6bfbbee87f tries 1
Mm Z [21.237, 28.424, 7.823] 0.497 0.043 10.36 [0, 1, 3, 2] [7.984, 18.482, 16.957, 7.256] 17.107 7.6 [5.56, 12.393] 6.604 39.24 d'=26.424 min=0.150000000
In X [0.5586, 0.8517, 0.7032] 1.195 0.2 0.5216 [0, 2, 3, 1] [0.451, 0.8332, 0.9992, 7.13] 0.6051 0.5523 [0.2646, 0.6491] 0.2076 1.5863 d'=0.7717 min=0.151444568
discarded E alternatives and swaps 3.845 [0, 1] 2.847 [0, 1]
draw 6 0xaf9166257b096494 tries 1
Mm X [18.975, 23.465, 36.442] 0.28 0.108 27.725 [3, 2, 0, 1] [29.804, 36.322, 39.392, 4.275] 20.558 3.727 [11.207, 3.8] 8.298 57.168 d'=21.465 min=0.708726998
In Y [0.2116, 1.477, 0.9101] 1.409 0.032 1.228 [3, 2, 0, 1] [0.4494, 0.8926, 1.258, 6.644] 1.0824 0.2201 [0.7196, 0.1878] 0.0646 1.9327 d'=1.397 min=1.024046649
discarded E alternatives and swaps 1.818 [1, 1] 8.28 [0, 0]
draw 7 0x4dc8dfdefa53e0a9 tries 1
Mm Y [31.763, 28.222, 18.185] 0.277 0.061 6.243 [0, 3, 2, 1] [37.251, 34.751, 36.358, 3.373] 22.798 5.934 [8.314, 39.481] 7.216 62.089 d'=26.222 min=1.141498076
In Z [0.3166, 1.3746, 0.2505] 1.509 0.198 0.8877 [2, 3, 1, 0] [0.4164, 1.2441, 1.1292, 1.075] 0.1962 0.8454 [0.2501, 0.1567] 0.3937 2.0225 d'=1.2946 min=0.092494783
```

### Model checks and ablations

The model runs 592 reference sessions. Its P(5–12) command schedule issues
24,208 entries, reusing the same reference states in P(13). P(13) adds
eight steps per session, 4,736 total, including 1,184 reverts.
Exports and individual comparison events are separate from those counts.
C5 contributes 18 sessions to each block, C6 contributes 4 and C7
contributes 12. Each block also runs its two drawn designs in all 16
modes. C1–C4 provide 64 fixed sessions outside the blocks.

| Fault | Fails with Round 4 | Deciding observation and ablation |
|---|---|---|
| Use the first stock's cap on a same-process load | 336 fixed, 256 drawn | F's first delivery uses B's cap. Passes every session without P(13). |
| Use the last stock's cap on a same-process load | 336 fixed, 256 drawn | B's first revert delivery uses the far cap. Passes every session without P(13). |
| Keep a model by path only | 336 fixed, 256 drawn | F takes B's kept geometry on the second revert. Passes every session without P(13). |
| Keep a model by path and mtime | 336 fixed, 256 drawn | Same wrong route and wrong first geometry. Passes if P(13) is removed or if F has a different mtime. |
| Rebuild even on the kept-model hit | 336 fixed, 256 drawn | Missing B adoption on the first revert. Passes without P(13). |
| Retain Undo on revert, or retain Redo on revert | 336 fixed and 256 drawn for each | Both incoming stacks are populated. Each mutant leaves a stack after revert and passes without P(13). |
| Inscribe when the cross gap is <0.5 mm | 96 C7 sessions, eight blocks | Wrong radius at P(2). Removing C7 lets the guest pass all eight blocks. |
| Inscribe only for a nonzero cross gap <0.5 mm | 64 C7 sessions, eight blocks | Both near-square signs fail at P(2). Removing C7 again lets it pass all eight blocks. |
| Refuse squat stock only at exact whole-mm H | 16 C6 sessions, eight blocks | C6 mm at P(2). Removing C6 lets it pass all eight blocks. |
| Use area rank after reopen only at exact whole-mm H | 16 C6 sessions, eight blocks | C6 mm at far in both tie orders. The earlier runs had no integral-H reopen check at a mismatched rank. |

The older broad squat refusal still fails 32 C6 sessions and three
drawn members. The guest that accepts squat stock only at whole-mm H
now fails 16 C6 sessions, down from 32, because the mm C6 now matches
its branch. It still fails three drawn members and every complete
block. The under-4-mm refusal still fails 32 C6 sessions and no drawn
member. The original area-rank fault fails all 336 fixed and 256 drawn
sessions. This preserves the earlier C2 nearest-pick and rank ablation.
Zero allowance on X/Y, zero allowance on inch Y and the coarse Y mesh
still need their assigned fixed C5 controls. Each of the original 69
catalogue faults fails the fixed suite and every complete block. See the
[Round 2 catalogue](#probe-results-and-limits) for those mutations.
The C4 tolerance comparator, STL nearest-even ties and Prism-only null
also pass their checks.

**Recompute.** From `~/.cache/p20d-1213`, run
`TMPDIR="$PWD/tmp" rustc --edition 2024 -C opt-level=2 -C codegen-units=2 probe.rs -o probe`
and `./probe > out`. The model reuses Round 3's shape and history tests.
It represents closed-save contents with model document values. It models
the first delivered result, the kept-model lookup and the logical stacks
through the two reverts. It does not serialize or parse SolidCraft
geometry. `python3 mtime.py` independently exercises equal timestamp
and different SHA-256 on actual filesystem replacements of synthetic JSON.
`python3 replay.py` reads this report's transcript from `candidate.md`,
regenerates the eight pairs by integer ticks and rechecks the C5 count
and rotation ablation.

| Scratch file | SHA-256 |
|---|---|
| `probe.rs` | `fed2730acf8a479cddc0bcab19711e0cfff8b596aa69d0912aefbbb7bd46b2c7` |
| `out` | `c0eb0674cac998a20516115f2cbe8475e1adfa2c816c575f70e9d04a817f5871` |
| `replay.py` | `cec73177062e6f44c3af2cdfc070efcd226adfd713580843194543f751ef0ec8` |
| `mtime.py` | `532bd3f6f72c4088b5741eb225a2998082bff440a6baa9bf270bbbafb1f58d62` |
| `mtime-out` | `193ff9ae8ccf7988bb66fa84033d3f38659eef9b3008f4745666c6f5e64289c7` |
| `pin-spans` | `9a3a6570355011e571036315c9a73d5107fcb6d30cb1a6e24260ee621dd5ebba` |

The scratch filesystem read both fixture generations at
1,700,000,000,000,000,000 ns. Their SHA-256 values were
`ab3fbc916458f96a40d29b4c90562bc1c165c7407117611125583452c6123e69` and
`06ea91b3bc578f06b40a3f4a27ed02493be2059c607a8cd573c1fe74272f5f27`.

### Scratch validation

From the plugins-home root, V is `~/.cache/p20d-1213/val/plan`. Copy the
installed joins and gates to V and substitute the candidate study and
manifest. The candidate full SolidCraft study copy has 101 lines and
changes only SO121, on line 65. Its SHA-256 is `e8292b57f49707187fc6580f22ba7d872b785b68a919e97ddaf5fa78469db7c1`.

| `tools/xtask/target/debug/xtask` arguments | Result |
|---|---|
| `joins docs --hash solidcraft SO121 V/joins` | `7a5529be2b06b98d` |
| `joins docs` and `joins docs V/joins` | Both exit 0. SolidCraft missing operations 106→107, SO-05 uses 43→44 and SO-27 uses 12→13. The other join statistics agree. |
| `seams V/joins ..` | 780 verified. |
| `joins docs --gates solidcraft V/joins`, with reviews absent | Exit 1 naming both missing reviews. |
| Same with both scratch reviews | Exit 0 for SG1/SO-R1. Each stand-in held only `Verdict SO121: accept 7a5529be2b06b98d`. Both were deleted afterward. |

**Limits.** The model, source reading and validator run are planning
evidence. Native runner instrumentation, the pinned live control, SDK
cylinder planning, the real kept-model writes and reads, B-rep and STL
delivery still need verification. The temporary verdicts establish
manifest wiring. RB170 and RB171 remain pending.

---

## Round 3 · 13 December 2026 UTC · P20c

**For review.** [SO121](solidcraft.tsv) has fingerprint `c98f762138c56f5a`.
The [manifest](gates-solidcraft.tsv) names RB144 for correctness and RB145 for
recomputation. [RB123](../RB123-so-review.md) rejected round 2 because its insertion
shape filter hid a valid squat-stock region. [RB124](../RB124-so-review.md)
reproduced the fixed geometry, 213 level pairs, transition gaps and draws 0 and 2
under the round-2 rule. The full round-2 transcript below retains those figures.

Round 3 drops the insertion condition `2H > r + 1 mm` and adds C6, a fixed
squat-at-insertion case in mm and inches. Both C6 heights are fractional in
physical mm. The SDK guest step waits on `missing:model.cylinder`. The native
reference uses `solid.cylinder`. The workflow reads the selected Box under
`document.read` and uses `document.edit` to insert the planned `cad.feature`.
The SDK's `tx.cad()?.insert` supplies the edit boundary. The runner owns native
history, reads and files. The no-op leaves Prism alone with no F2 or Stock.
[SDK §5.4](../../../sdk.md#54-vectoreffect-vectorgenerator-mesheffect-cadfeature),
[document-api.md:2127–2131](../../../document-api.md#L2127).

**Measured.** The reference passed 240 fixed and 256 generated sessions across
eight blocks. All 69 inherited faults failed the fixed suite and each complete
block. The squat refusal and integer-mm-only squat guest fail P(2) on both C6
designs and on the squat member of draws 2, 5 and 7. A rank host with a correct
saved name and a stale area rank fails on both designs in every draw. Draws 0, 1,
3, 4 and 6 replay unchanged. The native control, SDK cylinder guest and trusted
runner still await a live run.

### Squat and area rank

C6 keeps the C1 walk, group, checkpoint and reopen procedure. It adds two
insertion designs on Z with allowance 0.5 mm. Both are within the legal shape
limits. Each runs in all 16 modes. In each block i there are four C6 sessions,
one per unit at j=i and j=i+8, alongside the 18 C5 controls.

| Squat insertion | H (mm) | r (mm) | r−2H (mm) |
|---|---:|---:|---:|
| C6 mm, Z | 3.125 | 25.500000000 | 19.250000000 |
| C6 inch, Z | 3.175 | 24.895903345 | 18.545903345 |
| Draw 2 mm, Z | 5.970 | 13.584276071 | 1.644276071 |
| Draw 5 mm, Z | 7.823 | 18.237729586 | 2.591729586 |
| Draw 7 inch, Z | 6.3627 | 19.423477568 | 6.698077568 |

The guest is called at insertion. Later stock edits are native, so a squat
shape after insertion cannot exercise that guest path. The two fixed heights and
all three squat draws exercise the integer-mm-only counterexample.

Each cap has area πr². The side has area 2πrH. At flip the caps lead and at far
the side leads, shifting both cap ranks by one for either stable cap tie order.
Every insertion rank therefore disagrees with the top rank at flip or far. In
the model's top-first tie order, five of the 22 designs (C1–C4, two C6 and 16
generated) disagree at far and the other 17 disagree at flip. Some first fail
already at the earlier cross edit. The nearest-original-pick control still
chooses the side at far in all 22 designs. The explicit Stock target and actual
owner trace remain necessary on coplanar Box and Cylinder caps. The omitted-target route stays outside the credited scope. See the Round 2
custody trace below and [RB123](../RB123-so-review.md#hard-counterexample-inside-the-declared-residual-and-observable-only-by-runner-trace).

### Prime reset cache at the pin

**Source, `solidcraft@979804475607`.** A successful prime changes a parameter and
settles the existing model. `engine/src/cmd/parameters.rs:340–412` writes the
value and calls `settle_value_edit`. `engine/src/lib.rs:3216–3249,4052–4056,4960–4962,5096–5108,5153–5158`
drops document lookup proofs and evaluates that same model without replacing its
`EvalCache`. `doc/src/eval.rs:12340–12344` clears the in-memory fingerprint proof.
`doc/src/placement_reuse.rs:24–46` takes changed geometry inputs through normal
evaluation. `doc/src/eval_release.rs:295–348` releases superseded kernel forms
while retaining the cache entries and their geometry records.

The F2 whole-state key uses its id, resolved inputs, document context and the
incoming F1 state. A reset to the same explicit value restores the baseline key.
F2 is a reference-free new-body primitive, so it can also store a change keyed
by its read inputs. The w and optional d excursions use separate keys. The
baseline exists before the first prime and is eligible at both resets. The
cache tries the whole state first, then eligible relative or read changes.
`doc/src/eval.rs:4156–4174,5799–5820,6256–6292,6348–6377,6774,7343–7346,10731–10747,10913–10927`.

The pin gives each store 4,096 entries. The whole-state budget is 64 MiB and the
default change budget is 2 GiB (`SOLIDCRAFT_CHANGE_CACHE_MB` can override it).
`CacheEntry::put` charges retained B-rep data, and `Store::put` evicts only
above the entry or byte limit. The main fixture starts fresh and has three
features and at most three parameter tuples through P(5). The separate import
session adds nothing to this store. The baseline is expected to survive both
resets at the default budgets. This is a source deduction from key reuse,
small analytic topology and the eviction rule. Actual charged bytes and the
F2 adoption event on every reset still need the live trace. A synthetic replay
using the pinned `Store` retained both reset hits at each budget and evicted
the baseline when forced over budget. It used supplied byte charges.
`doc/src/eval.rs:2420–2453,3024–3054,3099–3137,3280–3318,7144–7166,11373–11394`,
`doc/src/eval_overlap.rs:412–418`, `kernel-solidcore/src/body.rs:3477–3502`.

### Source line comparison

**Source.** The seven linked seam records still resolve symbols at
`fbbba21c490a` in [seams.tsv](../../joins/seams.tsv). The row's own line
citations are at `979804475607`. Slicing each blob at the same numeric line
ranges gives the differences below. Line shifts count as differences here,
even if the symbol's code still matches at its moved location.

| Path under `crates/` | SO121 ranges differing at the same line numbers |
|---|---|
| `doc/src/eval.rs` | 10731–10747, 10913–11020, 25644–25778, 32636–32654 |
| `engine/src/cmd/features.rs` | 2259–2272, 7417–7424 |
| `engine/src/lib.rs` | 6077–6158 |
| `io/src/lib.rs` | 1599–1629, 2921–2942 |

This reproduces RB123's four differing ranges among its ten comparisons.
Its other six match, including the narrower 1559–1578 span in
`doc/src/document.rs`. The remaining SO121 source-column ranges match at the
same numbers. The validator's 780 verified seams refer to their registered
revisions.

### Replay from this section

**Reference.** Label classes 0=w, 1=d, 2=h and 3=E. User lengths are in the design unit.
Use binary64 and s=1 mm or 25.4 mm per unit. E and allowance a are always in mm.
Set L=(s·w+E,s·d,s·h). For axis k from 0=X,1=Y,2=Z, set p=(k+1) mod 3, q=(k+2) mod 3.
R gives r=hypot(Lp/2,Lq/2)+a, H=Lk, base −H/2 on k and zero elsewhere, axis +k.
The single class table is X→(d,w), Y→(h,d), Z→(w,h) in (cross,height) order.
This applies to group, reopen, witnesses **and** last-class selection. E changes the Box
length expression. It never names a user parameter or replaces w in that table.

**Generator.** After candidate freeze use a runner-private 64-bit word B, recorded with the
draws. This replay uses B=`0x5c0d121300000001`. For i=0 through 7 set x to
B + `0x9e3779b97f4a7c15` × (i+1) modulo 2⁶⁴. Block a zero seed. Each next word uses unsigned
64-bit x, truncating each left shift. XOR x with x shifted left 13, then with the updated x
shifted right 7, then with the updated x shifted left 17. Return x. For grid [lo,hi] with
step g take k=next mod (1+round((hi−lo)/g)). Snap lo+k·g by rounding to the nearest
integer count of steps, then rounding the product with g to its grid decimals. Positive
ties round up. Equivalently select an integer grid tick and divide by 1000 or 10000.
No off-grid half tick is drawn.

1. Draw mm on axis i mod 3 and then inches on (i+1) mod 3 from that stream. Even i
   ends the mm walk on cross and the inch walk on height. Odd i reverses those roles.
2. Per design the first 11 words select baseline w,d,h, prime w, walked w,d,h, the
   last-class alternative, reopen cross and grouped cross,height. Use steps 0.001 mm in
   [2,40] mm or 0.0001 in in [0.08,1.5] in.
3. The next four select a in [0.1,2] mm, chord c in [0.005,0.2] mm, walked E and a
   spare E alternative each in [0.5,10] mm. All four steps are **0.001 mm**.
   Consume the spare even though no generated walk ends on E.
4. Remove the chosen last class from [0,1,2,3]. Using zero-based indexing, swap slot
   2 with next mod 3 then slot 1 with next mod 2. Append the chosen last class.
   Each pair consumes 34 words, including on rejection.
5. At baseline with only reopen cross replaced compute r and H. Set
   flip=floor((r/2−1)/s/g)·g and far=ceil((H+2r+1)/s/g)·g, snapped back to the
   design grid. These are **absolute height values**. When w is last use a second prime
   d′=d±2 mm or d±0.08 in, plus if s·d<20 mm and minus otherwise, snapped to the grid.
6. Generate both designs before testing either. Test in the order below. If either fails,
   consume the next pair from the same stream without resetting axes, last roles or seed.
   Block after 500 attempts. The reference checks below decide admission.

**Fixed values.** Columns after axis are [w,d,h], a, c, w prime, walk order, walked
[w,d,h,E], last alternative, reopen cross, group [cross,height], flip and far.

```text
C1 mm Z [6,8,12]       0   0.2   10  [0,1,2,3] [7,9,14,1.5]   2.5 10  [9,16]    2.201  25.807
C2 mm Z [6,8,12]       0.5 0.2   10  [0,2,1,3] [7,9,14,1.5]   5   5   [9,16]    1.608  23.434
C3 in X [1.5,.08,.5]   0.5 0.01  1.1 [1,3,0,2] [1,.35,.6,2]    .7  .3  [.4,1.4]  .1162   2.1619
C4 mm Y [2,40,30]      2   0.005 3   [2,0,3,1] [4,30,20,10]   25  39  [20,35]   9.762  84.052
C6 mm Z [30,40,3.125]   0.5 0.2  10  [0,1,2,3] [7,9,14,1.5]     2.5 10 [9,16]      9.557  46.357
C6 in Z [1.2,1.5,.125]  0.5 0.2  .4  [0,1,2,3] [.28,.36,.56,1.5] 2.5 .4 [.36,.64] .3585 1.7562
```

Let b(n) be the parity of the set bits in j AND n. For C5 start from C1
for each axis X,Y,Z, allowance a=0,0.5,2 mm and index j=0..15. Rotate [0,1,2,3] **right**
by (j+1) mod 4. Use alternative [11,11,17,2.5] indexed by the resulting last class.
Use mm for b(9)=0 and inches for b(9)=1. Set c=0.005 mm for b(10)=0
and c=0.2 mm for b(10)=1. For inches multiply each baseline and walked user value,
w prime, any user alternative, reopen cross and both group values by 0.04 and round to four
decimals. This defines a second fixture. E, a, c and hole dimensions stay in mm.
Recompute witnesses and d′. Use mode j only. Draw i owns the 18 C5 controls with
j=i or i+8, one of each unit and chord per axis and allowance. Count these controls once.
Use both C6 rows at each mode j=0..15. Assign j=i or i+8 to draw i and count each
of those four sessions once. Run all 16 modes of each C1–C4 and drawn design.
Mode j uses b(4) for return order, b(5) for checkpoint Redo, b(6) for cap
traversal and b(8) for E edit route. For zero use walk order, empty Redo,
bottom-first traversal and timeline edit, respectively. For one use the
other branch.

**Procedure P for replay.** Start each mode with a fresh solidcore root, certification off,
no configurations and the pinned default evaluation cache budgets. Set explicit
units on the user parameters. Make an axis-aligned Box
centred at the origin, named Prism, with inputs w,d,h. Baseline B₀ is [w,d,h,0].
Every state below requires its actual first result. Keep all prior edits until explicitly reset.

1. Refuse missing axis and negative allowance −0.1 mm separately without mutation.
2. Insert the editable new body Stock using F1's named inputs for R. Undo to Prism alone
   and Redo to the saved post-insert state.
3. Export only Stock as binary STL at c. Reimport in mm without moving the origin into a
   disposable session and close it. The source retains two bodies.
4. Add a simple 1 mm diameter, 1 mm deep flat hole with explicit `targets: ["Stock"]`,
   numeric top-centre pick and direction −k. Undo to the bare cylinder and Redo.
5. Set w to prime, then reset. If w is last, also set d to d′, then reset. Require a real
   F2 reuse on each reset. Let T be the excursion just before the final reset.
6. For populated Redo set w to prime again and Undo. Checkpoint at B₀ with zero or one
   Redo as selected.
7. Set each walked value by class. After each edit Undo once and Redo once. Use
   `parameters.change` for user lengths. For E set F1's length to `w + <E> mm` by the
   mode route, or to `w` for E=0.
8. Undo the last once more, apply its alternative and require unchanged refusal of Redo.
9. Return nonbaseline classes individually in the original order or its reverse per mode.
10. Set both group values in one command, Undo, Redo, restore the checkpoint. Compare
    both logical stacks. Undo to T and Redo back to B₀. For populated Redo take the extra
    Redo to w prime then Undo to B₀. Otherwise require an unchanged Redo refusal.
11. Save plain JSON with no model cache or preview. Freeze and check the file.
12. Open that artifact alone in an empty profile, then set cross, height to flip and height
    to far. Undo and Redo after each edit. Compare the drilled export on the first reopened
    state and those nine deliveries.

**Admission in order.** Evaluate only the independent reference R. Require
initial pairwise length gaps ≥0.5 mm. Require walked w different from prime,
walked d different from d′ when used and both group members changed. Include
the alternative versus the walked endpoint in the minimum gap. Check the
constructed witnesses in physical units. Require 2H<r−1 mm at flip and
H(far)−H(cross)>2r(cross)+0.5 mm. These inequalities follow from step 5 for the
generated witnesses. For baseline, both checkpoint states and both return
orders require H in [1.5,130] mm and r≤60 mm throughout. The lower H bound
includes flip and leaves stock below the 1 mm hole. Cap traversal and E
route leave R invariant. Require max(|Δr|,|ΔH|)>0.02 mm for each directed edit
edge in P(5–10,12), including the prime edits and resets, checkpoint preparation
and Undo, all successful length Undo and Redo, group to checkpoint restore,
post-restore stack probes and the walked versus alternative gap. Check the
unchanged R separately on checkpoint capture, refused Redos, export, save and
first reopen. Insertion and removal in P(2,4) change the feature set.
The smallest gap is 0.041517053308 mm in C1–C4, 0.178509966765 mm in C5,
0.352800264552 mm in C6 and 0.092494783201 mm in the new generated pairs.

**Measured admitted values.** The eight seeds, 16 specs, two spare E values
and swap indices per draw appear below. The columns are the fixed table's
columns without the case id, followed by d′ (also printed when unused)
and minimum gap in mm. All eight pairs enter on the first attempt.
The only changes from the round-2 transcript are draws 2, 5 and 7, whose
attempt numbers change from 2, 3 and 4 to 1. Each old first pair violated
the deleted condition and passes every remaining reference predicate.

```text
discarded E alternatives and swaps 6.807 [1, 0] 9.481 [1, 1]
draw 0 0xfa448bcc7f4a7c16 tries 1
Mm X [39.861, 34.972, 29.851] 0.105 0.016 35.134 [3, 0, 2, 1] [25.971, 8.056, 5.221, 5.446] 25.11 36.994 [37.672, 9.679] 10.936 88.607 d'=32.972 min=0.778029568
In Y [1.062, 0.397, 0.7743] 0.954 0.053 0.5097 [0, 3, 2, 1] [1.4095, 0.8351, 0.639, 6.956] 0.1267 0.6506 [0.2503, 0.1715] 0.2907 1.757 d'=0.477 min=0.664709093
discarded E alternatives and swaps 5.624 [1, 1] 7.707 [0, 0]
draw 1 0x987c0585fe94f82b tries 1
Mm Y [28.323, 36.989, 33.034] 0.336 0.011 20.397 [0, 3, 2, 1] [3.582, 11.003, 7.0, 7.229] 17.058 27.293 [25.582, 32.309] 9.001 77.995 d'=34.989 min=0.765212376
In Z [1.4213, 1.0005, 1.3407] 1.755 0.191 1.3975 [2, 3, 1, 0] [1.1818, 1.4992, 1.4965, 2.034] 0.4559 0.4977 [1.1948, 1.1204] 0.2745 2.6358 d'=0.9205 min=0.246470066
discarded E alternatives and swaps 1.121 [2, 1] 7.29 [1, 0]
draw 2 0x36b37f3f7ddf7440 tries 1
Mm Z [19.288, 13.172, 5.97] 1.906 0.117 20.061 [1, 2, 3, 0] [29.01, 23.75, 2.494, 7.797] 18.778 17.037 [33.435, 35.217] 5.336 32.318 d'=15.172 min=0.190936296
In X [0.7636, 1.3928, 0.7313] 0.772 0.193 1.1113 [3, 1, 2, 0] [0.2285, 1.3028, 0.502, 3.238] 0.2343 0.5314 [1.1956, 1.2237] 0.2018 1.7678 d'=1.3128 min=0.147320000
discarded E alternatives and swaps 1.681 [1, 1] 3.485 [0, 1]
draw 3 0xd4eaf8f8fd29f055 tries 1
Mm X [12.196, 17.827, 38.493] 1.291 0.113 3.803 [1, 3, 2, 0] [31.799, 16.502, 39.338, 7.776] 15.845 15.276 [31.279, 22.807] 9.998 57.192 d'=19.827 min=0.264921483
In Y [0.9647, 1.0972, 0.2199] 0.513 0.11 1.1974 [3, 1, 0, 2] [0.9907, 1.0592, 0.6289, 2.245] 0.897 1.1982 [0.7462, 0.8847] 0.3553 2.7153 d'=1.0172 min=0.243306867
discarded E alternatives and swaps 6.018 [0, 0] 7.561 [0, 0]
draw 4 0x732272b27c746c6a tries 1
Mm Y [36.29, 35.342, 14.385] 1.381 0.165 32.321 [1, 3, 0, 2] [12.754, 20.739, 14.711, 2.526] 6.202 34.473 [12.87, 19.16] 12.203 89.158 d'=33.342 min=0.112394284
In Z [0.8964, 0.3485, 0.7963] 0.241 0.008 0.6114 [1, 3, 0, 2] [1.1753, 0.3979, 0.3385, 0.867] 0.1543 0.1612 [1.3575, 0.8859] 0.0613 1.2387 d'=0.4285 min=0.184954287
discarded E alternatives and swaps 6.271 [2, 1] 6.305 [2, 1]
draw 5 0x1159ec6bfbbee87f tries 1
Mm Z [21.237, 28.424, 7.823] 0.497 0.043 10.36 [0, 1, 3, 2] [7.984, 18.482, 16.957, 7.256] 17.107 7.6 [5.56, 12.393] 6.604 39.24 d'=26.424 min=0.150000000
In X [0.5586, 0.8517, 0.7032] 1.195 0.2 0.5216 [0, 2, 3, 1] [0.451, 0.8332, 0.9992, 7.13] 0.6051 0.5523 [0.2646, 0.6491] 0.2076 1.5863 d'=0.7717 min=0.151444568
discarded E alternatives and swaps 3.845 [0, 1] 2.847 [0, 1]
draw 6 0xaf9166257b096494 tries 1
Mm X [18.975, 23.465, 36.442] 0.28 0.108 27.725 [3, 2, 0, 1] [29.804, 36.322, 39.392, 4.275] 20.558 3.727 [11.207, 3.8] 8.298 57.168 d'=21.465 min=0.708726998
In Y [0.2116, 1.477, 0.9101] 1.409 0.032 1.228 [3, 2, 0, 1] [0.4494, 0.8926, 1.258, 6.644] 1.0824 0.2201 [0.7196, 0.1878] 0.0646 1.9327 d'=1.397 min=1.024046649
discarded E alternatives and swaps 1.818 [1, 1] 8.28 [0, 0]
draw 7 0x4dc8dfdefa53e0a9 tries 1
Mm Y [31.763, 28.222, 18.185] 0.277 0.061 6.243 [0, 3, 2, 1] [37.251, 34.751, 36.358, 3.373] 22.798 5.934 [8.314, 39.481] 7.216 62.089 d'=26.222 min=1.141498076
In Z [0.3166, 1.3746, 0.2505] 1.509 0.198 0.8877 [2, 3, 1, 0] [0.4164, 1.2441, 1.1292, 1.075] 0.1962 0.8454 [0.2501, 0.1567] 0.3937 2.0225 d'=1.2946 min=0.092494783
```

### Falsifiable model checks

The [Round 2 catalogue](#probe-results-and-limits) supplies the full 69 cases
and their ablations. Round 3 reran each case through the same comparators. All
69 failed at least one fixed session. All failed each of the eight blocks using
the generated pair and its assigned C5 cases alone. Generated pairs alone
still miss the three fixed-level faults: zero allowance on X/Y, zero allowance
on inch Y, and the coarse mesh on Y at chord 0.005 mm. The C5 pair check gives
213 of 213 level pairs, or 195 after omitting walk rotation 0. The 240 fixed and
256 generated reference sessions issued 20,320 modeled procedure entries
from the prime onwards. The C4 near-tolerance comparator and both STL
nearest-even tie controls reproduced. C6 adds 2,304 signed threshold sets to
the old 15,120 fixed-state sets.

| Guest fault | Failures with C6 | Failed round-3 blocks after deleting C6 | Failed round-2 blocks without C6 |
|---|---:|---:|---:|
| Refuse any squat stock at insertion | 32 of 32 C6 sessions and 8 of 8 blocks | 3 of 8 | 0 of 8 |
| Accept squat stock only at integer H in mm | 32 of 32 C6 sessions and 8 of 8 blocks | 3 of 8 | 0 of 8 |
| Refuse squat stock with H<4 mm | 32 of 32 C6 sessions and 8 of 8 blocks | 0 of 8 | 0 of 8 |

The under-4-mm variant isolates the fixed witness on the new transcript. The
broader RB123 guest passes the entire old fixture and draws, and passes the
round-3 fixed suite without C6. The new transcript independently includes
three squat triggers. C6 supplies a seed-independent witness for every
modeled squat fault in the table.

The area-rank host uses the semantic saved name and substitutes the stored
rank only on reopen. It fails all 240 fixed and all 256 generated sessions.
C2 rejects both that host and the nearest-pick host in all 16 modes. Both
pass C2 if the reopen edits are removed. The C5 axis × zero test, lookup
order tests, explicit edge list and F2 adoption, restored stacks, load units,
named formulas, adopted mesh and hole depth/opening comparisons all remain
in the round-2 procedure. The common cross/height table drives the last
change, grouped user changes and all reopen witnesses together. This retains
the [RB101](../RB101-so-review.md) and [RB102](../RB102-so-review.md) fixes.
The no-op model has no F2 or Stock at P(2).

**Recompute.** From `~/.cache/p20c-1213/`, the dependency-free model runs with
`TMPDIR="$PWD/tmp" rustc --edition 2024 -C opt-level=2 -C codegen-units=2 probe.rs -o probe`
and `./probe > out`. A second implementation (`replay.py`) selected integer
ticks and checked every printed field, swap, gap and attempt against the
report. It independently counted the C5 pairs and tested the rotation
ablation. The cache probe takes the constants and generic store
from the pin, omitting its comments. It runs with `rustc --edition 2024 cache-store.rs -o cache-store`
and `./cache-store > cache-out` in the scratch directory.

| Scratch file | SHA-256 |
|---|---|
| `probe.rs` | `01c681f7e8a2035fe723d61744cde796d7b30f06041216eb49066ede6a665bbd` |
| `out` | `543aa5fb9e7eb48864c648084babbdf8fa99193ecabcb61eecd18fa97702de5e` |
| `replay.py` | `d27e4cfbd68a4425b4b52efafdaa6f026c4899ec00fe60b0f67daa8971be901b` |
| `cache-store.rs` | `e2daa7312f517d85fcb09acc355d00290aa2baad0d22456e9fb01276caa0d372` |
| `cache-out` | `7ce7eaf9aba38ded1c7a7d80473d705d4a744b09f294e1c34fbce08a02f3ad09` |

### Scratch validation

Run from the plugins-home root with V set to
`~/.cache/p20c-1213/val/plan`. The copied 101-line TSV changes only SO121,
at line 65. Its SHA-256 is `41fa58337e6d9620a59f01695cf10983dc079dc4263fca3e702849d44f478708`.

| `tools/xtask/target/debug/xtask` arguments | Result |
|---|---|
| `joins docs --hash solidcraft SO121 V/joins` | `c98f762138c56f5a` |
| `joins docs` and `joins docs V/joins` | Both exit 0. SolidCraft missing operations 106→107, SO-05 uses 43→44 and SO-27 uses 12→13. These are the full report changes. |
| `seams V/joins ..` | 780 verified |
| `joins docs --gates solidcraft V/joins`, with the two reviews absent | Exit 1 names both missing review files. |
| Same command with two scratch review files | Exit 0, one SG1/SO-R1 row. Each file contained only `Verdict SO121: accept c98f762138c56f5a`. The fixture files were deleted. |

**Limits.** All session counts, mutations and null outcomes are model results.
The live native reference and guest, trusted runner events, actual B-rep cut
and ownership, exact file reads and delivered STL bytes are pending. The
cache test covers the pin's generic retention policy at supplied costs.
Producer custody and reset adoption need native observations under X69.
The two review verdict files were temporary validation inputs. Both actual
reviews are pending.

---

## Round 2 · 13 December 2026 UTC · P20b

**Proposal for review.** [SO121](solidcraft.tsv) has row hash `2cdbac1407f6e444`. The
[manifest](gates-solidcraft.tsv) assigns correctness to RB123 and recomputation to RB124.
This section supersedes round 1, including its class table, units, output paths and use of the
reuse count. [RB101](../RB101-so-review.md) and [RB102](../RB102-so-review.md) rejected
`ac269ec101c69216`. The installed study and gate are unchanged.

**Measured in a model.** All 208 fixed and 256 drawn sessions passed the reference. All 32
round-1 faults and 37 further faults failed the fixed suite and each of eight complete draw
blocks. The two generated designs alone missed three faults. Each draw therefore includes its
assigned fixed controls. No admission decision consults a mutant. All 213 pairs of levels on the
nine varying fixture axes occur. A passing result requires the same checks against a real
pinned host and reference plan. That run, the recorder and both reviews are outstanding.

**Source and hypothesis.** A user wraps an editable prism in round stock, drills the stock,
changes the prism and reopens the design. The proposed `command` reads the selection under
`document.read`, asks for the axis and uses `document.edit` to insert the `cad.feature` plan.
`Feature` and `PlanCx` are in [SDK §5.4](../../../sdk.md#54-vectoreffect-vectorgenerator-mesheffect-cadfeature).
The `tx.cad()?` operations `insert` and `set_parameters` are in
[document-api.md:2127–2131](../../../document-api.md#L2127). The precise guest primitive
binding is marked `missing:model.cylinder`. SDK lines 1440–1443 describe planning
operations such as `model.extrude` but specify no Cylinder operation. Native
`solid.cylinder` is the reference operation.
The runner drives the native edits, reads, history and file operations. No guest file or
network access. A null guest leaves Prism alone with no F2 or Stock at P(2).

### What the pin supplies

**Source.** All paths here start at `solidcraft@979804475607:crates/`. I read pinned
blobs with `git --no-lazy-fetch show` in `~/Projects/artCraft/work/main/solidcraft`.
Its observed HEAD was `41a5c04bbed2`. The seven SO seam records use `fbbba21c490a`.
The symbol check there does not certify these line numbers or host behavior.

| User action | Pinned route and observation |
|---|---|
| Define and change the source | `engine/src/cmd/features.rs:2978–3009` handles `center`, expressions, axis and base. `doc/src/document.rs:1535–1578,6214–6217,6338–6339` stores Box, Cylinder and flattened feature inputs. `doc/src/params.rs:532–565,1362–1421` maps named input slots by kind. Use the actual mappings, never assumed `d1` numbers. `engine/src/cmd/edit.rs:2029–2035,2086–2104` merges `set.length` into F1. The second route writes the length slot by name through `engine/src/cmd/parameters.rs:340–368` and `doc/src/params.rs:707–735`. Group changes use two *user* names at `cmd/parameters.rs:608–639`. |
| Build exact stock | `doc/src/eval.rs:32636–32654` builds both primitives. `doc/src/expr.rs:162–169,1410–1416` defines inches and dimensioned hypot. Nonliteral lengths use the design scale at `eval.rs:12493–12510`. An expression such as `hypot(d2/2,d3/2) + 0.5 mm` on X must use the actual width and height slots. A bare 0.5 in an inch design adds 12.7 mm. |
| Measure the adopted result | `engine/src/cmd/inspect.rs:291–312,364–376,1058–1114` reads world bodies, bbox and `model.faces`. Use `engine/src/schema/inspect.rs:536–545` and `kernel-solidcore/src/surface_kind.rs:22–29,343–356` for binary64 cylinder radius, line and analytic planes. Intersect the line with the two cap planes. The cylinder origin alone is insufficient. Use lineage to sign the direction. Parameter listings round at `doc/src/params.rs:874–879,927–938` and `doc/src/expr.rs:438–449`. |
| Establish the warm hit | `engine/src/schema/parameters.rs:615–618,654–657` makes `restored` a count. `doc/src/eval.rs:2420–2457,6111` holds the state and change stores and whole, reached, reads and relative keys. Trace F2's actual state substitution at `:10731–10747` or change adoption at `:10913–10927,10973–11020`. Follow the selected result all the way to the consumer. A prefetched recomputation, unrelated hit or a positive count alone earns no hit. |
| Bind the user's drill | `engine/src/cmd/features.rs:7104–7148,7319–7334,7417–7424,2259–2272` distinguishes numeric picks, simple holes and participant-first naming. `doc/src/document.rs:1761–1793,6232–6244` and `doc/src/points.rs:10–15,44–47` put the point in `position`, the name in `face_names[0]` and the scope in `participants`. Parse the actual maker and Top role with no suffix using `doc/src/persistent_name.rs:56–112` and `persistent_name/parser.rs:12–24,177–220`. |
| Rebuild the hole | Cap origins determine roles at `doc/src/lineage.rs:706–730`. Check the name input, unique match and returned body and face at `doc/src/name_lookup.rs:1563–1575,1607–1611,2143–2148,2619–2650`. Bind `with_named_face_points` and `hit.along` at `eval.rs:25644–25705,25764–25778`, then actual drill location and participants at `:17153–17168,17654–17687,24935–24948,31279–31323`. A cache hit can skip resolution at `:11010–11020`. Trace its producer. Use `inspect.classify_points` on each exact body at `engine/src/cmd/inspect.rs:1016–1055`, with world mm and at most 256 samples per call (`schema/inspect.rs:69–99`). |
| Restore a branch | `engine/src/cmd/edit.rs:81–116,396–426,483–521,631–660` selects the last step for the model part and restores by checkpoint id. Compare logical snapshots at `engine/src/lib.rs:949–978,1032–1050,6077–6084,6128–6131,6155–6158`. Capturing omits optional evaluated caches. Restore replaces both stacks and redo_watch without an added step. |
| Write and read the design | `engine/src/cmd/file.rs:69–77,154–169,3595,4483–4504` supports `file.save` as plain JSON and `doc.open`. `io/src/lib.rs:2838–2857,2870–2880` and `doc/src/document.rs:8454,8509–8514` supply the pinned reader and writer. Compare saved design projection at the same path, including host-assigned identity and metadata captured from the fixture. Verify semantic fields independently against P and R. Compare `Document.units`, user units and named input definitions separately at live adoption (`engine/src/cmd/browser.rs:1970–1995`, `document.rs:35–45,6882`, `params.rs:1362–1399`). |
| Export and inspect the bare stock | `engine/src/cmd/file.rs:245–250,4681–4741,5225–5241` takes `bodies` and chord. `io/src/lib.rs:2482–2506,1599–1629` welds per body then writes mm, skipping facets collapsed by f32, using a normal from the pre-cast cross product. The binary reader ignores normal fields and can tolerate wrong counts at `:2921–2942`. Test both independently on the file. |
| Import into a disposable session | `file.insert_mesh` adds a component and feature at `engine/src/cmd/file.rs:141–151,1266–1350,1479–1517,1572–1582`. `io/src/lib.rs:1053–1099` widens f32 and builds the source. `doc/src/eval.rs:33547–33569` shares the prepared body. `kernel-solidcore/src/meshbody.rs:179–228,236–250,289–304` welds exact coordinates with signed zero normalized and repairs winding. Compare the resulting `Body::triangle_mesh` after that repair. A corrupted adopted body can differ from a correct source. |

**Measured pin comparison.** The following are Git blob id prefixes, first at the row pin and
then at the seam pin. The last two include the placed-box seam and the adopted mesh reader.
Equal columns mean identical files. The source trace uses the first column throughout.

```text
doc/src/document.rs 11c994401fe2 079c6995d8aa
doc/src/eval.rs 4cfc1b84dd6e f6185a7884a0
doc/src/expr.rs cbef1abfa6c0 cbef1abfa6c0
doc/src/params.rs 9c9727a56e69 9c9727a56e69
doc/src/points.rs b80ce16bc72d b80ce16bc72d
doc/src/lineage.rs 01f1adf01956 9ee0cb7d440a
doc/src/name_lookup.rs 068b24790318 068b24790318
doc/src/persistent_name.rs c2276962bed2 c2276962bed2
doc/src/persistent_name/parser.rs 8af44f15f7c5 8af44f15f7c5
engine/src/cmd/features.rs 2a602db725ef 5fb6c9310251
engine/src/cmd/file.rs a3d435a50ac9 6d923fac9561
engine/src/cmd/parameters.rs 71f5ee847086 71f5ee847086
engine/src/cmd/edit.rs 872cfab770bf 2aa037f58882
engine/src/cmd/inspect.rs 53f33bf1a73d 53f33bf1a73d
engine/src/cmd/browser.rs aaed2a492e40 b419aab71f1c
engine/src/schema/features.rs d136aece747d d136aece747d
engine/src/schema/edit.rs bacaac5d0477 bacaac5d0477
engine/src/schema/inspect.rs 210525f1bc7e 210525f1bc7e
engine/src/schema/parameters.rs 8e0090389363 8e0090389363
engine/src/lib.rs 1e72249bf86b 2435d2fdc224
io/src/lib.rs 8b53331106cf 13484595071c
kernel-solidcore/src/surface_kind.rs 9da7ae7345eb 9da7ae7345eb
engine/src/cmd/component_properties.rs 868f8f451e44 868f8f451e44
kernel-solidcore/src/meshbody.rs 509cf8938396 509cf8938396
```

### Hard counterexample and custody

**Hypothesis.** A defect triggered *only* by an omitted target is dormant with the required
`targets: ["Stock"]`. Supplying the field cannot prove what happens when the caller leaves it
out. That route is uncredited. The check does catch a host that loses or ignores the supplied
scope. It compares the request, F3 participants, actual matched owner and index, drilling
scope, cut Stock and intact Prism separately. A correct string and an identical point do not
identify the body. On C1 both caps contain (0,0,6) mm, so even a correct final cut can conceal
a Box lookup. `BoxHit` fails only the owner check in the model. `DropTargets` and `CutBoth`
separate loss of scope from damage to Prism. The omission-only control produced the same
owner with the supplied target and a different owner on omission.

**Proposed X69 control.** Use [RN2](../RN2-runner-contract.md) and the destination rule in
X69. Verify the tested build, recorder, pinned readers and instrumentation together. Mediate
the only path from request to sink, including hits. Arm before the command. Retain typed
length-delimited bytes and recompute SHA-256 over each input and output with case, sink,
attempt, generation and producer edges. Compare the first actual delivery and every later
one, including after history commands. For a no-change command check the retained model
and stacks. At a cache hit bind the current request separately from the eligible producer
dependencies. A changed history label need not invalidate a geometric result.
`obs.first_delivery@1`, `obs.route_trace@1`, `obs.handoff@1` and `obs.native_state@1` bind
the adopted operand. `obs.file_fields@1` binds each closed artifact, the actual read and its
first use. Isolate untrusted code and reject alternative deliveries, missing traces and
unreviewed helpers. All of this is proposed runner work. The app has no command reporting
the entire trace.

### X71

**History.** The pin has only single-command, single-step Undo and Redo
(`engine/src/schema/edit.rs:105–142`). Issue each after F2, F3, every walked class including
w and E, the atomic group and each reopened edit. Compare every first state. Also branch
after Undo to a different value of the last class. Require the divergent edit to invalidate
Redo. Test both checkpoint Redo states and actually consume the restored history.
Checkpoint restore is a separate operation. Multi-step Undo and Redo, marker moves,
configuration changes and arbitrary reopen histories receive no credit.

**Measured coverage.** Each row of C5 is a fresh session. It covers nine independent columns
in 144 sessions. The first two are crossed with all 16 settings of the remaining columns.
There are 36 column pairs and 213 requested pairs of levels. The probe collected the set of
actual tuples (column, column, value, value) and asserted every required tuple was present.
For each tuple it injected a 1e−6 mm radius error only there and repeated with those sessions
removed. All 213 faults failed before removal and passed after removal. This last test concerns
the C5 projection in isolation.

| Column | Levels | How selected |
|---|---|---|
| k | X,Y,Z | full product |
| a | 0, 0.5, 2 mm | full product, including zero on X and Y |
| unit and live reopen unit | mm, in | b(9) |
| c | 0.005, 0.2 mm | b(10) |
| return | walk, reverse | b(4) |
| checkpoint Redo | empty, one | b(5) |
| cap search slots | bottom then top, top then bottom | b(6) |
| E edit | timeline, length model name | b(8) |
| last class | h,d,w,E | j modulo 4 in that order |

Here b(n) is the parity of the set bits of j AND n. The six binary masks are distinct and
nonzero. Each contains a bit outside the low two, so each takes both values for every last
class. Every pair of binary masks has rank two over GF(2). The four mode masks 4,5,6,8
have rank four. Each generated design and each of C1–C4 sees all 16 mode combinations.
Rotating the four walked classes in C5 gives each pair both relative orders, so baseline
and walked values for each pair occur as 00,01,10,11 across the prefixes. All twelve
unit × axis × last role combinations also occur among the 16 generated designs.

**Other pairs.** These are observations or stages of one fixed program, with all applicable
checks on every run. The following defines the extent of that claim.

| Axes | Coverage or checkable invariant |
|---|---|
| Each C5 column × any of the checks below | **Covered.** Every C5 row runs all of P. Test presence of the required events on that row even if a previous result matched. No file import is needed to run the main history. |
| Class × history operation, including checkpoint mode | **Enumerated.** All four classes get Undo and Redo inside each walk. F2 and F3 get their own cycles. The two group members change in one step. Every walk is inside the checkpoint interval. Each mode restores the recorded branch and consumes the prior step. Only w supplies the extra checkpoint Redo. Other checkpoint payload classes are uncredited. |
| Name route × cap order × hole geometry | **Enumerated at lookup.** On creation check participant-scoped naming. On cold regeneration and reopen check the actual name match and `hit.along`. At `name_lookup.rs:2632–2649` enumerate the same face ids, changing only the order of the two cap visits. Keep the other indices, names, geometry and original hit ids. One unique exact match makes the reference invariant to traversal. On reuse require the generating trace. Check wall, floor, opening and Prism on each drilled model. Physical kernel index permutations are unavailable and uncredited. An implementation that takes a fixed physical slot without a valid name edge also fails custody. |
| Name route × expression fields × unit × history | **Covered.** Every run saves and cold-opens after the two returns' respective histories. Read numeric F3 position separately from its name. Inspect real F1 slots, F2 expression dependencies, document and parameter units on the same branch. Numeric *replacement* of an expression is a negative control, never a second admissible representation. |
| Orientation × chord × file and native checks | **Covered.** Each session writes and imports the bare stock and observes the post-reopen drilled exports. On the same bare file and adopted body check winding and chord. Apply the drilled checks to every reopened state. The comparison uses the pinned reader's winding repair. A flipped adoption and a square prism with the correct bbox are independent negative controls. |
| Faults in separate outputs | **Factorised only at the comparator.** Freeze the observations first. The decision is the conjunction of individual predicates on those immutable bytes. Substituting disjoint fields cannot cancel an already false predicate whose operands stay fixed. Check by comparing that predicate's input digests. This says nothing about correlated production faults. |

The pair claim concerns the listed fixture levels and repeatable checks. No claim for a
drilled import, a missing target, all raw face layouts, all class orders, arbitrary adjacent
edits, three-axis faults, conditional errors in unsampled ranges, timing or a cache path that
cannot be forced. A gate failure still counts wherever observed.

### Replay from this section

**Reference.** Label classes 0=w, 1=d, 2=h and 3=E. User lengths are in the design unit.
Use binary64 and s=1 mm or 25.4 mm per unit. E and allowance a are always in mm.
Set L=(s·w+E,s·d,s·h). For axis k from 0=X,1=Y,2=Z, set p=(k+1) mod 3, q=(k+2) mod 3.
R gives r=hypot(Lp/2,Lq/2)+a, H=Lk, base −H/2 on k and zero elsewhere, axis +k.
The single class table is X→(d,w), Y→(h,d), Z→(w,h) in (cross,height) order.
This applies to group, reopen, witnesses **and** last-class selection. E changes the Box
length expression. It never names a user parameter or replaces w in that table.

**Generator.** After candidate freeze use a runner-private 64-bit word B, recorded with the
draws. This replay uses B=`0x5c0d121300000001`. For i=0 through 7 set x to
B + `0x9e3779b97f4a7c15` × (i+1) modulo 2⁶⁴. Block zero. Each next word uses unsigned
64-bit x, truncating each left shift. XOR x with x shifted left 13, then with the updated x
shifted right 7, then with the updated x shifted left 17. Return x. For grid [lo,hi] with
step g take k=next mod (1+round((hi−lo)/g)). Snap lo+k·g by rounding to the nearest
integer count of steps, then rounding the product with g to its grid decimals. Positive
ties round up. Equivalently select an integer grid tick and divide by 1000 or 10000.
No off-grid half tick is drawn.

1. Draw mm on axis i mod 3 and then inches on (i+1) mod 3 from that stream. Even i
   ends the mm walk on cross and the inch walk on height. Odd i reverses those roles.
2. Per design the first 11 words select baseline w,d,h, prime w, walked w,d,h, the
   last-class alternative, reopen cross and grouped cross,height. Use steps 0.001 mm in
   [2,40] mm or 0.0001 in in [0.08,1.5] in.
3. The next four select a in [0.1,2] mm, chord c in [0.005,0.2] mm, walked E and a
   spare E alternative each in [0.5,10] mm. All four steps are **0.001 mm**.
   Consume the spare even though no generated walk ends on E.
4. Remove the chosen last class from [0,1,2,3]. Using zero-based indexing, swap slot
   2 with next mod 3 then slot 1 with next mod 2. Append the chosen last class.
   Each pair consumes 34 words, including on rejection.
5. At baseline with only reopen cross replaced compute r and H. Set
   flip=floor((r/2−1)/s/g)·g and far=ceil((H+2r+1)/s/g)·g, snapped back to the
   design grid. These are **absolute height values**. When w is last use a second prime
   d′=d±2 mm or d±0.08 in, plus if s·d<20 mm and minus otherwise, snapped to the grid.
6. Generate both designs before testing either. Test in the order below. If either fails,
   consume the next pair from the same stream without resetting axes, last roles or seed.
   Block after 500 attempts. No outcome of the tested software or catalogue enters admission.

**Fixed values.** Columns after axis are [w,d,h], a, c, w prime, walk order, walked
[w,d,h,E], last alternative, reopen cross, group [cross,height], flip and far.

```text
C1 mm Z [6,8,12]       0   0.2   10  [0,1,2,3] [7,9,14,1.5]   2.5 10  [9,16]    2.201  25.807
C2 mm Z [6,8,12]       0.5 0.2   10  [0,2,1,3] [7,9,14,1.5]   5   5   [9,16]    1.608  23.434
C3 in X [1.5,.08,.5]   0.5 0.01  1.1 [1,3,0,2] [1,.35,.6,2]    .7  .3  [.4,1.4]  .1162   2.1619
C4 mm Y [2,40,30]      2   0.005 3   [2,0,3,1] [4,30,20,10]   25  39  [20,35]   9.762  84.052
```

For C5 start from C1 for each (axis,a,j) from the X71 table. Rotate [0,1,2,3] **right**
by (j+1) mod 4. Use alternative [11,11,17,2.5] indexed by the resulting last class.
Set unit and chord from the table. For inches multiply each baseline and walked user value,
w prime, any user alternative, reopen cross and both group values by 0.04 and round to four
decimals. This defines a second fixture. E, a, c and hole dimensions stay in mm.
Recompute witnesses and d′. Use mode j only. Draw i owns the 18 C5 controls with
j=i or i+8, one of each unit and chord per axis and allowance. Count these controls once.

**Procedure P for replay.** Start each mode with a fresh solidcore root, certification off,
no configurations. Set the user parameters with explicit units. Make an axis-aligned Box
centred at the origin, named Prism, with inputs w,d,h. Baseline B₀ is [w,d,h,0].
Every state below requires its actual first result. Keep all prior edits until explicitly reset.

1. Refuse missing axis and negative allowance −0.1 mm separately without mutation.
2. Insert the editable new body Stock using F1's named inputs for R. Undo to Prism alone
   and Redo to the saved post-insert state.
3. Export only Stock as binary STL at c. Reimport in mm without moving the origin into a
   disposable session and close it. The source retains two bodies.
4. Add a simple 1 mm diameter, 1 mm deep flat hole with explicit `targets: ["Stock"]`,
   numeric top-centre pick and direction −k. Undo to the bare cylinder and Redo.
5. Set w to prime, then reset. If w is last, also set d to d′, then reset. Require a real
   F2 reuse on each reset. Let T be the excursion just before the final reset.
6. For populated Redo set w to prime again and Undo. Checkpoint at B₀ with zero or one
   Redo as selected.
7. Set each walked value by class. After each edit Undo once and Redo once. Use
   `parameters.change` for user lengths. For E set F1's length to `w + <E> mm` by the
   mode route, or to `w` for E=0.
8. Undo the last once more, apply its alternative and require unchanged refusal of Redo.
9. Return nonbaseline classes individually in the original order or its reverse per mode.
10. Set both group values in one command, Undo, Redo, restore the checkpoint. Compare
    both logical stacks. Undo to T and Redo back to B₀. For populated Redo take the extra
    Redo to w prime then Undo to B₀. Otherwise require an unchanged Redo refusal.
11. Save plain JSON with no model cache or preview. Freeze and check the file.
12. Open that artifact alone in an empty profile, then set cross, height to flip and height
    to far. Undo and Redo after each edit. Compare the drilled export on the first reopened
    state and those nine deliveries.

**Admission in order.** Require initial pairwise length gaps ≥0.5 mm. Require walked w
different from prime, walked d different from d′ when used and both group members changed.
Include the alternative versus the walked endpoint in the minimum gap. Require 2H>r+1
initially, 2H<r−1 at flip and H(far)−H(cross)>2r(cross)+0.5, all in mm. For both
checkpoint states and both return orders require H in [1.5,130] mm and r≤60 mm throughout.
Cap search and E route do not change R. For each directed edit edge in steps 5–10 and 12,
including successful length Undo, Redo, restore and the extra stack probes, require
max(|Δr|,|ΔH|)>0.02 mm. Apply the same strict test to the alternative versus walked gap.
Exclude captures, refused Redos, saves, exports and first reopen from the gap test. Their
expected shape is unchanged. Insert/remove operations at 2 and 4 change the feature set.
The smallest gap was 0.041517053308 mm in C1–C4, 0.178509966765 mm in C5 and
0.112394283962 mm in the generated pairs.

**Measured admitted values.** Same columns as C1–C4 without the case id. The line before
each draw gives spare E in mm and the two swap indices for mm, then for inches. d′ is
printed even when unused. The last column is the minimum admitted gap in mm. The eight
attempt counts were 1,1,2,1,1,3,1,4. A second scratch implementation using integer
grid ticks reproduced all eight seeds, attempts, both sets of swaps and spare values,
16 designs and their printed gaps. Its source `~/.cache/p20b-1213/replay.py` has SHA-256
`ef6f0a7d65d280b6bc90c0aa199012463e006233922943d858909237fe122449`.

```text
discarded E alternatives and swaps 6.807 [1, 0] 9.481 [1, 1]
draw 0 0xfa448bcc7f4a7c16 tries 1
Mm X [39.861, 34.972, 29.851] 0.105 0.016 35.134 [3, 0, 2, 1] [25.971, 8.056, 5.221, 5.446] 25.11 36.994 [37.672, 9.679] 10.936 88.607 d'=32.972 min=0.778029568
In Y [1.062, 0.397, 0.7743] 0.954 0.053 0.5097 [0, 3, 2, 1] [1.4095, 0.8351, 0.639, 6.956] 0.1267 0.6506 [0.2503, 0.1715] 0.2907 1.757 d'=0.477 min=0.664709093
discarded E alternatives and swaps 5.624 [1, 1] 7.707 [0, 0]
draw 1 0x987c0585fe94f82b tries 1
Mm Y [28.323, 36.989, 33.034] 0.336 0.011 20.397 [0, 3, 2, 1] [3.582, 11.003, 7.0, 7.229] 17.058 27.293 [25.582, 32.309] 9.001 77.995 d'=34.989 min=0.765212376
In Z [1.4213, 1.0005, 1.3407] 1.755 0.191 1.3975 [2, 3, 1, 0] [1.1818, 1.4992, 1.4965, 2.034] 0.4559 0.4977 [1.1948, 1.1204] 0.2745 2.6358 d'=0.9205 min=0.246470066
discarded E alternatives and swaps 1.749 [0, 0] 5.024 [0, 1]
draw 2 0x36b37f3f7ddf7440 tries 2
Mm Z [34.013, 14.274, 12.519] 1.025 0.112 15.381 [2, 3, 1, 0] [11.239, 9.813, 12.23, 8.905] 22.634 39.556 [22.355, 36.349] 10.025 57.622 d'=16.274 min=0.289000000
In X [1.1412, 0.6317, 0.4311] 0.71 0.07 0.9812 [3, 2, 1, 0] [0.2326, 0.6661, 0.9605, 7.794] 1.1945 0.87 [1.1292, 0.8519] 0.2173 2.2075 d'=0.7117 min=0.244549640
discarded E alternatives and swaps 1.681 [1, 1] 3.485 [0, 1]
draw 3 0xd4eaf8f8fd29f055 tries 1
Mm X [12.196, 17.827, 38.493] 1.291 0.113 3.803 [1, 3, 2, 0] [31.799, 16.502, 39.338, 7.776] 15.845 15.276 [31.279, 22.807] 9.998 57.192 d'=19.827 min=0.264921483
In Y [0.9647, 1.0972, 0.2199] 0.513 0.11 1.1974 [3, 1, 0, 2] [0.9907, 1.0592, 0.6289, 2.245] 0.897 1.1982 [0.7462, 0.8847] 0.3553 2.7153 d'=1.0172 min=0.243306867
discarded E alternatives and swaps 6.018 [0, 0] 7.561 [0, 0]
draw 4 0x732272b27c746c6a tries 1
Mm Y [36.29, 35.342, 14.385] 1.381 0.165 32.321 [1, 3, 0, 2] [12.754, 20.739, 14.711, 2.526] 6.202 34.473 [12.87, 19.16] 12.203 89.158 d'=33.342 min=0.112394284
In Z [0.8964, 0.3485, 0.7963] 0.241 0.008 0.6114 [1, 3, 0, 2] [1.1753, 0.3979, 0.3385, 0.867] 0.1543 0.1612 [1.3575, 0.8859] 0.0613 1.2387 d'=0.4285 min=0.184954287
discarded E alternatives and swaps 4.275 [0, 1] 2.422 [0, 0]
draw 5 0x1159ec6bfbbee87f tries 3
Mm Z [6.877, 12.849, 15.703] 0.596 0.178 24.566 [3, 1, 0, 2] [20.564, 35.022, 14.413, 3.308] 27.123 33.923 [10.987, 22.725] 8.366 54.17 d'=14.849 min=0.885538213
In X [1.0288, 0.7705, 1.2374] 1.599 0.159 0.5834 [2, 3, 0, 1] [0.4359, 0.2286, 0.1943, 2.624] 0.8647 0.8541 [0.6342, 0.0927] 0.3679 2.6977 d'=0.8505 min=0.582485658
discarded E alternatives and swaps 3.845 [0, 1] 2.847 [0, 1]
draw 6 0xaf9166257b096494 tries 1
Mm X [18.975, 23.465, 36.442] 0.28 0.108 27.725 [3, 2, 0, 1] [29.804, 36.322, 39.392, 4.275] 20.558 3.727 [11.207, 3.8] 8.298 57.168 d'=21.465 min=0.708726998
In Y [0.2116, 1.477, 0.9101] 1.409 0.032 1.228 [3, 2, 0, 1] [0.4494, 0.8926, 1.258, 6.644] 1.0824 0.2201 [0.7196, 0.1878] 0.0646 1.9327 d'=1.397 min=1.024046649
discarded E alternatives and swaps 6.247 [0, 0] 9.887 [1, 0]
draw 7 0x4dc8dfdefa53e0a9 tries 4
Mm Y [13.011, 37.313, 5.803] 0.901 0.142 24.223 [2, 3, 0, 1] [7.416, 21.427, 36.525, 1.343] 13.681 20.336 [5.716, 29.889] 5.486 64.258 d'=35.313 min=0.235531794
In Z [1.1551, 0.6442, 0.7514] 1.266 0.152 0.7628 [3, 1, 2, 0] [0.4215, 1.1664, 0.4615, 8.317] 0.801 0.7887 [0.822, 0.9197] 0.2401 1.9089 d'=0.7242 min=0.517619028
```

### Probe results and limits

**Measured.** `~/.cache/p20b-1213/probe.rs` is a dependency-free Rust model adapted
from the round-1 copy. Run in that directory with `TMPDIR="$PWD/tmp" rustc --edition 2024 -C opt-level=2 -C codegen-units=2 probe.rs -o probe`
and `./probe > out`. The SHA-256 values are
`9a3082d788761b5bf7d574a9226a4036d5dcb8e87681fb499e57456444b58780` for
`probe.rs` and `febfcaff3b96af6be167d243155ac818dced37a923bf66e7f0946bd8ffcee4cf` for
`out`. No build or cargo command ran in an app checkout.

**Model boundaries.** The probe stores a typed document, formula tree, two document
stacks, a checkpoint and a result map. The reference computes F2 from three named inputs.
R uses the user lengths plus E independently. The probe uses a numeric slot map and
compares the frozen expression tree, so even a loader that replaces baked numbers by
the right dynamic result fails. It models effective unit adoption separately from scale.
Cache hits, names and scope are typed observations. The probe does not implement
SolidCraft's cache, authorization, recorder, JSON parser or B-rep engine.

The bare mesh model uses the smallest n≥3 with r·(1−cos(π/n))≤c. It fans the caps,
casts vertices and normals to f32 and checks directed edges, normals, bbox, vertices,
centroids and edge midpoints. Reimport mutations act on the adopted mesh *after*
normalization. It checks signed volume, edge direction and geometry there. The real row
also requires the pinned binary writer and oriented triangle comparison. For the drill,
the model checks analytic radius and depth and a radial material function. Radii 0 and
0.49 mm must be empty at depths 0.01 and 0.99 mm, 0.51 mm must be solid, and all
three must be solid at 1.01 mm. Axial symmetry lets this model evaluate each radius
once. The real body needs both signs of both cross axes. The model uses f32 rim and
first-hit levels as a section of the drilled export. Actual disk bytes, ray intersection,
ring vertices, mesher precision and native point classification still need a live check.

**Measured discriminators.**

- The 464 fresh sessions issued 19,024 modeled transitions from the first prime onward,
  counting capture, refusal and reopen entries. C1–C4 and both generated designs of each
  draw independently changed the top face's area rank at flip and put the old pick nearest
  the side at far, 20/20 for each. On C2 the saved point is (0,0,6) mm. At h=1.608 mm
  the cap at 0.804 mm becomes approximately 0.804000020027 mm in f32. A strict upper
  bound would reject the correct mesh. Use ±0.0001 mm at *both* axial limits. For the
  drilled file require the top rim, floor ring and first on-axis hit at the floor, including
  shared-edge hits. Do not apply convex outward-from-centroid tests to the inner wall.
- At C4's first walk R=12.0498756211208899 mm. Adding 1.01e−9 mm gives
  12.0498756221308891 mm. A report rounded to 12 significant digits gives
  12.0498756221000001 mm, inside the 1e−9 mm band. The analytic value fails.
  Across 15,120 signed threshold sets on fixed states, ±0.99e−9 mm passed and
  ±1.01e−9 mm failed. f32 values at the rim and floor with ±0.9 and ±1.1 times
  their tolerance stayed on the intended sides. Both half-ulp f32 controls passed
  (1+2⁻²⁴ to 1 and 1+3·2⁻²⁴ to 1+2⁻²²).
- The walk-order return and reverse-order return expose different faults. A cache
  consulting a single-class reset fallback keyed by edited name and new value after
  a full-key miss can hit a primed reset on the walk-order return. Reverse reaches
  complete walk prefixes instead. A cache that first reuses the outgoing result for
  the *previous* input on single-class resets collides at a prefix during reverse.
  The alternate last value keeps the walk-order return away from that collision.
  Each restricted mutant failed 104 of 208 fixed sessions, on opposite halves.
  The older broader `ParamKey` can now also fail at group edits. It is retained
  separately. No inference rests on it being exclusive to one order.

**Fault counts and ablation.** Each line below gives failed fixed sessions out of 208,
failed generated pairs out of eight (`held`), failed pairs with their C5 controls
(`combined`), observed first-failure labels, removal and number of remaining failures
after that removal. A dash means no targeted removal was run. `ZeroXY`, `ZeroYInch`
and `CoarseY` demonstrate why the fixed levels are compulsory. The first 15 guest
entries and first 17 host entries from `KeyOmitsD` through `CheckpointStale` are the
round-1 catalogue. The extended catalogue includes the three-way stress case
`ZeroYInch` without claiming general three-way coverage.

```text
Baked                fixed=208 held=8 combined=8 {"prime"} - 0
Inscribed            fixed=208 held=8 combined=8 {"shape"} - 0
OneDim               fixed=208 held=8 combined=8 {"shape"} - 0
AlwaysZ              fixed=128 held=8 combined=8 {"shape"} - 0
HeightSwap           fixed=208 held=8 combined=8 {"shape"} - 0
UserParams           fixed=208 held=8 combined=8 {"walk"} - 0
BareAllowance        fixed=208 held=8 combined=8 {"frozen expressions", "shape"} - 0
NoAllowance          fixed=144 held=8 combined=8 {"shape"} - 0
Nudge                fixed=208 held=8 combined=8 {"shape"} - 0
Dumb                 fixed=208 held=8 combined=8 {"face", "saved name"} - 0
Join                 fixed=208 held=8 combined=8 {"shape"} - 0
AtStart              fixed=208 held=8 combined=8 {"insert"} - 0
BaseZero             fixed=208 held=8 combined=8 {"shape"} - 0
AcceptNegative       fixed=208 held=8 combined=8 {"refuse"} - 0
DefaultAxis          fixed=208 held=8 combined=8 {"refuse"} - 0
ZeroXY               fixed= 32 held=0 combined=8 {"contact"} subset 0
KeyOmitsD            fixed=208 held=8 combined=8 {"prime", "walk"} - 0
TextualDeps          fixed=208 held=8 combined=8 {"prime"} - 0
RevKey               fixed=208 held=8 combined=8 {"no F2 hit"} - 0
ParamKey             fixed=136 held=8 combined=8 {"group", "return"} - 0
UndoSplit            fixed=208 held=8 combined=8 {"insert"} - 0
RedoKept             fixed=208 held=8 combined=8 {"redo allowed"} - 0
SaveBakes            fixed=208 held=8 combined=8 {"reopened edit"} - 0
IndexFace            fixed=208 held=8 combined=8 {"face", "saved name"} - 0
NearestPick          fixed=208 held=8 combined=8 {"face"} - 0
IndexNameStable      fixed=208 held=8 combined=8 {"saved name"} - 0
StlInch              fixed= 88 held=8 combined=8 {"writer chord"} - 0
StlCapsInward        fixed=208 held=8 combined=8 {"writer winding"} - 0
StlCoarse            fixed=208 held=8 combined=8 {"writer chord"} - 0
StlZeroNormals       fixed=208 held=8 combined=8 {"writer winding"} - 0
RedoStale            fixed=208 held=8 combined=8 {"shape"} - 0
GroupSplit           fixed=208 held=8 combined=8 {"group undo"} - 0
CheckpointStale      fixed=208 held=8 combined=8 {"restore"} - 0
PriorReset           fixed=104 held=8 combined=8 {"return"} subset 0
PriorOnly            fixed=208 held=8 combined=8 {"prime", "walk"} - 0
NoAdoption           fixed=208 held=8 combined=8 {"no F2 hit"} Hit 0
LastCap              fixed=104 held=8 combined=8 {"face"} subset 0
LargestLast          fixed=104 held=8 combined=8 {"face"} subset 0
MaxZLast             fixed= 64 held=8 combined=8 {"face"} subset 0
SkipName             fixed=208 held=8 combined=8 {"name bypass"} Name 0
DropTargets          fixed=208 held=8 combined=8 {"scope"} Scope 0
BoxHit               fixed=208 held=8 combined=8 {"wrong owner"} Owner 0
CutBoth              fixed=208 held=8 combined=8 {"prism cut"} Prism 0
Shallow              fixed=208 held=8 combined=8 {"wall"} Section 0
Narrow               fixed=208 held=8 combined=8 {"wall"} Section 0
Deep                 fixed=208 held=8 combined=8 {"wall"} Section 0
Filled               fixed=208 held=8 combined=8 {"class"} Section 0
ReadDefault          fixed= 88 held=8 combined=8 {"live unit"} Unit 0
SaveNumbersRelink    fixed=208 held=8 combined=8 {"frozen expressions"} Fields 0
ChangeNames          fixed=208 held=8 combined=8 {"input slots"} Map 0
ImportReverse        fixed=208 held=8 combined=8 {"import winding"} ImportOrientation 0
ImportCoarse         fixed=208 held=8 combined=8 {"import chord"} ImportGeometry 0
GeometryOnly         fixed=208 held=8 combined=8 {"history"} History 0
PushRestore          fixed=208 held=8 combined=8 {"history"} History 0
LoseRedo             fixed=104 held=8 combined=8 {"history"} subset 0
RadiusEdge           fixed=208 held=8 combined=8 {"shape"} - 0
WrongModelEdit       fixed=104 held=8 combined=8 {"walk"} subset 0
StaleWUndo           fixed=208 held=8 combined=8 {"undo"} WUndo 0
StaleERedo           fixed=208 held=8 combined=8 {"redo"} ERedo 0
BadBottom            fixed=208 held=8 combined=8 {"floor"} FloorRay 0
DropOpening          fixed=208 held=8 combined=8 {"opening"} OpenRay 0
SwappedOnly          fixed=104 held=8 combined=8 {"face"} subset 0
ZeroYInch            fixed=  8 held=0 combined=8 {"zero Y in"} subset 0
CoarseY              fixed= 40 held=0 combined=8 {"import chord"} subset 0
UndoAfterOpen        fixed=208 held=8 combined=8 {"reopened undo"} OpenUndo 0
ReturnFallback       fixed=104 held=8 combined=8 {"return"} subset 0
DamageUndo           fixed=208 held=8 combined=8 {"history"} History 0
LoadParamUnit        fixed= 88 held=8 combined=8 {"live unit"} Unit 0
LoadInputUnit        fixed= 88 held=8 combined=8 {"live unit"} Unit 0
```

**How to reproduce the removals.** Apply one mutation at a time and leave all other host
and guest behavior at reference. The 35 targeted removals let the indicated mutants pass
all retained runs in the model.

| Removal | Mutations and removed evidence |
|---|---|
| `subset` on zero or chord | Refuse a=0 on X/Y, refuse only inch Y at zero, or coarsen only Y at 0.005 mm. Remove the corresponding triggering inputs for each. |
| `subset` on lookup | Select the last cap, largest planar face with last tie, maximal +Z cap normal with last tie, or last cap only on the top-first traversal. Remove top-first. X and Y tie against +Z. The model isolates the cap choice. A missing actual name edge is tested separately. |
| `subset` on returns, checkpoint, expression route | Omit reverse for `PriorReset`, walk order for `ReturnFallback`, populated Redo for `LoseRedo`, or the model-name edit for `WrongModelEdit`. The last host drops E only on that path. |
| `Hit`, `Name`, `Scope`, `Owner`, `Prism` | Remove the consumed F2 hit check for recomputation, actual name read for a top shortcut, participants for an empty scope, face owner for the coplanar Box substitution, or intact-Prism check for a second cut. |
| `Section`, `OpenRay`, `FloorRay` | Remove analytic and class checks for depth 0.5 or 1.25 mm, radius 0.25 mm or a 0.1 mm plug with correct file observations. Independently remove the shallow or deep side of the file first-hit bound for a filled export or a floor 0.001 mm too deep. |
| `Fields`, `Map`, `Unit` | Ignore the frozen dependency tree for numeric save plus dynamic relink, input mapping for exchanged slots, or live unit read for display, user or named-input units reset to mm despite correct physical scale. |
| `ImportOrientation`, `ImportGeometry` | Drop the adopted orientation checks for reversed winding or geometry checks for a four-sided prism of the same axial and radial extent. The written mesh stays correct. |
| `History` | Omit restored stack comparison and the post-restore branch probes together. Geometry-only restore, pushing an extra entry and permuting older Undo entries all escape. The last fault also survives looking only at the next step. |
| `WUndo`, `ERedo`, `OpenUndo` | Skip the first comparison on the indicated w Undo, E Redo or reopened Undo. The stale delivery is transient. |

**Probability and stop rule.** For each of these deterministic faults some mandatory fixed
session fails for any held seed. Its probability of passing the entire eight-draw gate is
therefore 0, below 0.05. This is a finite witness argument. Eight successes of the reference
or eight observed failures of a mutant alone would not establish that bound for arbitrary
new faults. The same argument applies to a reproducible wrong output whenever any one
listed C5 pair occurs. The rule covers the enumerated levels and the specified comparisons.
It cannot bound rare numerical bands, untested conditions, coincident failures that hide
their observations or arbitrary stochastic behavior. Under amended X70 the catalogue is
a fixed negative control, never an admission filter.

**Checklist.** X66 and X67(1–8,12) are implemented as a numeric oracle, explicit changing
edges, restored first results, branch and return tests, recorded values and eight draws on
one evaluated model. Fixed levels and the C5 array implement the relevant parts of
(9–11,13–15). There is no image channel, raster band, tile, padding, viewport or compositor
in this claim. X67(16–18) applies to both frozen artifacts, actual native operands, the
pinned writer and its rounding. The STL operations are file checks, with no separate claim
of a warm meshing cache. These distinctions follow [MX1](../MX1-finding-classes.md)
and [MX3](../MX3-x67-checklist.md). Neither model nor source audit establishes delivery.

### Scratch validation

**Measured on 13 December 2026 UTC.** In the plugins-home root I ran
`tools/xtask/target/debug/xtask` against a copy of `plan/joins` and `plan/gates`
under `~/.cache/p20b-1213/val/plan`. Only row 65 (SO121) differs from the installed
101-line, 12-column study. SHA-256 of the candidate TSV is
`5d644393e5c5501a29b60ecfaa108388f4cdca70da39f1d02d20c2a2a8a1d3a7`.

| Arguments, with V denoting that scratch plan directory | Result |
|---|---|
| `joins docs --hash solidcraft SO121 V/joins` | `2cdbac1407f6e444` |
| `joins docs` and `joins docs V/joins` | Both exit 0. SolidCraft missing operations 106→107 for `missing:model.cylinder`, SO-05 43→44 and SO-27 12→13. No other report differences. |
| `seams V/joins ..` | 780 verified at the seam register pins. |
| `joins docs --gates solidcraft V/joins` | Exit 1 with both named reviews missing. |
| Same command with two scratch verdict files | Exit 0, SG1/SO-R1 one row. Both files contained only `Verdict SO121: accept 2cdbac1407f6e444` and were deleted. |

The manifest names `RB123-so-review.md=correctness,RB124-so-review.md=recomputation`.
The temporary verdicts only tested validator behavior. No actual acceptance is claimed.

---

## Round 1 · archived, rejected by RB101 and RB102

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
