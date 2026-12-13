# P12 · MaterialCraft MN112 converted under X66 and X67

## Round 5 · 13 December 2026, 22:27–22:40 UTC

**P12e · design and measured Rust model.** Answer: **yes**. [MN112](materialcraft.tsv#L40) no longer has the s132 draw band, and walk and third values (s133–s134) now inherit only ranges. Nineteen fixed rounding witnesses replace the band, so admission and the draw domain read only legality and the reference (amended X70(7)). Both [gate lines](gates-materialcraft.tsv) bind the new hash **`c8b61a3775d459bf`** and name [RB185](../RB185-mc-review.md) (correctness) and [RB186](../RB186-mc-review.md) (recomputation). The reference passes eight new unconditioned draws. All 34 catalogue entries still fail. The 54 per-input rounding guests fail on the fixed witnesses alone. **No live pass.** Everything RB91 and RB92 accepted is unchanged except the changes listed below. Rounds 1–4 are kept below as history.

### What changed in the row

Only acceptance and evidence on line 40 differ from the installed study. Seven phrases changed:

1. s132: "each of g, h, o, q, wA and wB at least 0.0005 from every multiple of 0.005 and not exact in binary16" is replaced by "No draw is conditioned on a value's distance from a grid or on binary16 exactness."
2. s133 and s134: "by their base rules" becomes "in their base ranges", so walk and third values inherit only the range.
3. s151: "the stated input, order, …" becomes "the stated range, separation, order, …". Redraws can no longer refer to the band.
4. After the fixed G2 base control: the nineteen fixed rounding witnesses (below).
5. Catalogue sentence: adds "per-input rounding of g, h, o, q, wA and wB" to what fixed plates alone must reject.
6. Null: adds "Rounding any one of g, h, o, q, wA or wB to binary16 or to the 0.005 or 0.01 grid misses the fixed rounding witness of its binade by more than 2e-5."
7. Evidence: a round 5 entry.

Kept unchanged: s83 (fixed resolution case), s141 with its class-7 tail (admission by reference transitions, class b per [AX2](../AX2-admission-confirm.md#L41)), the fixed G2 base control, cases 1–12, custody, the eight-draw walk, X69 and RN2 clauses. [AX4](../AX4-escape-confirm.md) refuted the claimed Switch snap escape (no snap at `nodes/src/ops.rs:369-387`, plugins-materialcraft `66008fcf601f`). It measured that such a guest would pass eight draws without the band with probability about 4.7e-3. The guest is not in the catalogue, because the pinned Switch has no snap. The rounding guests the band targeted are now killed by fixed witnesses regardless of the draw.

### Fixed rounding witnesses (class a)

**Construction.** Use graph G2 at the base state with genC disconnected and the generator constants of the fixed base control: aA,bA,pA = 4.558253, 5.277321, 0.38902676 and aB,bB,pB = 4.921747, 2.411462, 0.29293618. The carriers are g 0.5, o 0.5, h 0.5, q 0.75, wA 1 and wB 0.25. The g witnesses use o 1. The o witnesses use g 0. The h witnesses use q 0.25. The wB witnesses use wA 0.25 and wB 1. Every carrier is exact on the 0.005 and 0.01 grids and in binary16, so rounding a carrier changes nothing (measured maximum change 0 over all 19 states, 5 other inputs, 3 rules and 3 modes). Each witness sets one input to one value. There is one value for each binary16 binade [2^e, 2^(e+1)) that the input's draw range meets. The value is the decimal k/10000 nearest the middle of that intersection that lies 0.0015 to 0.0035 above a multiple of 0.005 and 0.45 to 0.49 binary16 ulp above a binary16 value. Use the nearest f32.

**Margins.** A rounding guest replaces one input by its rounding. Rules are the 0.005 grid, the 0.01 grid and binary16. Modes are nearest (ties to even), floor and ceiling. The gap is max(|ΔN|, |ΔD|) against the f64 reference over the full square. Each figure is the minimum over the three modes and over preview 64 px and bake 128 px. Credit needs more than 2e-5.

| Input | Binade | Witness | f32 bits | Above 0.005 multiple | Binary16 ulp fraction | 0.005 grid | 0.01 grid | Binary16 |
|---|---|---|---|---|---|---|---|---|
| g | [0.03125, 0.0625) | 0.0522 | `3d55cfab` | 0.002200 | 0.4896 | 1.7600e-3 | 1.7600e-3 | 1.1954e-5 |
| g | [0.0625, 0.125) | 0.1033 | `3dd38ef3` | 0.003300 | 0.4672 | 1.3600e-3 | 2.6400e-3 | 2.2811e-5 |
| g | [0.125, 0.25) | 0.1878 | `3e404ea5` | 0.002800 | 0.4576 | 1.7600e-3 | 1.7600e-3 | 4.4692e-5 |
| g | [0.25, 0.5) | 0.3778 | `3ec16f00` | 0.002800 | 0.4688 | 1.7600e-3 | 1.7600e-3 | 9.1553e-5 |
| g | [0.5, 1) | 0.7268 | `3f3a0f91` | 0.001800 | 0.4865 | 1.4400e-3 | 2.5600e-3 | 1.9002e-4 |
| h | [0.25, 0.5) | 0.453 | `3ee7ef9e` | 0.003000 | 0.4880 | 1.5000e-3 | 2.2500e-3 | 8.9362e-5 |
| h | [0.5, 1) | 0.5515 | `3f0d2f1b` | 0.001500 | 0.4720 | 1.1250e-3 | 1.1250e-3 | 1.7287e-4 |
| o | [0.125, 0.25) | 0.2265 | `3e67ef9e` | 0.001500 | 0.4880 | 1.1999e-3 | 2.7998e-3 | 4.7656e-5 |
| o | [0.25, 0.5) | 0.3778 | `3ec16f00` | 0.002800 | 0.4688 | 1.7599e-3 | 1.7599e-3 | 9.1546e-5 |
| o | [0.5, 1) | 0.6516 | `3f26cf42` | 0.001600 | 0.4768 | 1.2799e-3 | 1.2799e-3 | 1.8624e-4 |
| q | [0.5, 1) | 0.6765 | `3f2d2f1b` | 0.001500 | 0.4720 | 1.5000e-3 | 3.5000e-3 | 2.3049e-4 |
| wA | [0.0625, 0.125) | 0.1127 | `3de6cf42` | 0.002700 | 0.4768 | 8.6868e-3 | 1.0339e-2 | 1.1062e-4 |
| wA | [0.125, 0.25) | 0.1878 | `3e404ea5` | 0.002800 | 0.4576 | 5.7104e-3 | 5.7104e-3 | 1.4575e-4 |
| wA | [0.25, 0.5) | 0.3778 | `3ec16f00` | 0.002800 | 0.4688 | 2.7812e-3 | 2.7812e-3 | 1.4521e-4 |
| wA | [0.5, 1) | 0.6975 | `3f328f5c` | 0.002500 | 0.4800 | 1.3887e-3 | 1.3887e-3 | 1.3056e-4 |
| wB | [0.0625, 0.125) | 0.1127 | `3de6cf42` | 0.002700 | 0.4768 | 8.6868e-3 | 1.0339e-2 | 1.1062e-4 |
| wB | [0.125, 0.25) | 0.1878 | `3e404ea5` | 0.002800 | 0.4576 | 5.7104e-3 | 5.7104e-3 | 1.4575e-4 |
| wB | [0.25, 0.5) | 0.3778 | `3ec16f00` | 0.002800 | 0.4688 | 2.7812e-3 | 2.7812e-3 | 1.4521e-4 |
| wB | [0.5, 1) | 0.6975 | `3f328f5c` | 0.002500 | 0.4800 | 1.3887e-3 | 1.3887e-3 | 1.3056e-4 |

The smallest credited gap is **2.281070e-5**, for g 0.1033 under binary16. **One cell is uncredited.** Binary16 rounding of g in [0.05, 0.0625) moves N by at most 1.1954e-5 here. A binary16 ulp is 2^-15 there and the largest gain of g on N is wA/(wA+wB) = 0.8. No legal carrier lifts it above 2e-5. Rounding confined to an interval that holds no witness is also uncredited, as the row says.

**Hard counterexample.** A guest that rounds only q to binary16 and only when q is in [0.5, 1) fails on every draw, because the q witness runs in every gate execution independent of the draw. q 0.6765 (`3f2d2f1b`) rounds to 0.67626953125. In reserved cell 0, N = −0.5 and h = 0.5, so D moves by |Δq|·|N − h| = 2.304912e-4. That is 11.5 times the 2e-5 credit threshold. The existing fixed G2 base control also kills it (q 0.6139212, gap 1.521425e-4). The whole q draw range [0.55, 0.8] lies in that binade, so this condition never hides the fault from the witness.

**Unconditioned guests.** All **54 of 54** per-input guests (6 inputs × 3 rules × 3 modes) fail on the fixed witnesses alone. The draws alone would not be enough: on the eight new draws the smallest unconditioned gaps were 9.1068e-7 (h, binary16), 1.6807e-6 (wB, binary16), 5.6256e-6 (g, binary16) and 1.0434e-5 (o, binary16). Every grid guest exceeded 2e-5 on every draw. Those gaps use the base, walk and used third value of each draw on both sinks.

### Ablation (the falsifiable test)

For each witness and rule I took the nearest-even guest conditioned on that witness's binade and removed only that witness. I then checked every remaining fixed check that can see the input: the other 18 witnesses, the fixed G2 base control and, for weights, the case 9 weight set with |Y − X| = 2 (which contains cases 2, 3, 6 and 7). Finally I searched for an admitted draw on which the guest is the identity.

- **An admitted pass exists for all 57.** For 54 the draw has no used value in that binade (draws 1, 2, 3, 4, 7 or 8 per line in `p12e.txt`). The other three are q. Draw 1 with its two used q values snapped to the rule (0.605/0.775, 0.6/0.78 and binary16 0.60253906/0.77734375) still satisfies every range and separation rule. It passes the full s83/s141 admission and gives guest gap 0.
- **25 credited witnesses are necessary:** with the witness removed, nothing else fixed rejects the guest. These are g at [0.03125, 0.0625) on both grids, g at [0.0625, 0.125), [0.25, 0.5) and [0.5, 1) for all rules, g [0.125, 0.25) binary16, o at [0.125, 0.25) and [0.5, 1) for all rules, h [0.25, 0.5) for all rules, and wA and wB binary16 at [0.0625, 0.125) and [0.125, 0.25). The g [0.03125, 0.0625) binary16 cell is also necessary but uncredited (above).
- **31 are redundant:** another fixed check also kills the guest. Case 9 already rejects every weight grid guest and the weight binary16 guests at [0.25, 1), through the pairs i/64 and (0.3, 0.7). The fixed base control kills q (all rules), o [0.25, 0.5), g [0.125, 0.25) grids, h [0.5, 1) grids, wA [0.5, 1) and wB [0.25, 0.5). For h [0.5, 1) binary16 the base control moves D by only 1.0908e-5. That is inside the 1e-5 to 2e-5 band, so this witness is the only credited kill for that cell.

So the brief's falsifiable test holds for 25 credited witnesses and fails for 31 rule cells, which are redundant rather than escaping. I kept all nineteen. The rule "one witness per binade per input" is closed and checkable. It does not depend on the base control, which was copied from a round 4 draw. Dropping witnesses would make credit depend on which fixed values happen to sit where.

### Admission without the band

The draw generator is unchanged from round 4 except for removing the band. It is SplitMix64 (state += 0x9e3779b97f4a7c15, then the standard mix). unit = (next >> 11) / 2^53, and range(lo, hi) = f32(lo + (hi − lo)·unit). The draw order is aA, bA, pA, pA', pA'', g×3, o×3, wA×3, wB, aB, bB, pB, aC, bC, pC, h, q×3, then a Fisher–Yates shuffle of the eight classes using next mod (i+1) for i = 7 down to 1. Check the range and separation rules in the row, then the last-class rule. Then admit by s83/s141 (`admit` in `probe/src/main.rs`): lit-row phase steps, 1,024 transitions per sink, class-7 resample gaps both ways, endpoint cells, executed path steps and third-value gaps, all above 2e-5. The search for draw i (0-based) starts at seed 0x5031326531323133 + i·0x1000000000000001 mod 2^64. After a rejection the next seed is 6364136223846793005·seed + 1442695040888963407 mod 2^64. The seed on each line is the accepted candidate. Candidate counts fell from 4,350–37,307 in round 4 to **4–1,782**, as expected from AX2's 0.8^14 ≈ 4.4% band survival.

The quantizer, clamp and reduced-writer gaps below are audit-only figures, as in round 4. On all eight draws they stay above 2e-5 (smallest quantizer gap 3.395767e-4, draw 4). The smallest admitted lit-row column is 2.203310e-5 (draw 8, bake, state 0101011, +3 px).

~~~text
draw 1 seed 0x8b758d7dc90372cb candidates 665
  aA 6.228421 bA 5.1217628 pA 0.1091307 pA' 0.3088061 pA'' 0.6939285
  g [0.7443696, 0.57433033, 0.17723455] o [0.6670124, 0.4441099, 0.26075637] wA [0.6390871, 0.8211177, 0.19399917] wB 0.2820968
  genB a 5.716293 b 1.8951885 p 0.6938216  genC a 4.196396 b 4.2443514 p 0.6700029
  h 0.5802297 q [0.6027445, 0.77725327, 0.68754554]
  order ["reconnectB", "phiA", "q", "swapAB", "resolution", "g", "wA", "o"]
  transitions per sink 1024 (both sinks 2048) min output change 1.163888e-2 at Preview state 10001101 + g min node change 1.930981e-2
  min resample gap 3.058953e-4 (round-2 convention 4.068635e-3, upscale only 1.120571e-2) min lit-row column 4.321814e-5 at Bake state 0010110 step -3 px (preview 1.620651e-4, bake 4.321814e-5)
  min quantizer gap 4.720979e-4 min clamp gap 1.531164e-1 min reduced-writer gap 2.441397e-4 min third gap 2.092704e-2 min path step 4.436351e-4 min endpoint effect 7.087283e-2
draw 2 seed 0x3dc62c3ad2acd7ad candidates 596
  aA 5.264249 bA 4.121728 pA 0.7452073 pA' 0.47846898 pA'' 0.36245415
  g [0.9187928, 0.76609004, 0.537378] o [0.7223636, 0.55386657, 0.3089532] wA [0.1575201, 0.50728756, 0.8790843] wB 0.2915131
  genB a 2.8840659 b 3.3964593 p 0.9352103  genC a 3.8948438 b 4.309855 p 0.80268234
  h 0.5715584 q [0.56387186, 0.68179685, 0.61601263]
  order ["reconnectB", "g", "swapAB", "phiA", "o", "wA", "resolution", "q"]
  transitions per sink 1024 (both sinks 2048) min output change 1.672977e-2 at Preview state 00000100 + g min node change 2.966945e-2
  min resample gap 7.742566e-4 (round-2 convention 3.329448e-3, upscale only 8.579102e-3) min lit-row column 7.455159e-5 at Bake state 0010110 step -3 px (preview 1.751317e-4, bake 7.455159e-5)
  min quantizer gap 4.592662e-4 min clamp gap 1.753992e-1 min reduced-writer gap 3.539368e-4 min third gap 5.587188e-2 min path step 9.902402e-4 min endpoint effect 3.266322e-2
draw 3 seed 0x798ff3cee76bb50b candidates 511
  aA 3.2292047 bA 1.7069197 pA 0.22017913 pA' 0.691778 pA'' 0.30868846
  g [0.59436905, 0.45964682, 0.3412545] o [0.40372297, 0.25772002, 0.79758567] wA [0.8322682, 0.67867917, 0.4922579] wB 0.29229084
  genB a 2.2710247 b 2.8766398 p 0.79439664  genC a 4.4112997 b 3.017965 p 0.9338896
  h 0.49990326 q [0.78600454, 0.5644101, 0.6145855]
  order ["reconnectB", "resolution", "wA", "q", "o", "g", "swapAB", "phiA"]
  transitions per sink 1024 (both sinks 2048) min output change 5.093486e-3 at Preview state 11000100 + g min node change 9.024443e-3
  min resample gap 1.508326e-3 (round-2 convention 3.120697e-3, upscale only 7.752366e-3) min lit-row column 8.701211e-5 at Preview state 1001101 step -3 px (preview 8.701211e-5, bake 2.570619e-4)
  min quantizer gap 4.577134e-4 min clamp gap 1.299580e-1 min reduced-writer gap 2.441405e-4 min third gap 2.232497e-2 min path step 3.174497e-3 min endpoint effect 6.436795e-2
draw 4 seed 0xc54e50f84a5d54c1 candidates 1782
  aA 5.9686985 bA 5.793711 pA 0.50324637 pA' 0.021941476 pA'' 0.16225284
  g [0.80595434, 0.5291425, 0.23101483] o [0.37146926, 0.7197699, 0.2779574] wA [0.1648155, 0.57489246, 0.28922167] wB 0.7981492
  genB a 2.835894 b 6.206107 p 0.99168456  genC a 5.2528496 b 5.1173334 p 0.8666096
  h 0.4070192 q [0.56992966, 0.7935226, 0.70836127]
  order ["g", "q", "phiA", "reconnectB", "swapAB", "resolution", "o", "wA"]
  transitions per sink 1024 (both sinks 2048) min output change 1.003036e-2 at Preview state 00000000 + g min node change 1.759929e-2
  min resample gap 1.421218e-4 (round-2 convention 3.079604e-3, upscale only 9.527627e-3) min lit-row column 5.233949e-5 at Preview state 0101011 step -1 px (preview 5.233949e-5, bake 8.431467e-5)
  min quantizer gap 3.395767e-4 min clamp gap 8.557712e-2 min reduced-writer gap 3.320633e-4 min third gap 1.504968e-1 min path step 3.544650e-4 min endpoint effect 2.994137e-2
draw 5 seed 0xbd44b6954649393b candidates 741
  aA 2.2416055 bA 3.6908853 pA 0.43540028 pA' 0.16418017 pA'' 0.9073116
  g [0.75079924, 0.60353434, 0.078348175] o [0.22928165, 0.4585498, 0.70579076] wA [0.40293407, 0.50322056, 0.30809227] wB 0.85040003
  genB a 5.9017677 b 3.6967456 p 0.37199488  genC a 3.675925 b 5.1996226 p 0.65075505
  h 0.49514356 q [0.55690926, 0.67477375, 0.6196432]
  order ["o", "q", "swapAB", "phiA", "g", "resolution", "reconnectB", "wA"]
  transitions per sink 1024 (both sinks 2048) min output change 6.045331e-3 at Preview state 00010000 + g min node change 1.085515e-2
  min resample gap 2.223915e-3 (round-2 convention 4.203537e-3, upscale only 1.094865e-2) min lit-row column 4.567362e-5 at Bake state 0101011 step +2 px (preview 2.884361e-4, bake 4.567362e-5)
  min quantizer gap 4.608604e-4 min clamp gap 1.607449e-1 min reduced-writer gap 2.441367e-4 min third gap 7.496374e-2 min path step 3.271935e-3 min endpoint effect 5.475742e-2
draw 6 seed 0xbdadc333e7b34943 candidates 254
  aA 3.0593681 bA 3.0062275 pA 0.68289614 pA' 0.45151064 pA'' 0.25124586
  g [0.09087093, 0.5167441, 0.7881301] o [0.3952306, 0.5537251, 0.6431959] wA [0.5015449, 0.36281505, 0.26709208] wB 0.21045007
  genB a 4.2101684 b 4.9730415 p 0.32623467  genC a 2.8123412 b 2.628736 p 0.95294046
  h 0.5855008 q [0.55707574, 0.7299219, 0.7874079]
  order ["resolution", "q", "o", "reconnectB", "g", "wA", "swapAB", "phiA"]
  transitions per sink 1024 (both sinks 2048) min output change 1.346778e-2 at Preview state 10010010 + o min node change 2.417584e-2
  min resample gap 1.544476e-4 (round-2 convention 2.781365e-3, upscale only 7.649083e-3) min lit-row column 8.714256e-5 at Preview state 1001101 step -1 px (preview 8.714256e-5, bake 1.043195e-4)
  min quantizer gap 3.932352e-4 min clamp gap 1.477890e-1 min reduced-writer gap 2.441352e-4 min third gap 4.789685e-2 min path step 5.399438e-4 min endpoint effect 1.920537e-2
draw 7 seed 0x564422b91a6984a6 candidates 4
  aA 3.562115 bA 5.051466 pA 0.333836 pA' 0.5937956 pA'' 0.087848626
  g [0.21003865, 0.44048387, 0.37574902] o [0.2696674, 0.7082319, 0.5438649] wA [0.8688478, 0.4593099, 0.703362] wB 0.1689234
  genB a 3.4372034 b 6.287456 p 0.8017888  genC a 1.6248269 b 3.9143288 p 0.91741616
  h 0.488033 q [0.778569, 0.67068744, 0.62060916]
  order ["resolution", "phiA", "wA", "swapAB", "g", "reconnectB", "o", "q"]
  transitions per sink 1024 (both sinks 2048) min output change 6.784291e-3 at Preview state 11000000 + g min node change 1.011543e-2
  min resample gap 1.929500e-3 (round-2 convention 3.807207e-3, upscale only 7.874614e-3) min lit-row column 4.891758e-5 at Bake state 1111110 step +1 px (preview 9.401877e-4, bake 4.891758e-5)
  min quantizer gap 4.705274e-4 min clamp gap 8.138759e-2 min reduced-writer gap 4.480701e-4 min third gap 5.067756e-2 min path step 4.180605e-3 min endpoint effect 1.160690e-1
draw 8 seed 0xc619c1d091f7383a candidates 769
  aA 4.932647 bA 4.167031 pA 0.22924414 pA' 0.8760246 pA'' 0.82095504
  g [0.5830516, 0.76355994, 0.34304595] o [0.3578961, 0.61881906, 0.55572706] wA [0.14279652, 0.4216184, 0.6311071] wB 0.8741166
  genB a 5.7621355 b 5.371019 p 0.47983402  genC a 1.6098769 b 5.553542 p 0.3594543
  h 0.5533386 q [0.59112626, 0.7168241, 0.7757792]
  order ["resolution", "o", "q", "swapAB", "reconnectB", "phiA", "wA", "g"]
  transitions per sink 1024 (both sinks 2048) min output change 5.362511e-3 at Preview state 00000000 + g min node change 9.071684e-3
  min resample gap 7.060707e-4 (round-2 convention 4.791364e-3, upscale only 9.207375e-3) min lit-row column 2.203310e-5 at Bake state 0101011 step +3 px (preview 9.203233e-5, bake 2.203310e-5)
  min quantizer gap 4.530749e-4 min clamp gap 7.021078e-2 min reduced-writer gap 3.462394e-4 min third gap 7.182092e-2 min path step 9.357053e-4 min endpoint effect 6.931752e-2
~~~

Derived pA step words in hex, keyed by accepted seed. Each group of six is +1, −1, +2, −2, +3, −3 px. The groups are S = 64, 128 and 256 px in that order. Each word is f32(pA − k·aA/S) evaluated in f32.

~~~text
8b758d7dc90372cb 3c418588 3e536792 bdaf1e89 3e9b8798 be3b36e2 3ecd5b67 3d77b09c 3e2193c4 3c418588 3e536792 bd16edda 3e829db1 3dadac1c 3e08a9dd 3d77b09c 3e2193c4 3d1408fe 3e3a7dac
3dc62c3ad2acd7ad 3f29b751 3f53d47f 3f14a8ba 3f68e316 3eff3444 3f7df1ae 3f343e9c 3f494d34 3f29b751 3f53d47f 3f1f3005 3f5e5bcb 3f398242 3f44098e 3f343e9c 3f494d34 3f2efaf7 3f4e90d9
798ff3cee76bb50b 3e2dcbd0 3e8a90bb 3df441fc 3ea46624 3d8cec56 3ebe3b8e 3e47a13a 3e7b4c0c 3e2dcbd0 3e8a90bb 3e13f667 3e977b70 3e548bee 3e6e6158 3e47a13a 3e7b4c0c 3e3ab685 3e841b60
c54e50f84a5d54c1 3ed1e99d 3f18b4b4 3ea229b8 3f3094a6 3e64d3a6 3f487498 3ee9c990 3f0cc4ba 3ed1e99d 3f18b4b4 3eba09aa 3f24a4ad 3ef5b989 3f06ccbe 3ee9c990 3f0cc4ba 3eddd996 3f12bcb7
bd44b6954649393b 3eccfdfa 3ef0db98 3ebb0f2b 3f016533 3ea9205c 3f0a5c9b 3ed5f562 3ee7e430 3eccfdfa 3ef0db98 3ec40693 3ef9d2ff 3eda7115 3ee3687d 3ed5f562 3ee7e430 3ed179ae 3eec5fe4
bdadc333e7b34943 3f22957d 3f3b0f13 3f1658b2 3f474bde 3f0a1be7 3f5388a9 3f28b3e2 3f34f0ae 3f22957d 3f3b0f13 3f1c7718 3f412d78 3f2bc315 3f31e17b 3f28b3e2 3f34f0ae 3f25a4b0 3f37ffe0
564422b91a6984a6 3e8e6d57 3ec76bc3 3e63dc42 3ee3eaf9 3e2addd5 3f003518 3e9cacf2 3eb92c28 3e8e6d57 3ec76bc3 3e802dbc 3ed5ab5e 3ea3ccbf 3eb20c5b 3e9cacf2 3eb92c28 3e958d24 3ec04bf6
c619c1d091f7383a 3e1bd2da 3e9cd58d 3d99cd76 3ec44b9c bb015900 3eebc1ac 3e4348ea 3e891a85 3e1bd2da 3e9cd58d 3de8b996 3eb09094 3e5703f2 3e7e7a02 3e4348ea 3e891a85 3e2f8de2 3e92f809
~~~

Random bypass plates (case 11) use the round 4 rule with these accepted seeds: SplitMix64 initialized with seed XOR 0x4d4e313132. Take the low 32 bits of each output and reject words outside the finite interval [−0.5, 1.5] until 16,384 remain. I did not recompute their digests this round (unverified). The live runner must still retain the words.

### Catalogue on the new draws

Rerunning `all` over the eight new draws exits 0 after 245 s (22:35:03–22:39:08 UTC). The reference and C2 each pass 3,184 modeled deliveries, with maximum error 2.3772e-6 at N and 1.7740e-6 at D. **All 34 wrong implementations fail.** Seventeen fail on fixed inputs alone: W7–W11, W15–W20, R1, R2a, R2b, R3, C1 and C3. Seventeen fail on all eight draws: W1–W6, W12–W14, W21–W23, R4a, R4b and R5a–R5c. The deciding checks and first failure lines match round 4. Case 6 gives N 1.499999962e-5 and D 1.500546932e-5, and case 7's smallest ladder change is 4.467667047e-8. The 54 per-input rounding guests above are new plate entries killed by fixed witnesses alone, so the typed catalogue now has 88 entries. 71 are killed by fixed inputs and 17 are host controls that fail on every draw.

### Reproduction and limits

Scratch is `~/.cache/p12e-1213/`. The probe copies round 4's (`probe/`, with `../../axes.rs` and `../../p12e.rs` included) without changing the p12d files. Three edits were made to `main.rs`. The band clause was deleted from `draw_once`. The root became 0x5031326531323133. The `p12e` and `p12e-steps` modes were added, and the round 4 assert on the audit gaps was dropped. Build with `cargo build --offline --release -j 3`, with TMPDIR and CARGO_TARGET_DIR set to the scratch `tmp/` and `target2/`. Then run `p12probe p12e > p12e-final.txt` (42 s), `p12probe p12e-steps > steps.txt` (28 s) and `p12probe all > replay.txt` (245 s). The `all` run used the first build, which had neither mode-dispatch addition. The `all` code path is identical.

| Scratch file | SHA-256 |
|---|---|
| `p12e.rs` | `da65124250fc6c3a90ad3b8a550b9d936ab1aeafb79f99b4dcca4b95db64fda7` |
| `probe/src/main.rs` | `7dbeb874c12eeadf083697f7f5fad5f1723200beb782d5dc27e2e94d460fd725` |
| `axes.rs` | `6c799e48c0836ec0bdad8a3146fc299ae837f70223876f176c6789af79f42c24` |
| `p12e-final.txt` | `a36140cf8c46e67fc817f629ad85526bd1d968fe7a0560b298013b89ab9dfad8` |
| `steps.txt` | `52aa81a618b1db09e0f075f71af585eabcd71a3f7f3c704fcec7006e01352701` |
| `replay.txt` | `b36766c9b6f607d664def24d27adef6890fc6fd4be656fe5c72a6827eccb28be` |
| `materialcraft.tsv` | `1bfc4dd200fb574a64e4e023b1cfd2919fa9c6abbecaea412af5f5267784722c` |
| `gates-materialcraft.tsv` | `32074bfd8b53a35ff7936a57bdf0ff345e5e0db303d27b09d9f52f5e9ed20a29` |
| `candidate-report.txt` | `98648601c1f031495937a3a203be43c73753caf546537031fdbebcf25603dc7d` |

**Uncredited and unverified.** Binary16 rounding of g below 0.0625 is uncredited, and so is rounding confined to an interval without a witness. Floor and ceiling were modeled. Ties-away and stochastic rounding were not. The wA and wB witness 0.6975 sits within 1e-8 of a 0.005-grid tie, where either direction moves the weight by 0.0025 (gap at least 1.3887e-3). The witness margins are f64 reference differences. The model does not run MaterialCraft, the uniform and Switch host code, the adapter, a guest, a GPU, the EXR writer or the runner. Host per-input rounding of g, o, h and q would be a host fault in the uniform or Switch node. It is credited only as a plate check on the delivered planes, not traced to its source. Bypass digests for the new seeds were not recomputed. Everything listed as unverified in round 4 still stands.

### Validation

I made a scratch copy of the installed `docs/system/plan/joins` and `gates` under `~/.cache/p12e-1213/val/plan/`, then installed this round's study and manifest in it. From plugins-home, `tools/xtask/target/debug/xtask joins docs <copy>/joins` exited 0. Its report is byte-identical to the installed report, because no seam or count changed. `xtask seams <copy>/joins ..` printed **780 verified**. `joins docs --hash materialcraft MN112 <copy>/joins` printed `c8b61a3775d459bf`. Without reviews, `joins docs --gates materialcraft <copy>/joins` exited 1 and named RB185 and RB186 on both lines. With two temporary one-line stand-ins (`Verdict MN112: accept c8b61a3775d459bf`) in `<copy>/work/` it exited 0 and listed MG1/MC-R1 and MG2/MC-R1. Without the stand-ins it exited 1 again. Both stand-ins were deleted. The study has 100 data rows of 12 fields. Only line 40, acceptance and evidence, differs from installed.

## Round 4 · 13 December 2026 UTC

**P12d · design and measured Rust model.** [MN112](materialcraft.tsv#L40) now binds **`ce17b55c2be46448`** on [both gates](gates-materialcraft.tsv). The [RB62](../RB62-mc-review.md) and [RB63](../RB63-mc-review.md) faults fail in the model on all eight draws. All 34 earlier wrong implementations fail. The reference and C2 pass. **No live pass.** The proposed adapter, runner and two new reviews are still required. Rounds 1–3 are preserved below as history.

### Source trace and scope

[Product study, MN112](../../../products/additions.tsv#L456) describes a normalized average of up to six grey inputs. MC-R1 tests two. The user wires a node, edits its weights, previews and bakes a raw height map. The proposed [`material.node`](../../../sdk.md#L1487) uses [`g.mix`](../../../sdk.md#L3297) with the normalized B share. Guest permission is `none`. The adapter would enter at `cook_node`, `eval/src/node_execution.rs:511`. A pass-through leaves A. With A = 0, B = 1 and weights 1/32 and 1/16 it returns 0 where the output must be 2/3. A small-total guard refuses instead.

**Source.** Paths below start at `plugins-materialcraft@66008fcf601f:crates/`. E means `engine/src/`, V means `eval/src/` and N means `nodes/src/`. I read pinned blobs with `git --no-lazy-fetch show`. The codec revision comes from this pin's Cargo.lock. The [app study](../../../apps/materialcraft.md#L276) describes the proposed attachment.

| Path in this test | Deciding operands and source |
|---|---|
| Local edits | E/embedded_edit_commands.rs:29–31,43–68 changes pA and ends gestures. E/node_cmds.rs:158–209 changes g, o, wA, wB or q. A float descriptor uses core/src/value.rs:103–122, which narrows a JSON number to finite f32. Check the words before dispatch. The native definition lookup at E/node_cmds.rs:186 still needs the adapter. E/connection_commands.rs:22–58 replaces a link. E/wire_cmds.rs:80–104 swaps two. Assert the actual ordered links. |
| Sizes and history | E/graph_cmds.rs:149–162 edits preview size. E/export_request.rs:74,131–149 and E/export_size.rs:13–27 apply a pixel request on bake. E/material_options.rs:91–112 changes a temporary graph. End each edit before E/document_history_commands.rs:45–54 and E/document_history.rs:13–32,59–75 restore a snapshot. Undo targets a document edit. No request-only Undo. Redo, peer changes, library browsing and reopening are outside this walk. E/file_cmds.rs:197–226,388–403 can activate a document already open. That would give no fresh-read evidence. |
| Native reuse | V/node_execution.rs:60–80,205–206,269–334,556 gathers ordered keys, resolves seed and hashes definition, serialized parameters, properties, extent, inputs and resources. No kit module digest. V/graph_execution.rs:37–68,143–155 and V/cook_reuse.rs:40–68 share results inside a cook before consulting history. The small graphs use one branch worker under V/branch_schedule.rs:12–19. V/cache.rs:44,66–111,134–136,178–205 checks strong entries before weak hints. V/weak_outputs.rs:11–29 needs an owner of the actual outputs and at most 256 bytes of port bases. |
| Force and observe | Case 12 uses twin native inputs to force same-cook reuse, a warm 256 MiB history and a 1 byte limit with a retained owner to force weak reuse. Capture the Arc before bake discards it. Setting history to zero disables native lookup and isolates the proposed kit. Case 7 tests immediate and retained entries. Require each fill, read and use from outside the host. An unobserved tier blocks its claim. No credit for disk or wall-clock eviction. There are no external image inputs or nested instances here. |
| Producers | E/session.rs:572–595 publishes the preview. E/material_options.rs:114–143 cooks against the same cache, refuses errors and drops non-output images. Follow N into Switch and output before that drop. N/function/processor.rs:94–131 samples centres and splits rows. N/ops.rs:369–387 flushes subnormals during fractional Switch arithmetic. The G4 signals are normal. The tiny values in case 9 are weight arguments, never sent through Switch. N/output_precision.rs:43–52 preserves F32. N/atomic/output.rs:15–18 passes a same-size image through. |
| Bake and read | E/material_bake.rs:102–119 and E/file_cmds.rs:464–522 select and stage by identifier. formats/src/image.rs:101–145,172–174 repeats raw grey as RGB. With craft-libs `038a272f9c08`, crates/image-codecs/src/options.rs:307–308 and codecs/exr.rs:437–492 specify ZIP16, increasing scanlines and sorted FLOAT channels. Check a single flat part, windows, names, types, sampling, compression, order, attributes and complete blocks through EOF. The reader uses previews, part geometry and channel selection at codecs/exr.rs:46–127,397–432 and float data at formats/src/image.rs:14–75. The closed-file hash binds the actual file. The bit comparator uses decoded samples. |

### What changed and what fails

**Measured.** The reference and C2 each pass 3,184 modeled deliveries. Maximum absolute errors were 2.0463e−6 grey units at N and 1.6317e−6 at D. The replay keeps the older route and file model. The separate arithmetic probe checks a CPU blend and a device-style f32 mix, plus both sides of the weight key. C2 selects A only after the required zero-total check. At a positive total with wB = 0 that selection is correct. Case 4 models the zero check separately. I kept case 3 exact for (1,0) and (0,1). A direct selection needs no approximate division. The general blend keeps 1e−5 absolute tolerance.

| Fault and clause | Deciding test | With only that discriminator removed |
|---|---|---|
| RB62 §1 and RB63 §1, case 7 | On each port separately, f32(0.25027) followed immediately by f32(0.25032) gives keys 501,501 under f32 division by 0.0005 with ties to even. The changed quadrants differ by 7.492353087e−5. Follow with RB63's five requests. Three consecutive f32 words expose finer keys even with a one-slot cache. Compare the first dispatched request and the actual predecessor words. | Reverting to the old three requests gives 500,502,501. The two-slot defect passes. A single slot evicts the old 0.001, binary16 and bfloat16 entries. The 5e−5 and 1e−6 examples miss in both shapes. |
| RB62 §2, case 6 | Separate full plates put each sign in (1e−5,2e−5) in magnitude on N and D4 in turn. Zeroing just N at x = S−16 fails at every y. The direct writer has the same discriminator. | With only the original split, the right edge has N near −1/6. The positive flush there passes. The other G2 orientations and grid inputs do not expose this particular N fault. |
| RB62 §3, case 9 | Of 6,426 weight pairs, **2,187** give an erroneous refusal below 0.125. The least positive total 2⁻¹⁴⁹ is tested in both orders. Two positive weights start at total 2⁻¹⁴⁸. The upper endpoint is 2. | Omitting the below-0.125 part leaves the guard indistinguishable from success on every remaining valid pair. The zero-total refusal still works. |
| RB62 local resolution example, case 10 | On an unstamped axis use T(16u)², then exchange sources and transform the axis. Every pixel differs even from box and bilinear. Minimum D gap is 2.9296875e−3 on preview and 7.32421875e−4 on bake. N has the larger gap because the downstream gain is 0.75. | The original stamped corner can equal every downscale phase. Its unchanged numeric value alone cannot establish origin. |

The first three ablations use the isolated fault predicates in `axes.rs:456–527`. The fourth baseline is [RB62's measured counterexample](../RB62-mc-review.md). Scratch `cross.rs` additionally checks the other value plates and every transformed walk state's affected column. Case 9 clears partitions between pairs, so it cannot accidentally supply case 7's cache predecessor. The fixed failures are independent of draw order.

### Enumeration under amended X70

- **Keys.** There are 10,000 decimal steps from 1e−6 through 0.01 inclusive, in increments of 1e−6. Five arithmetic paths cover f32 and widened division, f64 steps, integer ratios and reciprocal multiplication. Add ten binary grids and the two floating formats. The latter reduce to spacings 2⁻¹² and 2⁻⁹ on this plate. Floor, nearest-even and nearest-away give 150,036 rules. Capacities 1, 2 and 7 give **450,108 rule and capacity combinations**. All fail on every draw. Of these, 436,164 collide on the first edit. Both port orders and both arithmetic paths were tested. Exact keys give one warm hit followed by fresh dispatches. Reuse at distance below 2e−5 or 1e−7 also fails. The one-ulp reference gap can be just 4.467667047e−8. Receipt lineage decides that case. No general claim about other quantizers.
- **Values.** The 257 levels per plate have pitch 3 px and spacing 1/128 grey. Five pairings at each fixed weight pair give 8,257,410 sample pairs per arithmetic path. Maximum absolute errors in grey units were 5.960464478e−8 on CPU and 1.91669838e−7 with an f32 blend coefficient. The largest total gap is 1/64 and the largest normalized share gap is 1/65. The row conservatively uses 1/64 for both. The endpoints close monotone cutoffs. The grid covers single-axis bands wider than its spacing on the specified slices. Narrower or open equal-width bands and unsampled joint triggers have no credit.
- **Underflow.** At weights (2⁻¹⁴⁹,2⁻¹⁴⁹) with both inputs 0.25, multiplying first in f32 yields two zeros. The normalized reference returns 0.25. Compute the share from the original words in f64 on the CPU before device arithmetic. A one-zero endpoint selects a port. There is no excluded lower band for a monotone refusal. This is a feasible arithmetic design. A host that loses the words before planning fails.
- **Geometry.** Identity, both axial reflections and the half-turn and their transposes permute whole pixel centres. Move stamps, masks, generators and the dense line together. The probe checks 82,944 transformed lit samples per draw across the six states, sizes and signed steps. The minimum gap remains 6.387047203e−5. The pointwise fixed plates test 819,200 single-site zero substitutions per draw across preview 64/128 and bake 128/256, both routes, both signs and two producers. Each fails. The logical edge check includes both sides of every power-of-two seam and the four sites at each corner. It tests values at those coordinates. Physical scheduling, unnamed grids and neighboring-pixel padding earn no credit.
- **Conversions.** For each channel the model streams all **2,126,512,130** finite binary32 words in [−0.5,1.5], including both zeros. Raw F32 identity and RGB replication have no intermediate rounding or tie. A clamp changes 1,061,158,912 words, flushing subnormals changes 16,777,214 and losing the sign of negative zero changes one. Compare against the supplied bypass input. For ordinary frames compare the pre-store value to the independent oracle and the delivered bits to the actual producer's pinned map. This distinction matters for [RB74](../RB74-tc-review.md).
- **Admission.** The probe removes the quantizer, clamp and reduced-writer rejections from draw selection. The same eight seeds, candidate counts and all printed figures survive. These margins are audited after selection. The row also freezes draw 1's base as an extra fixed arithmetic control. The held draws remain fresh. The 1,024 transitions per sink, both resampling directions, first restores, eight kept edits, Undo, third value and reverse return stay in force.

### Cumulative catalogue

| Type | Earlier wrong implementations | Outcome in this replay |
|---|---|---|
| Plate arithmetic | W7–W11, W15–W17, R1, R2a | Fixed cases 2, 3, 6 or 7 reject half precision, weight rounding, equal or missing inputs, clamps, a wrong zero shortcut and a flush. The separate fixed G2 also checks B-only clamping. |
| Plate storage | W18–W20, R2b | Fixed direct raw bakes reject reduced storage and flushes. |
| Host key | R3, C1, C3 | Fixed case 7 rejects stale predecessor words. The larger catalogue above includes these families. |
| Host history | W1–W6, W21–W23 | All eight held replays reject lost key inputs, cross-sink reuse, stale first delivery or revision collisions. |
| Host provenance | W12–W14, R4a, R4b, R5a–R5c | All eight replays reject a false route, substituted handoff, incorrect returned or file hash, or extra channel. |

Seventeen failures follow from fixed inputs alone. The remaining 17 fail on every draw. New plate controls include the small-total guard, premature multiplication, edge flush, local resample and raw word corruption. Host faults remain historical controls for [RN2, especially #26](../RN2-runner-contract.md#L122). Require a trusted build and the exclusive path to the actual sink, every cache edge, a completed dispatch and consumed resource generation. A native hit on D can reuse its original input edge with current equivalence. It cannot manufacture a new read. Keep two reviews until the live controls run. [Decision log](../../README.md#L64) · [X70 amendment](../X70r-convergence.md#5--paste-ready-changes) · [checklist](../MX3-x67-checklist.md#the-checklist).

### Reproduction and limits

Under `~/.cache/p12d-1213/` I copied the prior probe without changing its source directory. Run from `probe/` with TMPDIR and CARGO_TARGET_DIR set to the sibling `tmp/` and `target/`. Build with `cargo build --offline --release -j 3`. Run `../target/release/p12probe all > ../replay.txt` then `../target/release/p12probe axes > ../axes-final.txt`. The first run used `replay.rs`. The final main adds the axes selector and includes `axes.rs`. The inherited gate label R3 denotes its retained checks. The first run uses RB63's five requests. The axes run exercises all seven. Both exited 0. Measured elapsed times were 525.552 s and 70.450 s, **596.002 s combined**, below 900 s. The auxiliary `rustc --edition=2021 -O cross.rs` check from the scratch root, `./cross cross`, took another 0.459 s.

| Scratch file | SHA-256 |
|---|---|
| `replay.rs` | `e3aaaa7a81e886b439f3b9323f4fa931905a624cdf2913e299eac8fd4b6dffea` |
| `probe/src/main.rs` | `0a02762f14c555e4b641eb6d6e23d85fab8eae3ab24b062c44ef1728230ee1d9` |
| `axes.rs` | `6c799e48c0836ec0bdad8a3146fc299ae837f70223876f176c6789af79f42c24` |
| `cross.rs` | `17a3121aa6ce4481985dd643bf81bd74bd7cfdcd5838aae24e7d005a10647a50` |
| `driver.rs` | `9d79b098d1e55de08bcb760d78e5ab459b2ebcf14f17e5165ee3e858fe481c8d` |
| `replay.txt` | `e4e7e834d03206645d7561d558330a603932dc67c965ca7aaccfc72d38dc2cd9` |
| `axes-final.txt` | `4949a5081db3863bbdb30bc5b2f3df1e8783fe5a937c9846c2699f851474d045` |
| `cross.txt` | `b122d4d5edad07875ade159e5db38707a92992d3fc7227d8d4a0231d0191e608` |

**Unverified.** The models use the pinned formulas and a simplified EXR record. They do not execute a MaterialCraft cook, the native cache tiers, adapter, actual guest, GPU, disk writer, EXR decoder, rebuild or runner. The transformed numeric checks reuse the source coordinates of the pointwise model. They do not repeat the full host trace for every orientation. Case 11 exhausts the value map in memory. Streaming the same set through real files may dominate cost. The time bound measures the probes only. The kit at `7c9c70be34e1` lacks these entry and recorder paths. MC-22 still names `move_nodes`. The outer function edit, reconnect and wire swap need dedicated seam IDs. Installed seams were left untouched.

### Validation

A scratch copy of installed joins and gates under `~/.cache/p12d-1213/validation/plan/` passed `xtask joins docs <copy>/joins`. Against the installed report only MC-08 (12→13), MC-13 (2→3), MC-17 (28→29), MC-21 (4→5) and MC-22 (3→4) changed. These are the inherited seam additions. `xtask seams <copy>/joins ..` verified **780**. Without reviews, `joins docs --gates materialcraft <copy>/joins` exited 1 and named RB91 and RB92 on both lines. With two temporary single-line accepting verdicts for this hash it exited 0 and listed MG1/MC-R1 and MG2/MC-R1. Both stand-ins were deleted. The copied study has 100 data rows, 12 fields each. Only line 40 differs from installed. Against round 3 only acceptance and evidence differ. The same candidate hash printed in both directories.

### Eight replay witnesses

These are the complete drawn scalars, orders, admission counts and margins from the scratch replay. The first 72 lines match the round 3 log byte for byte. All decimals denote the recorded f32 values. The seed on each line is the accepted SplitMix64 candidate. The search starts at 0x5031326231323133 plus the zero-based draw index times 0x1000000000000001 modulo 2⁶⁴. After each rejection the next seed is 6364136223846793005 times the previous seed plus 1442695040888963407 modulo 2⁶⁴.

~~~text
draw 1 seed 0x1d3c9ad694ca0000 candidates 19644
  aA 4.558253 bA 5.277321 pA 0.38902676 pA' 0.018744484 pA'' 0.82348347
  g [0.13076054, 0.42135426, 0.5359257] o [0.2724124, 0.38579044, 0.49850184] wA [0.857856, 0.18734609, 0.25574276] wB 0.321365
  genB a 4.921747 b 2.411462 p 0.29293618  genC a 2.5032701 b 3.8712144 p 0.87646693
  h 0.50295794 q [0.6139212, 0.78145224, 0.669337]
  order ["wA", "resolution", "q", "g", "phiA", "swapAB", "reconnectB", "o"]
  transitions per sink 1024 (both sinks 2048) min output change 1.097489e-2 at Preview state 10000010 + o min node change 1.787671e-2
  min resample gap 1.664525e-3 (round-2 convention 6.998654e-3, upscale only 1.470523e-2) min lit-row column 1.732380e-4 at Bake state 1001101 step -1 px (preview 2.663231e-4, bake 1.732380e-4)
  min quantizer gap 4.335523e-4 min clamp gap 1.362616e-1 min reduced-writer gap 2.440949e-4 min third gap 3.219253e-2 min path step 4.265035e-3 min endpoint effect 1.127792e-1
draw 2 seed 0xabb7307b4f5bfb2f candidates 5214
  aA 2.0698113 bA 5.8317447 pA 0.96479005 pA' 0.55928767 pA'' 0.20709077
  g [0.786085, 0.54200554, 0.18908688] o [0.4219106, 0.28551745, 0.6828537] wA [0.38187224, 0.76711214, 0.8692573] wB 0.49653575
  genB a 4.2965007 b 4.7750807 p 0.14860289  genC a 2.2614455 b 5.5259485 p 0.5741121
  h 0.46272796 q [0.62688005, 0.78701246, 0.5527388]
  order ["o", "q", "reconnectB", "swapAB", "phiA", "g", "resolution", "wA"]
  transitions per sink 1024 (both sinks 2048) min output change 1.716615e-2 at Preview state 10001100 + g min node change 2.738346e-2
  min resample gap 2.803975e-3 (round-2 convention 5.308316e-3, upscale only 1.428333e-2) min lit-row column 1.566383e-4 at Bake state 0010110 step +3 px (preview 2.648783e-4, bake 1.566383e-4)
  min quantizer gap 4.492818e-4 min clamp gap 2.173661e-1 min reduced-writer gap 3.081405e-4 min third gap 4.625608e-2 min path step 9.033832e-3 min endpoint effect 1.129731e-1
draw 3 seed 0xbe85f82585e8739d candidates 6441
  aA 5.379702 bA 2.0807643 pA 0.5112862 pA' 0.86984575 pA'' 0.17236032
  g [0.43435952, 0.27305427, 0.8708849] o [0.20735763, 0.3266068, 0.6961553] wA [0.4044968, 0.5364257, 0.26741028] wB 0.7742835
  genB a 5.0790877 b 1.6270183 p 0.4140961  genC a 4.043753 b 3.3086042 p 0.2699553
  h 0.5966269 q [0.5743294, 0.71245104, 0.6262185]
  order ["phiA", "q", "swapAB", "reconnectB", "wA", "resolution", "g", "o"]
  transitions per sink 1024 (both sinks 2048) min output change 6.591917e-3 at Preview state 00000000 + g min node change 1.147759e-2
  min resample gap 2.793534e-3 (round-2 convention 4.786856e-3, upscale only 1.256592e-2) min lit-row column 1.915575e-4 at Bake state 0101011 step -2 px (preview 7.243817e-4, bake 1.915575e-4)
  min quantizer gap 1.435231e-4 min clamp gap 1.715743e-1 min reduced-writer gap 2.440924e-4 min third gap 1.130565e-1 min path step 5.136252e-3 min endpoint effect 3.319815e-2
draw 4 seed 0xe88854b3e91ddc9e candidates 16393
  aA 6.1725507 bA 1.9826834 pA 0.85989714 pA' 0.25804102 pA'' 0.006363376
  g [0.73292685, 0.14919527, 0.45584127] o [0.5529884, 0.20060688, 0.68814456] wA [0.6270655, 0.87420815, 0.4239664] wB 0.5239671
  genB a 6.3347125 b 3.02011 p 0.36270574  genC a 2.443717 b 5.359073 p 0.69707465
  h 0.5278246 q [0.7419959, 0.5794834, 0.6572065]
  order ["g", "swapAB", "resolution", "wA", "reconnectB", "o", "q", "phiA"]
  transitions per sink 1024 (both sinks 2048) min output change 2.542977e-2 at Preview state 11001100 + g min node change 4.388352e-2
  min resample gap 5.123840e-3 (round-2 convention 5.931031e-3, upscale only 1.177854e-2) min lit-row column 8.294431e-5 at Bake state 1001101 step +2 px (preview 8.743254e-5, bake 8.294431e-5)
  min quantizer gap 4.646798e-4 min clamp gap 2.276074e-1 min reduced-writer gap 2.441380e-4 min third gap 5.085238e-2 min path step 7.704952e-3 min endpoint effect 6.778269e-2
draw 5 seed 0x5ef840e879853d19 candidates 6043
  aA 4.060024 bA 2.330984 pA 0.6065473 pA' 0.23851706 pA'' 0.4643242
  g [0.36906293, 0.6358134, 0.102309324] o [0.31929675, 0.66788614, 0.3711945] wA [0.71337306, 0.8473219, 0.21150865] wB 0.35597605
  genB a 3.5327687 b 2.294615 p 0.38001958  genC a 2.6393554 b 3.6706855 p 0.0071235034
  h 0.42642197 q [0.7833582, 0.5823626, 0.66691065]
  order ["swapAB", "reconnectB", "resolution", "q", "g", "wA", "phiA", "o"]
  transitions per sink 1024 (both sinks 2048) min output change 1.467374e-2 at Preview state 11001000 + g min node change 2.519691e-2
  min resample gap 1.613921e-3 (round-2 convention 2.377437e-3, upscale only 7.321752e-3) min lit-row column 1.898710e-4 at Preview state 1111110 step +2 px (preview 1.898710e-4, bake 3.255489e-4)
  min quantizer gap 4.377014e-4 min clamp gap 1.664452e-1 min reduced-writer gap 2.439369e-4 min third gap 5.684614e-3 min path step 3.304211e-3 min endpoint effect 5.163365e-2
draw 6 seed 0x00dbd840aaa40b2f candidates 13450
  aA 6.463371 bA 5.7595577 pA 0.9709056 pA' 0.512281 pA'' 0.59134525
  g [0.22051592, 0.4027659, 0.7322517] o [0.70720345, 0.5314344, 0.30861214] wA [0.87321806, 0.39786285, 0.6144569] wB 0.50280595
  genB a 4.581922 b 2.7429194 p 0.14404517  genC a 6.1541653 b 6.2614074 p 0.03824087
  h 0.4106685 q [0.590669, 0.79442936, 0.7370292]
  order ["phiA", "q", "swapAB", "g", "resolution", "o", "reconnectB", "wA"]
  transitions per sink 1024 (both sinks 2048) min output change 2.090430e-2 at Preview state 10000100 + g min node change 3.539090e-2
  min resample gap 3.307649e-4 (round-2 convention 5.388111e-3, upscale only 1.141570e-2) min lit-row column 7.398039e-5 at Bake state 0010110 step -2 px (preview 2.160081e-4, bake 7.398039e-5)
  min quantizer gap 4.160829e-4 min clamp gap 1.827025e-1 min reduced-writer gap 3.918813e-4 min third gap 1.344632e-1 min path step 3.855224e-3 min endpoint effect 5.410282e-2
draw 7 seed 0xb4d08ec220d330a0 candidates 4350
  aA 4.517551 bA 4.0686316 pA 0.6789929 pA' 0.3217498 pA'' 0.9391506
  g [0.51733947, 0.33182913, 0.19719343] o [0.23053657, 0.33722827, 0.78769284] wA [0.12078652, 0.8529725, 0.18668787] wB 0.6493414
  genB a 3.0132506 b 4.1600475 p 0.9626066  genC a 6.3574715 b 3.7849112 p 0.53367233
  h 0.4117182 q [0.79137444, 0.6483102, 0.7288462]
  order ["g", "q", "reconnectB", "phiA", "o", "resolution", "swapAB", "wA"]
  transitions per sink 1024 (both sinks 2048) min output change 4.348569e-3 at Preview state 01000000 + g min node change 6.707544e-3
  min resample gap 1.090806e-3 (round-2 convention 7.034085e-3, upscale only 1.500031e-2) min lit-row column 6.387047e-5 at Preview state 0101011 step +1 px (preview 6.387047e-5, bake 9.051557e-5)
  min quantizer gap 4.571612e-4 min clamp gap 7.841978e-2 min reduced-writer gap 4.808967e-4 min third gap 8.617790e-2 min path step 5.308179e-3 min endpoint effect 1.172624e-1
draw 8 seed 0x11c0cdf8a1642c94 candidates 37307
  aA 5.0239305 bA 3.0379539 pA 0.3570987 pA' 0.8457449 pA'' 0.0518171
  g [0.94844365, 0.11338175, 0.5633938] o [0.7213876, 0.31088233, 0.39375278] wA [0.4827954, 0.6621683, 0.12585795] wB 0.8064126
  genB a 4.614759 b 1.6963481 p 0.2679861  genC a 5.6497383 b 6.246644 p 0.3213519
  h 0.49319944 q [0.62701285, 0.7709378, 0.7113766]
  order ["g", "wA", "resolution", "q", "reconnectB", "phiA", "swapAB", "o"]
  transitions per sink 1024 (both sinks 2048) min output change 6.095808e-2 at Preview state 00000100 + g min node change 9.721983e-2
  min resample gap 1.395204e-3 (round-2 convention 4.925628e-3, upscale only 9.229898e-3) min lit-row column 6.440385e-5 at Bake state 0000000 step +2 px (preview 9.443459e-5, bake 6.440385e-5)
  min quantizer gap 4.518513e-4 min clamp gap 1.872450e-1 min reduced-writer gap 4.528891e-4 min third gap 3.110248e-2 min path step 4.536081e-3 min endpoint effect 1.244763e-1
~~~

Derived pA step words in hex, keyed by accepted seed. Each group of six is +1, −1, +2, −2, +3, −3 px. The groups are S = 64, 128 and 256 px in that order.

~~~text
1d3c9ad694ca0000 3ea2b737 3eeba5d1 3e7c7fd3 3f080e8f 3e339138 3f1a4a36 3eb4f2dd 3ed96a2b 3ea2b737 3eeba5d1 3e907b90 3efde178 3ebe10b1 3ed04c57 3eb4f2dd 3ed96a2b 3eabd50a 3ee287fe
abb7307b4f5bfb2f 3f6eb4fe 3f7f43f8 3f666d82 3f83c5ba 3f5e2605 3f87e978 3f72d8bd 3f7b2039 3f6eb4fe 3f7f43f8 3f6a9140 3f81b3db 3f74ea9c 3f790e5a 3f72d8bd 3f7b2039 3f70c6de 3f7d3218
be85f82585e8739d 3edabdad 3f186878 3eafb40c 3f2ded48 3e84aa6a 3f437219 3ef0427d 3f0da60f 3edabdad 3f186878 3ec538dc 3f232ae0 3efb04e6 3f0844db 3ef0427d 3f0da60f 3ee58015 3f130744
e88854b3e91ddc9e 3f437187 3f74d2e9 3f2ac0d6 3f86c1cd 3f121024 3f931a26 3f4fc9df 3f687a91 3f437187 3f74d2e9 3f37192e 3f8095a1 3f55f60c 3f624e64 3f4fc9df 3f687a91 3f499db3 3f6ea6bd
5ef840e879853d19 3f0b0938 3f2b8426 3ef59782 3f3bc19d 3ed51c95 3f4bff14 3f1327f4 3f23656a 3f0b0938 3f2b8426 3f02ea7d 3f33a2e1 3f173751 3f1f560d 3f1327f4 3f23656a 3f0f1896 3f2774c8
00dbd840aaa40b2f 3f5eb2c7 3f8933e1 3f44d849 3f962120 3f2afdcc 3fa30e5f 3f6ba006 3f82bd42 3f5eb2c7 3f8933e1 3f51c588 3f8faa81 3f7216a6 3f7f03e4 3f6ba006 3f82bd42 3f652967 3f85f892
b4d08ec220d330a0 3f1bc082 3f3fe474 3f09ae89 3f51f66d 3eef3921 3f640866 3f24c97f 3f36db77 3f1bc082 3f3fe474 3f12b786 3f48ed70 3f294dfd 3f3256f9 3f24c97f 3f36db77 3f204500 3f3b5ff6
11c0cdf8a1642c94 3e8ea4a2 3edf06a6 3e4ce73e 3f039bd4 3df90a72 3f17b456 3ea2bd23 3ecaee25 3e8ea4a2 3edf06a6 3e751840 3ef31f28 3eacc963 3ec0e1e5 3ea2bd23 3ecaee25 3e98b0e2 3ed4fa66
~~~

Random bypass plates use SplitMix64 initialized with the accepted seed XOR 0x4d4e313132. Take each next low 32 bits and reject words outside the finite interval until 16,384 remain. Each line gives the seed, smallest phase difference, largest device-style step error, transformed sites, fault counts and SHA-256 of the little-endian plate. These are model digests. The live runner must retain the actual words, ordered port bytes and per-delivery hashes.

~~~text
seed 0x1d3c9ad694ca0000 phase 1.732380469e-4 err 1.673205961e-6 sites 82944 rejected keys 450108 edge/point 819200 small guard rejected bypass 5c12eab73e3d1fea6039118ee6d059e630216c88c08fb94fb6666153c7cd8a37
seed 0xabb7307b4f5bfb2f phase 1.566383302e-4 err 1.951478169e-6 sites 82944 rejected keys 450108 edge/point 819200 small guard rejected bypass 0a57c71cc1fa94837b9ea3fba15e074c28f4de2fd8ebc60829050043303cee83
seed 0xbe85f82585e8739d phase 1.915575338e-4 err 1.295488167e-6 sites 82944 rejected keys 450108 edge/point 819200 small guard rejected bypass be589594dfc9971c69f86b074a1c3895e61c7592209d9cdd00d04f8111441011
seed 0xe88854b3e91ddc9e phase 8.294430768e-5 err 1.793839554e-6 sites 82944 rejected keys 450108 edge/point 819200 small guard rejected bypass ec9ae9c9af3e3311d99626e0bc6de67087a420078464976054e0b8afcff29194
seed 0x5ef840e879853d19 phase 1.898710362e-4 err 1.010740233e-6 sites 82944 rejected keys 450108 edge/point 819200 small guard rejected bypass 43b7b22c4f9aad6832e5b15570b8c1b9a9588c92d28e88f16593f64af93cac77
seed 0x00dbd840aaa40b2f phase 7.398038649e-5 err 1.849975552e-6 sites 82944 rejected keys 450108 edge/point 819200 small guard rejected bypass 4d30ddaaf914e8cf7e5064527327fbf13c09ae458fd7f09be43551a0942c8bef
seed 0xb4d08ec220d330a0 phase 6.387047203e-5 err 1.649676074e-6 sites 82944 rejected keys 450108 edge/point 819200 small guard rejected bypass 2aba6e283c1f66554ee4f05b5ee8a1eeb90477c659b072d3d9a1928fb2583b34
seed 0x11c0cdf8a1642c94 phase 6.440384773e-5 err 1.585721701e-6 sites 82944 rejected keys 450108 edge/point 819200 small guard rejected bypass 2d81a0f24eee4bfbd81b68fc110a22b0f37d38e99bca83e71363eeb3eed5a94a
~~~

## Round 3 · 13 December 2026, 19:16–19:55 UTC

Writer P12c (Opus High). Design only. No MaterialCraft build, guest, GPU, cache, editor or EXR decoder ran. Rounds 2 and 1 follow unchanged below for history. Where they disagree, round 3 wins.

### Answer

**Yes, with one stated exception.** Each of RB41's five findings and RB42's note now has a deciding clause in the row. Everything RB42 accepted is kept. The eight admitted draws replay unchanged.

- **Row:** MN112 is revised to hash **`401d830f1b2cc796`**. Only line 40 of `materialcraft.tsv` changes: the acceptance and evidence columns. Seams and status (`paper+converted`) are unchanged, so no seam is dropped.
- **Grammar:** the acceptance has 10 clauses: 8 cases, 1 held clause and a final `null:`. Each case and the held clause have one `=>`. It is 24,106 characters long.
- **Manifest:** MG1/MC-R1 and MG2/MC-R1 bind `401d830f1b2cc796` and name `RB62-mc-review.md` and `RB63-mc-review.md`.
- **Measured:** `p12probe all` exits 0 on the eight round-2 draws, replayed unchanged. The reference passes on both sinks and both routes, as does C2, the brief's "A when wB is 0" guest, which is correct. All 34 wrong implementations fail: P12b's 23 (RB31 and RB32), 9 from RB41, the brief's 1e−3 cache (C1) and a binary16 key I added (C3). Twelve of them pass the round-2 gate, so the new clauses decide them.
- **Exception.** The brief's "guest that returns A when wB is exactly 0 but blends otherwise" is a correct implementation. At (1,0) the right answer is port A exactly, and elsewhere it blends. No gate can fail it without failing a correct host, so the probe keeps it as a control that must pass (C2). The wrong shortcut RB41 described, returning B whenever either weight is zero, fails (R1). The brief's other counterexample, a cache keyed on weights rounded to 1e-3, fails (C1).

### RB41 and RB42, finding by finding

Case numbers follow the row: 1 preview, 2 bake, 3 range, 4 refusal, 5 rebuild, 6 near tolerance, 7 weight key, 8 route control.

| Finding | Deciding clause in round 3 | Probe |
|---|---|---|
| RB41 1. B whenever either weight is zero | Case 3 now runs at 0.25/0.75, then 0/1, then 1/0, on each sink and credited route. At 1/0 "the node plane and the direct output equal port A's plane exactly, −0.5 in the left half and 1.5 in the right half". The shortcut misses by 2 in two quadrants. | R1 passes the round-2 gate and fails case 3 at (1,0) on both sinks. |
| RB41 2. No fixed small output tests 1e−5 | New case 6, a separate F32 graph G4. One pixel processor computes c1 + (c2 − c1) floor(2u) with f32 constants c1 = 1.5e−5 and c2 = −1/6 + 2e−5. It feeds both ports at 0.25/0.75. N goes to a direct output, and a Switch D4 (background 0.5, opacity 0.75) goes to a second output. N at (S/2 − 1, S/2) is 1.499999962e−5 and D4 at (S/2, S/2) is 1.500546932e−5, both strictly inside (1e−5, 2e−5) after storage. The held clause adds "Errors that never exceed 1e−5 are uncredited". | R2a (guest flush) and R2b (writer flush, bake only) pass round 2 and fail case 6. |
| RB41 3. Cache key rounds the weight | New case 7 on G3 with inputs fixed and wB 0.75. It primes at f32(0.25025) and checks a warm hit, then sets f32(0.25125), then f32(0.2503), without clearing the cache. It compares the first delivery after each set, and every dispatch and reuse receipt must carry exactly the requested weight bits. The held clause adds the weight-bit check on every dispatch. RB41's pair shares one 0.005 and one 0.01 cell. I added 0.2503 because RB41's pair is in different 1e−3 cells (0.250 and 0.251), so the brief's 1e−3 cache would not collide on it. 0.25025 and 0.2503 share a 1e−3 cell and a binary16 value. The three references differ pairwise by at least 7.492652662e−5. | R3 (0.005 key) fails at 0.25125, C1 (1e−3 key) at 0.2503 and C3 (binary16 key) at 0.2503. All three pass round 2. |
| RB41 4. Negative control does not isolate N | New case 8 replaces the round-2 control. It is a separate cold control on gpu-plan only, for each sink, with the kit cache cleared. G2 at baseline gains N2, a second MN112 placement with both ports from D at 0.5/0.5 and its own output (identifier n2). A test-only kit switch withholds N's plan alone. In that one cook the runner must see a fresh host-kernel completion for N and a fresh gpu-plan completion for N2. Each is bound to its placement, attempt, sink, route and the bytes the next node consumed. N2's plane must equal D_ref. The held trace is now the completion, not the submission (`obs.route_trace@1`), plus the consumed bytes (`obs.handoff@1`). It never counts other GPU work in the cook. A reuse cites its cold producer's completion trace and needs no new submission. | W14 (receipt from cook-wide GPU work) and R4a (recorder inferring from the cook) pass round 2 and fail case 8. R4b (correct completion, then a different buffer one ulp away to the next node) passes round 2 and fails the handoff hash. |
| RB41 5. File custody and prior target | Case 4 first bakes G1 at 0.5/0.5 into folder F and keeps that file. The zero-total export then goes into F, where the retained file has the identical target name (`$(graph)_$(identifier)`, file_cmds.rs:474). `colorSpaces` is now the map `{"mn112": "raw"}` keyed by the output's `identifier` parameter (export_request.rs:76,109–129. ports.rs:95–100). A bare string is refused at export_request.rs:113. "On every successful bake, including a hit", the verifier opens the closed file (`obs.file_fields@1`). It requires a header channel list of exactly R, G and B with pixel type FLOAT, the current extent, bitwise-equal channels, and a receipted SHA-256 equal to its own hash of the closed file. On every dispatch, including one never reused, the returned-plane hash must equal the verifier's hash of the returned plane and of the bytes the next node consumed. | R5a (wrong digest on held bakes), R5b (extra A channel on held bakes) and R5c (wrong returned-plane hash on phase-step dispatches, never reused) pass round 2 and fail round 3. |
| RB42 note: nearest-neighbour convention | The held clause now pins resampling. Resampling is pixel-centre aligned at a factor of 2. On upscale, nearest takes floor((x+0.5)/2), which has no ties, and bilinear samples (x+0.5)/2 − 0.5, clamped with edge repeat. On downscale, nearest is checked at all four source pixels (2x+i, 2y+j), which covers both tie directions on each axis, and box is their mean. A transition must beat every one of these on N and on D. It also states "Each phase-step value pA − k aA/S … is evaluated in f32 from the recorded f32 values and is recorded too". | Reconciled exactly (below). |

### RB42 reconciliation

**Phase minimum.** RB42 computed phase steps at preview sizes only (64 and 128). It used the printed decimals as f64 literals, not the recorded f32 values, and an f64 phase step. I copied RB42's probe to `~/.cache/p12c-1213/rb42copy` and changed only the draw literals to `(<printed>f32 as f64)`. It then prints 2.663283772e−4 and 2.648836493e−4 for draws 1 and 2. When I also compute the stepped phase in f32 as the writer does, it prints **2.663230528e−4 and 2.648783445e−4**. Those match my preview minima, 2.663231e−4 and 2.648783e−4. The writer's 1.732380e−4 for draw 1 is the bake minimum (state 1001101 in the order g, o, wA, reconnect, exchange, size, q, step −1 px), which RB42 did not compute. So the two minima measure different sinks and both are right. The 2.4e−7 gap from RB42's 2.660875587e−4 comes from the decimal literals and the f64 step. The row now records the f32 phase-step value.

**Resampling margin.** RB42 checked only the upscale direction (64→128 and 128→256). Its centre-based nearest, floor((x+0.5)·So/Sn), equals floor(x/2) on upscale, which is the same as round 2's corner rule. My upscale-only minimum is **1.470523e−2 for draw 1 and 1.428333e−2 for draw 2, equal to RB42's 1.470522954e−2 and 1.428332858e−2**. Round 2's 6.998654e−3 comes from the downscale direction with the top-left source pixel (2x). RB42's centre rule picks 2x+1 there, a tie it broke by flooring. Under the round-3 rule (all four phases plus box, both directions) draw 1's margin is 1.664525e−3 and the smallest over all eight draws is **3.307649e−4 (draw 6)**, 16.5 times the 2e−5 bound. All eight draws are still admitted with the same seeds and candidate counts, because the new rule only adds requirements.

### Draws (replayed, unchanged)

The eight draws are byte-identical to round 2: the same seeds (`0x1d3c9ad694ca0000` … `0x11c0cdf8a1642c94`), candidate counts (19,644, 5,214, 6,441, 16,393, 6,043, 13,450, 4,350, 37,307), values and orders. They are printed in full in the round-2 section below and in `~/.cache/p12c-1213/run-all.txt`. Only the resampling and path-step margins move.

| Margin (round 3) | Smallest | Draw |
|---|---:|---|
| Output change, 1,024 transitions per sink | 4.348569e−3 | 7 |
| Node change, classes 1–7 | 6.707544e−3 | 7 |
| Resolution against every resample, both directions | 3.307649e−4 | 6 |
| Lit-row column, phase steps (preview 6.387047e−5, draw 7. bake 6.440385e−5, draw 8) | 6.387047e−5 | 7 |
| Quantizer guests | 1.435231e−4 | 3 |
| Clamp guests | 7.841978e−2 | 7 |
| Reduced D writer | 2.439369e−4 | 5 |
| Third value | 5.684614e−3 | 5 |
| Executed path step | 3.304211e−3 | 5 |
| Endpoint effect | 3.319815e−2 | 3 |
| Case 6 witnesses inside (1e−5, 2e−5) | N 1.499999962e−5, D4 1.500546932e−5 | fixed |
| Case 7 pairwise reference change | 7.492652662e−5 | fixed |

### Measured: probe p12c-1213

**Source.** `~/.cache/p12c-1213/probe/src/main.rs`, SHA-256 `c93d4b922b987fcae356e07850281c544c7e44c5bcc197191d109019d64f4f44`. It is a copy of P12b's probe, which is untouched. Dependency-free Rust, no comments (`grep -c //` prints 0), its own SHA-256 (`sha256("abc")` = `ba7816bf…15ad`).

**Build and run.** `cargo build --release -j 3 --offline` with `TMPDIR` and `CARGO_TARGET_DIR` under `~/.cache/p12c-1213`. `p12probe all` took 927 s. Output `~/.cache/p12c-1213/run-all.txt`, SHA-256 `3a0133ab8823c79b0b199cd0bec20d47732b6cf06e506131e4ea577835ac2147`.

**What changed from P12b's probe.**
- **Admission:** the round-3 resampling rule, with per-sink phase minima and the round-2 and upscale-only gaps printed for reconciliation.
- **Gates:** each implementation runs the round-3 gate and then the round-2 gate. Round 2 has no case 3 at (1,0) and no cases 6–8. It runs the old inline control, checks neither handoff nor returned hash at dispatch, accepts extra channels, and checks no file digest on held bakes.
- **Route model:** a dispatch's trace is its completion, and a reuse has no new completion and cites its predecessor. W14 is remodelled as RB41 asks: its receipt follows cook-wide GPU work, so P12b's version, which always claimed the route under test, is gone.
- **Files:** an EXR model with a channel list, pixel types, data and a receipted digest.
- **New cases:** 4 (custody and the `colorSpaces` parse, modelled on export_request.rs:109–129), 6, 7 and 8.

`p12probe <name>` exits 0 when that implementation passes the round-3 gate and 1 when it fails. `p12probe r2:<name>` runs the round-2 gate. `p12probe all` exits 0 only if the reference and C2 pass and every wrong implementation fails.

| Implementation | Source | Round 3 | Round 2 | First round-3 failure (draw 1 where held) |
|---|---|---|---|---|
| reference | | pass, 3,184 compared deliveries, max f32 error N 2.0761e−6, D 1.6615e−6 | pass | none |
| W1–W13, W15–W23 | RB31, RB32 (P12, P12b) | fail | fail | unchanged in kind from round 2, for example W1 at the +1 px phase step (7.540e−2) and W23 on the walk |
| W14 receipt from cook-wide GPU work (remodelled) | RB31, RB41 §4 | fail | **pass** | case 8: N's receipt says gpu-plan, its trace host-kernel |
| R1 B whenever either weight is zero | RB41 §1 | fail | **pass** | case 3 at (1,0): not exactly port A |
| R2a guest flushes \|N\| < 2e−5 | RB41 §2 | fail | **pass** | case 6 preview: direct N off by 1.500e−5 |
| R2b writer flushes \|v\| < 2e−5 | RB41 §2 | fail | **pass** | case 6 bake: direct N off by 1.500e−5 |
| R3 weight key rounded to 0.005 | RB41 §3 | fail | **pass** | case 7 at f32(0.25125): reuse carries wA bits 0x3e8020c5, request 0x3e80a3d7 |
| R4a recorder infers N's route from cook | RB41 §4 | fail | **pass** | case 8: N's trace gpu-plan, receipt host-kernel |
| R4b completion, then a buffer 1 ulp away to D | RB41 §4 | fail | **pass** | first delivery: the next stage consumed bytes other than the completed plane |
| R5a wrong file digest on held bakes | RB41 §5 | fail | **pass** | bake first delivery: receipted SHA-256 differs from the closed file |
| R5b extra A channel on held bakes | RB41 §5 | fail | **pass** | bake first delivery: channels are not exactly R, G, B FLOAT |
| R5c wrong returned hash on never-reused dispatches | RB41 §5 | fail | **pass** | +1 px phase step: receipted returned hash differs |
| C1 weight key rounded to 1e−3 | brief | fail | **pass** | case 7 at f32(0.2503): reuse carries the bits of 0.25025 |
| C3 weight key rounded to binary16 | added | fail | **pass** | case 7 at f32(0.2503) |
| C2 A when wB is exactly 0, else blend | brief | pass (required) | pass | none: it is correct, see Answer |

**Result:** `p12probe all` exits 0: 34 of 34 wrong implementations fail round 3, while the reference and C2 pass on all eight draws. Twelve wrong implementations pass the round-2 gate: all nine from RB41, C1, C3 and W14 as remodelled. So the round-3 clauses are what fail them. Single-implementation exits (`single-exits.txt`) are `reference` 0, `R1-B-when-either-weight-zero` 1, `r2:R1-B-when-either-weight-zero` 0 and `C2-A-when-wB-zero-else-blend` 0.

### X67 (14)–(15) and RN1

- **(14) Range endpoints.** Inputs −0.5 and 1.5 on each port are fixed samples in the reserved cells and case 3. Weights 0 and 1 on each port are fixed samples in case 3 at (0,1) and (1,0). Case 6 is the one fixed near-tolerance witness, and errors that never exceed 1e−5 are declared uncredited. The held clause names the producer of every compared plane: N from the MN112 entry on the route under test, D from the host Switch blend (ops.rs:369–387), each output node passing its plane through (atomic/output.rs:15–18), and each file from the host EXR writer (image.rs:100–145, exr.rs:437–465).
- **(15) Border padding does not apply.** No node in G1–G4 reads a neighbouring pixel. The pixel processor, uniform, Switch blend and output nodes are pointwise, and matching extents skip resizing (input_resize.rs:77–86). So padding, edge repeat and reflection never enter a compared value. The resampling convention above is a model used only for admission, never a host operation.
- **(15) Tile boundaries.** The host's pixel processor splits work into whole rows (processor.rs:127, `par_chunks_mut(row_len)`), and every whole-plane comparison crosses every row. The kit may tile N on gpu-plan, so case 6 puts its two witness pixels on either side of x = S/2 and y = S/2. That is a boundary of every power-of-two tile grid up to S/2.
- **(15) Runner-observed provenance.** The held clause requires `obs.delivered_plane@1` and `obs.first_delivery@1` for every compared plane, including its F32 storage and producer, bound to sink, cook and attempt. It requires `obs.route_trace@1` and `obs.handoff@1` for N's completion and the bytes D consumed, and `obs.file_fields@1` on every closed bake. These are the names RN1 proposes for MN112 ([RN1:105](../RN1-runner-observables.md)). RN1 is a design, so these are unbuilt obligations, as X68 already says.

### MX1 class checklist (round 3)

| # | MX1 class | Closed by (row clause) or why not |
|---|---|---|
| 1 | Known fixtures admit a lookup | Held: post-freeze draws replayed from recorded values, eight independent draws. Cases 6 and 7 are fixed and are not trusted alone. |
| 2 | Key omits a dependency or weakens an identity | Held closed list and reuse bound to the full ordered port bytes. Case 7 forces weight-key collisions under the 0.005, 0.01, 1e−3 and binary16 grids, and exact weight bits are required on every dispatch and reuse. W1, W3, W4, W22, W23, R3, C1 and C3 fail. |
| 3 | Partial refresh or one direction skipped | Whole-plane comparison after every step. Phase steps of ±1, ±2 and ±3 px from six states. Resolution is checked in both directions against a pinned resampling convention with all four downscale phases. |
| 4 | Undo restores a colliding counter | The last class has a third value and a document Undo on both sinks. W6 fails. |
| 5 | History boundary or failed draft | Case 4 is now executable: a retained G1 file at the identical target name, refused before staging, keeps its SHA-256. Retry after a failed walk step is still open, because every walk edit is valid. |
| 6 | Damaged hit hidden by the mix | N is compared separately from D. Served bytes must hash to the predecessor's returned plane and to the bytes the next node consumed. R4b fails. |
| 7 | Legal edit with no effect | Admission: smallest output change 4.35e−3. Case 7's three weights differ pairwise by at least 7.49e−5. |
| 8 | Value on the rounding grid | Draw rules keep drawn values off the grids. Case 7 deliberately places weights in shared grid cells to force a collision. W7, W8, W11 and R3 fail. |
| 9 | Wrong arithmetic within tolerance, zero sign | Case 6 places N and D4 at about 1.5e−5, inside the band a flush guest or writer alters. Errors that never exceed 1e−5 are uncredited. R2a and R2b fail. Zero sign is unobservable here and uncredited. |
| 10 | Missing side, seam, endpoint or limit | Both weight endpoints (case 3), both input endpoints on both ports, zero total (case 4). Padding does not apply (pointwise), and case 6 crosses the midline tile boundary. R1 fails. |
| 11 | Declaration stands in for consumption | The verifier's ordered capture, a completion trace rather than a submission, and the hash of the bytes the next node consumed (`obs.route_trace`, `obs.handoff`). R4b fails. Unbuilt (X68 (4), RN1). |
| 12 | Guard ignores one identity | Dispatch: weight bits and the returned-plane hash are checked even if never reused. Reuse: sink, route, module, weight bits, ordered ports and bytes. W21, W22 and R5c fail. |
| 13 | Wrong sink, route or missing positive run | Both sinks on both routes. Case 8 requires fresh completions of N on kernel and N2 on GPU in one cold cook. W2, W12, W13, W14, W21 and R4a fail. |
| 14 | Payload agrees, header unchecked | Exactly R, G and B with pixel type FLOAT, plus the closed-file SHA-256, on every bake including hits. R5a and R5b fail. Other header attributes (compression, line order, windows) are still unchecked and uncredited. |
| 15 | Route absent from the declared surface | Both declared compute routes run separately, each traced by completion, with case 8 as the only exemption. The trace is unbuilt, so gpu-plan earns no credit until it exists. |
| 16 | Oracle outside the reviewed line | Oracle, draw rules, resampling convention, phase-step rounding, stamps, walk, admission, route rule, receipts and file profile are all in the row. |
| 17 | No replayable joint witness | All eight draws replay byte for byte, and the phase-step value is now a recorded f32. |
| 18 | Ambiguous expected behaviour or units | Resampling convention, the `colorSpaces` map syntax, output identifiers and each plane's producer are now stated. RB42's two margins are reconciled above. |
| 19 | Fixtures cannot separate algorithms | Case 3 at (1,0), case 6 and case 7 separate R1, R2a, R2b, R3, C1 and C3 from the reference, and C2 stays inseparable because it is correct. |

### Capability trace (round 3)

Unchanged from round 2 except for the bake contract. The falsifiable test now includes case 3 at (1,0), which returns exactly −0.5 and 1.5 by half, and case 6, which gives 1.5e−5 within 1e−5 in the raw float file. The null is still a pass-through that leaves D = (1−q)h + qX.

### Validation (from plugins-home, `tools/xtask/target/debug/xtask`, scratch `~/.cache/p12c-1213/copy/plan/`)

- **Hash.** `joins docs --hash materialcraft MN112 <copy>/joins` prints `401d830f1b2cc796` with the row installed in the copy, and the same for the deliverable folder.
- **Report.** With the row and manifest installed, `joins docs <copy>/joins` exits 0. Against the baseline report of the unmodified copy it differs only in five MaterialCraft seam counts, the same as round 2: MC-08 12→13, MC-13 2→3, MC-17 28→29, MC-21 4→5 and MC-22 3→4.
- **Gates without reviews.** `joins docs --gates materialcraft <copy>/joins` exits 1 and names RB62 and RB63 as missing on both gate lines.
- **Gates with stand-ins.** With two stand-ins in `<copy>/work/` containing `accept 401d830f1b2cc796`, it exits 0 and lists MG1/MC-R1 and MG2/MC-R1. The stand-ins and their folder were then deleted.
- **Seams.** `xtask seams <copy>/joins ..` prints `seams 780 verified`.
- **Rest of the file.** Every line of `materialcraft.tsv` other than 40 is byte-identical to round 2, and on line 40 only columns 10 (acceptance) and 12 (evidence) differ.

### Not verified

- No MaterialCraft cook, export, decode, GPU dispatch or cache ran. Host facts are source reads at 66008fcf601f with `git --no-lazy-fetch show`.
- That a pixel processor can express c1 + (c2 − c1) floor(2u) with f32 constants is assumed from the round-2 operations (sub, mul, add, floor, arithmetic.rs:97–110). The probe computes it in f32 and finds the right half equal to f32(c2). The row compares against the verifier's capture of the stored inputs, so an ulp difference would not matter.
- That `file.export` with two outputs writes two files named by identifier comes from file_cmds.rs:464–487. It was not run.
- The completion trace, handoff capture, reuse and route receipts, guest echo and test-only kit switch do not exist in the clean kit. They are row obligations, unbuilt. RN1 names them and has not been built either.
- The probe models a recorder and receipts. It does not model a host that forges the runner's own records (RN1's trust boundary).
- The probe models case 4 and the `colorSpaces` parse, not the host commands. It does not model case 5 (rebuild), which is unchanged.

### For the lead

1. **Exception.** The brief's "A when wB is exactly 0" guest is correct, and the probe requires it to pass. If a different guest was meant, name it and I can add it.
2. **Route mechanism.** Gpu-plan credit now depends on `obs.route_trace@1` and `obs.handoff@1` (RN1). That is the X68 read-capture widening P12b asked for, now with RN1's names.
3. **Seams.** RB41's seam repair is unchanged and still the lead's: register `graph.wire.swap` and `graph.connect`, and give MC-22 the `set_param` symbol. These are installed-joins edits.
4. **Reviews.** RB62 and RB63 might check four things:
   - whether case 8's N2 is a legal second placement fed twice from D,
   - whether the case 6 witness survives the kit's GPU arithmetic within 1e−5,
   - whether case 7's ladder misses a plausible key coarsening,
   - whether the resampling convention admits a host resampler the row did not list.

---

## Round 2 · 13 December 2026, 18:43–19:02 UTC

Writer P12b (Opus High). Design only. No MaterialCraft build, guest, GPU, cache, editor or EXR decoder ran. Round 1 follows unchanged below for history. Where the two disagree, round 2 wins.

### Answer

**Yes.** Every wrong implementation and executability defect named by RB31 and RB32 is now closed by a clause in the row.

- **Row:** MN112 is revised to hash **`7c7e194bb258e184`**. Only line 40 of `materialcraft.tsv` changes: the seams, acceptance and evidence columns. Status stays `paper+converted`.
- **Grammar:** the acceptance has 7 clauses. That is 5 cases, 1 held clause and a final `null:`, with one `=>` in each case and held clause, 16,786 characters long.
- **Manifest:** MG1/MC-R1 and MG2/MC-R1 now name `RB41-mc-review.md` and `RB42-mc-review.md`.
- **Route credit:** the route needs a runner mechanism, and the row now requires one. Each credited route runs the whole gate on both sinks. The runner traces N's execution itself at the kit dispatch boundary, so a host-reported route cannot earn GPU credit alone. That trace is not one of the six X68 mechanisms as written. The nearest is mechanism (4), read capture, which captures the input handed to an entry. It needs to capture the executing route at the same handoff. Until the trace exists, every gpu-plan step fails closed, so `gpu-plan` earns no credit (decision for the lead below).

**The decision-changing observation holds (measured).** All eight admitted draws are printed in full below. On every one of them the held run rejects:
- the host that claims gpu-plan but runs host-kernel (W12),
- the guest that clamps its inputs (W15),
- the stale-swap cache (W3 and W23).

The reference passes on every draw.

### What changed, finding by finding

| Finding | Clause that now closes it |
|---|---|
| RB31 route: gpu-plan claimed, host-kernel run | Held: "The runner runs the whole procedure once per credited route". Every N dispatch has a route receipt and a runner trace at the kit dispatch boundary, never a setting, a toggle or the graph-wide counts (material_bake.rs:116-119). On gpu-plan, a host-kernel execution or a declined plan fails the step. Each gpu-plan sink also runs a control: a test-only kit switch withholds N's plan alone while the other nodes stay on GPU, and N's receipt and trace must say host-kernel. Measured: W12, W13 and W14 fail on 8 of 8 draws. |
| RB31 clamping guest | Held: reserved cells 0–3 put the stamps −0.5/1.5 on port A's source (−0.5, 1.5, −0.5, 1.5) and port B's source (−0.5, 1.5, 1.5, −0.5). Port A gets them through a masked Switch S_A (blend.rs:64-107), and genB and genC carry them inside their own functions. The cells are kept off the lit row. Admission is by effect: N_ref and D_ref are below −2e-5 in cell 0 and above 1+2e-5 in cell 1 in every state on the executed path. Clamp guests (both inputs, A only, B only, output) must miss. New case 3 does the same with exact quadrant values on both sinks and also writes them to the raw float file. Measured: W15, W16 and W17 fail on 8 of 8 draws, and the smallest clamp gap is 7.84e-2. |
| RB31 weight clamp; RB31 six-input product | The weight domain is stated: each weight in [0,1] with a positive total. Wider weights are uncredited. MC-R1 credits the two-input subset, and inputs 3–6 are uncredited. Case 3 adds one zero weight (0 and 1), which must return port B exactly. |
| RB31 direct-output half staging | Case 2 adds a second direct bake at 0.3 and 0.7: 0.915625 at (0,0), against 0.91552734375 in binary16. Admission requires a binary16 or 8-bit D writer to miss D_ref on bake. Measured: W18 fails case 2, and W19 and W20 fail on 8 of 8 draws. The smallest reduced-writer gap is 2.439e-4. |
| RB31 reconnect follows source role | Class 5 replaces the genB link at whichever port it currently feeds, through `graph.connect` with `toPort` (connection_commands.rs:22-58). Its return does the reverse. After every edit, Undo and return step, the runner asserts the named edges into N. Classes 5 and 6 commute under this convention. |
| RB31 swap directions | Class 6's return is a second `graph.wire.swap` (wire_cmds.rs:80-104). The last class is never 6, so the return is never an Undo. |
| RB31 Undo of bake size | Class 7 has no third value. Bake size is the export request (export_request.rs:52-58) applied to a temporary copy (material_options.rs:91-112), so it is never undone. The order is redrawn until its last class is pA, g, o, wA or q, which have a third value and a document Undo on both sinks. |
| RB31 capture | Bake captures N from the same cook, before material_options.rs:134-143 clears non-output images, including on a hit. Preview reads the float planes before display conversion (session.rs:572-583). Every export goes to a fresh empty folder (file_cmds.rs:499-515 refuses an existing file). Refusal is checked into both an empty folder and one holding a prior file, with the node-specific error. |
| RB31 EXR is RGB F32 | Cases 2 and 3 and the held bake require exactly R, G and B as 32-bit float (formats/src/image.rs:100-145, craft-image-codecs exr.rs:437-465 at craft-libs 038a272f9c08). The three channels must be equal at every pixel and at the current extent before they are collapsed. The file SHA-256 is recomputed on every bake. |
| RB31 X67 (4) replay | No increment is drawn: pA, pA' and pA'' are drawn directly. pA' is at circular distance at least 0.1 from pA, and pA'' at least 0.05 from both. |
| RB31 and RB32 X67 (9)–(10) | The six phase steps (±1, ±2, ±3 px) run at the current size from the baseline and from the five covering-array states 1111110, 1110001, 1001101, 0101011 and 0010110, in order (g,o,wA,reconnect,exchange,size,q). Each is admitted only if it changes N_ref and D_ref by more than 2e-5 in every column of the lit row y = S/2. The first delivery is compared at each state and after each restore. Faults that depend on three or more classes, or on edit adjacency, are uncredited. A scratch check confirms all four value pairs for all 21 column pairs. |
| RB31 and RB32 X67 (11), (13) | The credited input range is [−0.5,1.5] on each port. Its endpoints are fixed samples, admitted by effect after storage (row above). |
| RB31 and RB32 X67 (12) | The last class has a third value. The return pass skips classes already at baseline. Every executed path step, including returns, must change D_ref by more than 2e-5, and N_ref too except for q, with class 7 judged by the resample rule. |
| RB31 X66 receipts | On every dispatch, the receipt hash, the guest echo and the verifier's ordered capture must agree. A reuse names a cold predecessor that dispatched on the same sink and route with the same module digest and weight bits. Its input hash must equal the current one and its returned-plane hash must equal the served bytes. A missing, substituted or cross-sink predecessor fails. Measured: W21 (cross-sink predecessor) and W22 (cache blind to the weights) fail on 8 of 8 draws. |
| RB31 seams | Added MC-08, MC-13, MC-17, MC-21 and MC-22. MC-07 is not counted. MC-22's symbol in `joins/seams.tsv` still reads `move_nodes`. The evidence column says it should read `set_param` (node_cmds.rs:28-34,158-209). Fixing the symbol is an installed-joins edit and is left to the lead. |
| RB31 arithmetic order | Each route may use any floating-point order within 1e-5. Measured on the f32 host model, the largest reference error over 3,184 compared deliveries is 2.08e-6 for N and 1.66e-6 for D. |
| RB32 transition count | The row now says "8 x 2^7 = 1,024 per sink, 2,048 over both sinks". |
| RB32 binary16 reproducibility | The binary16 guest is pinned. Both inputs and both weights are rounded to binary16, and the mean of those values is rounded to binary16. The probe's admission uses exactly that guest. |

### Feasibility witness (measured, all eight draws)

These are printed by `p12probe all`. Every value is an f32 in shortest round-trip form, so the print is exact. `candidates` counts both draw-rule and admission rejections. The narrower h and q ranges and the lit-row rule raise it to 4,350–37,307 per admitted draw. The order lists the class applied at each step.

```text
draw 1 seed 0x1d3c9ad694ca0000 candidates 19644
  aA 4.558253 bA 5.277321 pA 0.38902676 pA' 0.018744484 pA'' 0.82348347
  g [0.13076054, 0.42135426, 0.5359257] o [0.2724124, 0.38579044, 0.49850184] wA [0.857856, 0.18734609, 0.25574276] wB 0.321365
  genB a 4.921747 b 2.411462 p 0.29293618  genC a 2.5032701 b 3.8712144 p 0.87646693
  h 0.50295794 q [0.6139212, 0.78145224, 0.669337]
  order ["wA", "resolution", "q", "g", "phiA", "swapAB", "reconnectB", "o"]
  transitions per sink 1024 (both sinks 2048) min output change 1.097489e-2 at Preview state 10000010 + o min node change 1.787671e-2
  min resample gap 6.998654e-3 min lit-row column 1.732380e-4 at Bake state 01001011 step -1 px min quantizer gap 4.335523e-4 min clamp gap 1.362616e-1 min reduced-writer gap 2.440949e-4 min third gap 3.219253e-2 min path step 9.979753e-3 min endpoint effect 1.127792e-1
draw 2 seed 0xabb7307b4f5bfb2f candidates 5214
  aA 2.0698113 bA 5.8317447 pA 0.96479005 pA' 0.55928767 pA'' 0.20709077
  g [0.786085, 0.54200554, 0.18908688] o [0.4219106, 0.28551745, 0.6828537] wA [0.38187224, 0.76711214, 0.8692573] wB 0.49653575
  genB a 4.2965007 b 4.7750807 p 0.14860289  genC a 2.2614455 b 5.5259485 p 0.5741121
  h 0.46272796 q [0.62688005, 0.78701246, 0.5527388]
  order ["o", "q", "reconnectB", "swapAB", "phiA", "g", "resolution", "wA"]
  transitions per sink 1024 (both sinks 2048) min output change 1.716615e-2 at Preview state 10001100 + g min node change 2.738346e-2
  min resample gap 5.308316e-3 min lit-row column 1.566383e-4 at Bake state 00010101 step +3 px min quantizer gap 4.492818e-4 min clamp gap 2.173661e-1 min reduced-writer gap 3.081405e-4 min third gap 4.625608e-2 min path step 1.444437e-2 min endpoint effect 1.129731e-1
draw 3 seed 0xbe85f82585e8739d candidates 6441
  aA 5.379702 bA 2.0807643 pA 0.5112862 pA' 0.86984575 pA'' 0.17236032
  g [0.43435952, 0.27305427, 0.8708849] o [0.20735763, 0.3266068, 0.6961553] wA [0.4044968, 0.5364257, 0.26741028] wB 0.7742835
  genB a 5.0790877 b 1.6270183 p 0.4140961  genC a 4.043753 b 3.3086042 p 0.2699553
  h 0.5966269 q [0.5743294, 0.71245104, 0.6262185]
  order ["phiA", "q", "swapAB", "reconnectB", "wA", "resolution", "g", "o"]
  transitions per sink 1024 (both sinks 2048) min output change 6.591917e-3 at Preview state 00000000 + g min node change 1.147759e-2
  min resample gap 4.786856e-3 min lit-row column 1.915575e-4 at Bake state 00101110 step -2 px min quantizer gap 1.435231e-4 min clamp gap 1.715743e-1 min reduced-writer gap 2.440924e-4 min third gap 1.130565e-1 min path step 9.534164e-3 min endpoint effect 3.319815e-2
draw 4 seed 0xe88854b3e91ddc9e candidates 16393
  aA 6.1725507 bA 1.9826834 pA 0.85989714 pA' 0.25804102 pA'' 0.006363376
  g [0.73292685, 0.14919527, 0.45584127] o [0.5529884, 0.20060688, 0.68814456] wA [0.6270655, 0.87420815, 0.4239664] wB 0.5239671
  genB a 6.3347125 b 3.02011 p 0.36270574  genC a 2.443717 b 5.359073 p 0.69707465
  h 0.5278246 q [0.7419959, 0.5794834, 0.6572065]
  order ["g", "swapAB", "resolution", "wA", "reconnectB", "o", "q", "phiA"]
  transitions per sink 1024 (both sinks 2048) min output change 2.542977e-2 at Preview state 11001100 + g min node change 4.388352e-2
  min resample gap 5.931031e-3 min lit-row column 8.294431e-5 at Bake state 01001011 step +2 px min quantizer gap 4.646798e-4 min clamp gap 2.276074e-1 min reduced-writer gap 2.441380e-4 min third gap 5.085238e-2 min path step 1.153918e-2 min endpoint effect 6.778269e-2
draw 5 seed 0x5ef840e879853d19 candidates 6043
  aA 4.060024 bA 2.330984 pA 0.6065473 pA' 0.23851706 pA'' 0.4643242
  g [0.36906293, 0.6358134, 0.102309324] o [0.31929675, 0.66788614, 0.3711945] wA [0.71337306, 0.8473219, 0.21150865] wB 0.35597605
  genB a 3.5327687 b 2.294615 p 0.38001958  genC a 2.6393554 b 3.6706855 p 0.0071235034
  h 0.42642197 q [0.7833582, 0.5823626, 0.66691065]
  order ["swapAB", "reconnectB", "resolution", "q", "g", "wA", "phiA", "o"]
  transitions per sink 1024 (both sinks 2048) min output change 1.467374e-2 at Preview state 11001000 + g min node change 2.519691e-2
  min resample gap 2.377437e-3 min lit-row column 1.898710e-4 at Preview state 01111101 step +2 px min quantizer gap 4.377014e-4 min clamp gap 1.664452e-1 min reduced-writer gap 2.439369e-4 min third gap 5.684614e-3 min path step 5.684614e-3 min endpoint effect 5.163365e-2
draw 6 seed 0x00dbd840aaa40b2f candidates 13450
  aA 6.463371 bA 5.7595577 pA 0.9709056 pA' 0.512281 pA'' 0.59134525
  g [0.22051592, 0.4027659, 0.7322517] o [0.70720345, 0.5314344, 0.30861214] wA [0.87321806, 0.39786285, 0.6144569] wB 0.50280595
  genB a 4.581922 b 2.7429194 p 0.14404517  genC a 6.1541653 b 6.2614074 p 0.03824087
  h 0.4106685 q [0.590669, 0.79442936, 0.7370292]
  order ["phiA", "q", "swapAB", "g", "resolution", "o", "reconnectB", "wA"]
  transitions per sink 1024 (both sinks 2048) min output change 2.090430e-2 at Preview state 10000100 + g min node change 3.539090e-2
  min resample gap 5.388111e-3 min lit-row column 7.398039e-5 at Bake state 00010101 step -2 px min quantizer gap 4.160829e-4 min clamp gap 1.827025e-1 min reduced-writer gap 3.918813e-4 min third gap 1.344632e-1 min path step 1.032085e-2 min endpoint effect 5.410282e-2
```

**Smallest margins over the eight draws.** The tolerance is 1e-5 and the admission bound is 2e-5.

| Margin | Smallest | Draw |
|---|---:|---|
| Output change, 1,024 transitions per sink | 4.348569e-3 | 7 |
| Node change, classes 1–7 | 6.707544e-3 | 7 |
| Resolution against nearest and bilinear or box resample | 2.377437e-3 | 5 |
| Lit-row column, phase steps from baseline and five states | 6.387047e-5 | 7 |
| Quantizer guests (binary16, 0.01, 0.005, equal weights) | 1.435231e-4 | 3 |
| Clamp guests | 7.841978e-2 | 7 |
| Reduced D writer (binary16, 8-bit) | 2.439369e-4 | 5 |
| Third value against both earlier values | 5.684614e-3 | 5 |
| Executed path step (walk, Undo, third value, return pass) | 5.308179e-3 | 7 |
| Endpoint effect after storage | 3.319815e-2 | 3 |

The lit-row margin is the narrowest, 3.2 times the bound. A single row can cross a kink almost symmetrically, so admission rejects most candidates on this rule.

### Measured: probe p12b-1213

**Source.** A copy of the round 1 probe was rewritten at `~/.cache/p12b-1213/probe/src/main.rs`, SHA-256 `c78c8a155df798479410a2b83020c527bffba9f5e69812da4e5576207ae368e1`. The round 1 original is untouched. The probe is dependency-free Rust with its own SHA-256 (`sha256("abc")` checks) and has no comments.

**Build and run.** It was built with `cargo build --release -j 3 --offline` under scratch `CARGO_TARGET_DIR` and `TMPDIR`. `p12probe all` takes 70 s.

**Outputs.**
- `~/.cache/p12b-1213/run-all.txt` (draws and summary), SHA-256 `c3c855bf…76ad7de`.
- `~/.cache/p12b-1213/run-detail.txt` (draw 1, up to twelve failing steps per implementation), SHA-256 `02d7a841…8734875`.

**What it models.**
- **Reference:** the row's f64 reference with the stamps.
- **Host:** a model in f32, with the Switch blend via `mul_add`.
- **Kit cache:** content-keyed, scoped to sink and executed route.
- **Evidence:** receipts, a verifier log of cold predecessors, and an independent route trace.
- **Procedure:** both routes, both sinks, the covering-array phase steps, the walk, Undo, third value and return pass, and the fixture cases 2 and 3.

`p12probe <name>` exits 0 when that implementation passes the gate and 1 when it fails. `p12probe all` exits 0 only if the reference passes and every wrong implementation fails. It did: exit 0, 23 of 23.

| Implementation | Fixtures | Held, draws failing | First held failure (draw 1) |
|---|---|---:|---|
| reference | pass | 0 of 8 | 3,184 compared deliveries |
| W1 upstream IDs | pass | 8 | phase step +1 px from baseline |
| W2 bake reuses preview | pass | 8 | bake first delivery after restore |
| W3 stale swap, unordered upstream IDs | pass | 8 | phase step +1 px |
| W4 upstream sizes | pass | 8 | phase step +1 px |
| W5 lagging first delivery | pass | 8 | restore after step |
| W6 revision counter | pass | 8 | phase step −1 px |
| W7 binary16 guest | fail (case 2 at 0.3/0.7) | 8 | first delivery |
| W8, W11 weight grids 0.005, 0.01 | pass | 8 | first delivery |
| W9 equal weights | fail | 8 | first delivery |
| W10 first input only | fail | 8 | first delivery |
| **W12 claims gpu-plan, runs host-kernel** | pass | **8** | gpu-plan first delivery: trace shows host-kernel |
| W13 silent kernel fallback | pass | 8 | gpu-plan first delivery: trace shows host-kernel |
| W14 route from graph-wide counts | pass | 8 | gpu-plan route control: receipt gpu-plan, trace host-kernel |
| **W15 clamps both inputs** | fail (case 3) | **8** | first delivery, 0.5 at reserved cells |
| W16 clamps port A only | fail (case 3) | 8 | first delivery |
| W17 clamps node output | fail (case 3) | 8 | first delivery |
| W18 half staging, direct bake only | fail (case 2 at 0.3/0.7) | 0 | none, since no held bake is direct |
| W19 bake writer binary16 | fail | 8 | bake first delivery, D off by 2.443e-4 |
| W20 bake writer 8-bit | fail | 8 | bake first delivery |
| W21 cross-sink predecessor | pass | 8 | bake walk wA: cold predecessor is on preview |
| W22 cache blind to weights | pass | 8 | walk wA |
| **W23 stale swap, unordered port contents** | pass | **8** | walk step: a covering state with the exchange applied left the swapped plane cached. Detail shows `walk swapAB` failing on both sinks. |

W23 is RB31's purest stale-swap shape. Its key covers the module, the weights, the extent and the two port contents as an unordered pair. It fails only where the exchange matters, and it fails on every draw.

### MX1 class checklist (round 2)

| # | MX1 class | Closed by (row clause) or why not |
|---|---|---|
| 1 | Known fixtures admit a lookup | Held: draws made after freeze, replayed from recorded values, eight independent draws. The fixtures are not trusted alone. |
| 2 | Key omits a dependency | Closed list of eight classes, a seeded walk and reuse bound to the full current port bytes. W1, W3, W4, W22 and W23 fail. Exposed parameters and graph inputs are held and uncredited. |
| 3 | Partial refresh or one direction skipped | Whole-plane comparison after every step. Lit-row phase steps of ±1, ±2 and ±3 px from the baseline and five covering states. Resolution up and down. Reconnect and exchange each run forward and back by command. |
| 4 | Undo restores a colliding counter | The last class always has a third value and a document Undo on both sinks. W6 fails. |
| 5 | History boundary or failed draft poisons | Refusal into an empty folder and into an existing file leaves the prior bytes unchanged. Retry after a failed walk step is still open: every walk edit is valid by design. |
| 6 | Damaged hit hidden by the mix | N is compared separately from D. q ≥ 0.55 keeps N visible in D. Served bytes must hash to the predecessor's returned plane. |
| 7 | Legal edit with no effect | Every transition and every executed path step must change the output by more than 2e-5 (smallest 4.35e-3). |
| 8 | Value on the rounding grid | The 0.005 and binary16 rules. The binary16, 0.01, 0.005 and equal-weight guests must miss. W7, W8, W9 and W11 fail. |
| 9 | Wrong arithmetic within tolerance, zero sign | 1e-5 against the smallest quantizer gap of 1.44e-4. The reference f32 error is 2.1e-6. Any order is allowed per route. Zero sign is unobservable here and uncredited. Case 3's 0 quadrant is compared by value. |
| 10 | Missing side, seam or limit | N has no spatial reach. Limits tested: zero total weight (case 4), one zero weight (case 3), and the range endpoints −0.5 and 1.5 on both ports (case 3 and the reserved cells). |
| 11 | Declaration stands in for consumption | The verifier's own ordered capture of the input and returned planes, a guest echo and a runner route trace. Bake N is captured in the same cook. These are row obligations, unbuilt (X68 (4)). |
| 12 | Guard ignores one identity | The reuse receipt binds sink, route, module, weight bits, both ports in order and returned bytes. W21 and W22 fail. |
| 13 | Wrong sink or missing positive run | Both sinks on both routes, restored, primed and warm-checked. A cross-sink predecessor fails. W2 and W21 fail. |
| 14 | Payload agrees, header unchecked | Exactly R, G and B, each 32-bit float, equal and at the current extent, with a SHA-256 for every file. Other header fields, such as compression and channel names beyond R, G and B, are unchecked. |
| 15 | Gate route absent from the declared surface | **Closed in the row.** Each route runs separately with an independent trace, a fail-closed fallback and a forced-fallback control. W12, W13 and W14 fail. The trace itself is unbuilt (see Answer). |
| 16 | Oracle outside the reviewed line | Oracle, draw rules, stamps, closed list, walk, admission, route rule and receipts are all inline in the row. |
| 17 | No replayable joint witness | All eight draws are printed exactly above. pA' is drawn directly. |
| 18 | Ambiguous expected behaviour or units | One f64 formula with absolute tolerance 1e-5. The binary16 guest is pinned, the EXR channel set is named and the weight domain is stated. |
| 19 | Fixtures cannot separate algorithms | Cases 2 and 3 separate the equal-weight, first-input, clamp and half-staging guests by at least 1.95e-4. |

### Capability trace (round 2)

- **Source evidence → user workflow.** Paper MN112, the "BW Average Blending" listing. A user averages two material maps by weight inside a graph, previews the result and bakes the height map. Only the two-input subset is credited.
- **SDK operations.** `material.node` and `g.mix`.
- **App seams.** plugins-materialcraft 66008fcf601f:
  - cook: node_execution.rs:511 (MC-03), keyed at :269-299,
  - export: material_bake.rs:102-119 (MC-13), file_cmds.rs (MC-06) and export_request.rs (MC-21),
  - output list: graph_output.rs (MC-17),
  - Undo: document_history.rs (MC-08),
  - parameter edits: set_param (MC-22).
- **Permission family.** None.
- **Falsifiable test and null.** Case 2 gives 0.9296875 at (0,0) of the 128 px EXR. Case 3 gives −0.5 and 1.5 in the stored file. The held walk runs on both sinks and both routes. Null: a pass-through leaves D = (1−q)h + qX.

### Validation (from plugins-home, `tools/xtask/target/debug/xtask`, scratch `~/.cache/p12b-1213/copy/plan/`)

- **Hash.** `joins docs --hash materialcraft MN112` prints `7c7e194bb258e184` on both the work folder and the scratch copy.
- **Report.** With the row and manifest installed in the copy, `joins docs <copy>/joins` exits 0. The report differs from the baseline only in five MaterialCraft seam counts: MC-08 12→13, MC-13 2→3, MC-17 28→29, MC-21 4→5 and MC-22 3→4.
- **Gates without reviews.** `joins docs --gates materialcraft <copy>/joins` exits 1. It names RB41 and RB42 as missing on both gate lines.
- **Gates with stand-ins.** With two stand-ins containing `accept 7c7e194bb258e184`, it exits 0 and lists MG1/MC-R1 and MG2/MC-R1. The stand-ins and their folder were then deleted.

### Not verified

- No MaterialCraft cook, export, decode, GPU dispatch or cache ran. The host facts are source reads at 66008fcf601f.
- Three host behaviours are read from source but not observed:
  - that masked Switch blends with weight 0 or 1 return either input exactly,
  - that the pixel processor keeps −0.5 and 1.5 at F32 (processor.rs:7-28 has no clamp),
  - that graph.connect with an explicit `toPort` replaces the link into an occupied port.
- **Route trace, receipts and switch.** The runner route trace, the kit reuse and route receipts, the guest echo and the test-only kit switch for the control do not exist in the clean kit 7c9c70be34e1. They are row obligations. Until they exist the gate cannot pass on gpu-plan, by design.
- **Probe scope.** The probe models route faults by what each host reports and what the trace sees. It does not model a host that forges the kit trace. The kit owns the trace, so such a host must break the kit first.
- **Probe output.** The probe prints up to twelve failing steps per implementation for draw 1, not all of them.

### For the lead

1. **Route mechanism.** Gpu-plan credit now depends on a runner trace at the kit dispatch boundary. X68 mechanism (4), read capture, could own it if widened from "what input reached the entry" to "which route executed it". Otherwise it needs its own X68 item. This is a ledger decision.
2. **Seams.** In `joins/seams.tsv`, MC-22's symbol should read `fn set_param` or similar (node_cmds.rs:28-34,158-209). Add two seams the walk uses: `graph.wire.swap` (wire_cmds.rs:80-104) and `graph.connect` (connection_commands.rs:22-58). These are installed-joins edits. This row names them only in evidence.
3. **Reviews.** RB41 and RB42 should check four things:
   - the stamp construction through S_A,
   - the lit-row admission rate,
   - whether the forced-fallback control can be built on the kit,
   - whether W18 needs a held direct bake beyond the case 2 fixture.

---

## Round 1 · 13 December 2026, 18:17–18:45 UTC

Writer P12 (Opus Medium). Design only. No MaterialCraft build, guest or export ran. Superseded where round 2 differs.

### Answer

**Yes.** The X66 and X67 template carries over to a node-graph host. MN112 (BW Average Blending, a weighted average of two image inputs) is converted. Its output feeds a host blend node and an output node, and the row checks both the preview sink and the bake sink.

- The row is in `materialcraft.tsv`. Only line MN112 changes: acceptance, status (`paper+converted`) and an appended evidence note. Seams, operations, scopes and the other columns are unchanged.
- Row hash: **`830abc3bcf1cc720`**.
- Proposed gates: **MG1/MC-R1** (preview) and **MG2/MC-R1** (bake). Both are in `gates-materialcraft.tsv` and name `RB31-mc-review.md` and `RB32-mc-review.md`. Neither review exists yet.
- Nothing is installed.

One finding changes the P4 question. **On this host, the cache that keys on upstream IDs is not the host's own cache. It is the plugin entry's cache, if the kit lets it be one** (source, below). The host's node key chains upstream *result keys*, so it does not have the brief's hard counterexample for native nodes. But that key has no module digest. It is a 64-bit `DefaultHasher`, and a hit on it issues no receipt. The row therefore forbids serving the plugin node from the host key without a kit reuse receipt. It also adds a rebuild case.

### Which row and why

MN112 is in the study's 100-ID sample (row 50 of `joins/materialcraft.tsv`). It adds a custom node, a blend, whose output must feed further graph nodes and a preview. Its old acceptance asked for 0.5 from blending 0 and 1 at equal weights, and for refusal of a zero denominator. Two other candidates were considered and rejected:
- **MN141**, a normal-map directional mask: it needs a tangent basis and mesh input. That adds a scene sink this row does not need.
- **MN145**, a ten-mask blend: it has the same cache shape with more ports, and 16-bit storage would add a quantizer.

With a two-port average, the reference is one exact formula. Port order (swap) and port source (reconnect) are therefore both observable.

### Host trace at plugins-materialcraft 66008fcf601f (source, read with `git --no-lazy-fetch show`)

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

#### Hard counterexample, decided

1. **Keying on the node's own parameters and upstream node IDs.** Native nodes don't have it (source, row 2 above). A plugin entry cache built that way would have it, because the kit decides the plugin's reuse. The row closes it in three ways. Walk classes 1–3 are edits one and two nodes upstream that keep every node ID and every size. Every reuse binds the SHA-256 of the full current port bytes. And a host-cache hit with no kit receipt fails. **Measured in the probe:** W1 fails on `walk phiA`, `walk o` and `walk g` on both sinks. It also fails on the phase witnesses.
2. **Reusing the preview-resolution result for the bake.** The host's key includes `(w, h)`, so the host itself does not do this. An adapter could. The row puts the baseline bake at 128 px and the preview at 64 px. The bake's first delivery after restore is compared at full size, and the resolution class must beat nearest and bilinear resampling of the old reference. **Measured:** W2 fails at `Bake first delivery after restore` (node plane off by 5.566e-2).

### The three graph decisions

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

### Feasibility witness (measured, probe draw 1)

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

### Measured: probe p12-1213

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

### MX1 class checklist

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

### Capability trace

| Source evidence → user workflow | SDK operation | App seam (plugins-materialcraft 66008fcf601f) | Permission | Falsifiable test and null |
|---|---|---|---|---|
| paper MN112, plugin listing "BW Average Blending", cited in the study's evidence column. Workflow: average two material maps by weight inside a graph, see it in the 2D preview, then export the map. | `material.node`, `g.mix` | `crates/eval/src/node_execution.rs:511` built-in cook attach point (apps/materialcraft.md §4), keyed at `:269-299`. Export through `crates/engine/src/material_bake.rs:102` `export_to` and `file_cmds.rs` `encode_outputs`. Seams MC-03, MC-05, MC-06, MC-25. | none | Case 2: 0.9296875 at (0,0) of the 128 px EXR. The held walk on both sinks. Null: a pass-through leaves D = (1−q)h + qX. |

### Validation

Run from `plugins-home` with `tools/xtask/target/debug/xtask`. The scratch copy of `plan/joins` and `plan/gates` is in `~/.cache/p12-1213/copy/plan/`.

- **Grammar.** `joins docs <copy>/joins` without the manifest fails only on "converted rows need a gate manifest". The row grammar is accepted: 5 semicolons give 6 clauses, 4 cases and 1 held each have one `=>`, and `null:` comes last.
- **Report.** With `gates/materialcraft.tsv` in the copy, `joins docs <copy>/joins` exits 0. Its report is byte-identical to the baseline report of the installed tree, including the materialcraft line (100, 76 paper, 83 shapes, 0 repeated nulls).
- **Gates without reviews.** `joins docs --gates materialcraft <copy>/joins` exits 1, naming the two missing reviews for both gate lines.
- **Gates with stand-ins.** With two stand-in files in `<copy>/work/` containing `accept 830abc3bcf1cc720`, it exits 0 and lists MG1/MC-R1 and MG2/MC-R1. The stand-ins and the `work/` folder were deleted afterwards.
- **Hash.** `joins docs --hash materialcraft MN112 <copy>/joins` prints `830abc3bcf1cc720`.

### Not verified

- No MaterialCraft cook, export or EXR decode ran. Every host behaviour above is read from source at 66008fcf601f.
- Three host behaviours are assumed from source, not observed:
  - That `file.export` with `colorSpaces raw` and depth 32 writes the grey F32 values unchanged comes from its help text at `file_cmds.rs:41`.
  - That a single-channel EXR results for a grey output is unverified.
  - The size behaviour of input-free generators under `size` comes from source comments at `material_options.rs:106` and `size_mode.rs` defaults.
- The probe's host model uses f32 arithmetic in a plausible order. The real pixel processor may fuse or reorder operations. The tolerance margin (smallest admitted gap 1.44e-4 against 1e-5) leaves room, but the order is not pinned.
- The kit reuse receipt, guest echo and route receipt are row obligations. The clean kit at 7c9c70be34e1 has none of them (X68 mechanisms 3 and 4 are unbuilt).
- The probe does not separate draw-rule rejections from admission rejections. Candidate counts per admitted draw ranged from 44 to 3,073.

### For the lead

- **Seams.** Seams are unchanged under the P10 rule (product needs only, never drop). The walk relies on MC-07 (`edit_links`), MC-08 (history), MC-13, MC-17 and MC-21 (export) and MC-22 (`set_param`). These are product needs of any placed node, and adding them is the lead's call.
- **Kit and adapter.** The host's node key omits the module digest, and its 64-bit key gives no receipt. A plugin `material.node` must be reused only through the kit constructor (X68 mechanism 3), or this host stale-hits after a rebuild with an unchanged def string. This is an adapter requirement for P4: on a graph host, the plugin's cache identity must come from the kit, not from the host's structural key.
