# RB127 · AniCraft AC116 round 6 (correctness)

**Reviewer RB127 (Opus High), 13 December 2026, 21:11–21:27 UTC (`date -u`).** This is the independent correctness review of AC116 round 6 (writer P13f). The candidate is [P13-anicraft-gates/anicraft.tsv](P13-anicraft-gates/anicraft.tsv#L65). From plugins-home, `tools/xtask/target/debug/xtask joins docs --hash anicraft AC116 docs/system/plan/work/P13-anicraft-gates` printed `35da3956aac887f6`. Both [gate entries](P13-anicraft-gates/gates-anicraft.tsv) bind the same hash.

I read the row first and wrote my own findings to `~/.cache/rb127-1213/own-findings-pre-report.md` (SHA-256 `6ada6708…f9cb51d`). Only then did I read [report.md](P13-anicraft-gates/report.md) "Round 6". I did not open `~/.cache/p13f-1213/`. Case numbers below count the row's 21 `case:` clauses in order. Clause 22 is `held:` and clause 23 is `null:`.

## Answer

I found no wrong host or guest that passes every case, held clause, walk step and null of round 6 with probability above 0.05, apart from faults the row declares uncredited. Both RB109 faults now fail on fixed inputs, independently of the draws. RB110's values are unchanged in the row and reproduce. The boundary plate, the restoration records and the History route are feasible at the pin.

The hard counterexample passes with probability 0.976. The row places it outside credit, so it does not decide the verdict. Section 5 recommends a cheap fixed witness that would bring it into credit.

## 1. Scalar domains: endpoints and the uniformity invariant

| Input | Low end | High end | Other contexts | Source |
|---|---|---|---|---|
| Variation v | 0 (case 1 and every draw's checks) | 1,000 (case 19, case 1 context only) | No per-draw witness | case 19. **Measured** |
| Boil rate R | 3,000 | 15,000 | Both ends in every draw (`R to 3,000 and to 15,000`); all 12,001 integers at case 1 frame 9 | held, case 20. **Paper** |
| Placement seed | 0 | u64::MAX, 2⁶³ | 64 single bits and the case 1 seed, case 1 frame 9 only | case 20. **Measured** |
| K₁, K₂ | K₁ 8, shifted 5 | K₁ 20, shifted 23, K₂ 32 | All 637 settings at every frame, case 1 context; K₁ ±1…3 per draw | case 20, held. **Paper** |
| a₁ | 2.0 | 12.0 | Both in every draw | held |
| Stage fps | 1 | 240 | Both in every draw, plus clock plate | held, case 7 |
| e, p (restore) | 0 | 2⁶⁴−1, 2³²−1 | 720-cell product and 161 bit fixtures | case 21 |

**Wrong at K at its maximum: fails.** The guest never receives K values. It gets the resolved amplitude, tick, R, v, seed and contour (report "Randomness" row; row held clause). A host resolver that is wrong only at shifted K₁ = 23 or K₂ = 32 fails the 637-setting sweep at every frame (case 20). If the fault is also conditioned on a non-case-1 context, it becomes K × context. The row places that outside credit as "interactions with … geometry". K₁ moves count as geometric edits under admission (6). K₂ is also held and uncredited outside its named fixtures.

**Wrong at a seed whose top bit is set: fails.** Seeds 2⁶³, u64::MAX and the case 1 seed `0x9e3779b97f4a7c61` all have bit 63 set. A sign or i64 fault changes at least one of them. All 67 enumerated seeds give distinct streams. The smallest pairwise contour difference is **11.816268 units** at case 1 frame 9. An f64 round trip turns the case 1 seed into `0x9e3779b97f4a8000`, so it fails. u64::MAX survives an f64 round trip under Rust's saturating cast (`0xffffffffffffffff`). The precision witness therefore has to be the case 1 seed or a drawn seed, and the row uses both. **Measured.**

**Ordinal (owner index i, slot j, durable p, element e): fails at both ends.** Case 21 crosses e ∈ {0, 1, 2, 3, 4,294,967,299, 2⁶⁴−1} with p ∈ {0, 1, 2, 2,147,483,649, 2³²−1}, i ∈ {0,1} and (length, j) ∈ {(1,0), (2,0), (2,1)}. That is **720 cells**, plus **161** bit fixtures. **Measured.**

**Step index n and tick (my addition).** The guest computes n from tick and R. In the credited range, n reaches **525** and the hash y index reaches 1,051 (1 fps, frame 35, R 15,000). The largest n in a row-defined fixed request is **216** (case 20 at 1 fps, R 10,300). The natural integer widths all fail deterministically:

- A u32 tick wraps from frame 7 at 1 fps, inside case 20's 1 fps sweep.
- A u8 hash y index wraps at n ≥ 128, which case 20 reaches.
- A u8 step counter wraps at n ≥ 256. At the 1 fps witness, the fixed transcript replays reach n = 265 (19638), 364 (21534), 356 (26979) and 315 (30272).

Fresh draws alone miss n ≥ 256 with probability 0.0154 over eight draws (admission ignored).

Steps 365–525 are never fixed-exercised. Eight fresh draws reach n ≥ 512 with probability only 0.0027. Getting there needs an fps × R × frame region. The row declares this region uncredited: "Claim no arbitrary rate x time closure" in case 20, and "interactions with … R" in the held clause. I record it as a limit, not a finding. **Measured.**

**Uniformity invariant.** The report's [paper invariant](P13-anicraft-gates/report.md#L26) is correct as stated. The seed enters only as `LE64(seed)` at offsets 0…7 of one SHA-256 input. Byte b is `(seed >> 8b) & 255`, and the length and ASCII suffix depend only on v. This matches the row's stream definition (held clause) and my probe's `stream_of_suffix`.

The invariant is checkable only by inspecting a reviewed executable digest, not by a runner observable. The row makes interior credit conditional on that review: "Unenumerated scalar interiors require the reviewed uniform data flow … otherwise they are uncredited". The report repeats this ("An arbitrary black box can special-case an untested u64"). A guest that branches on a seed fails that review and otherwise earns no interior credit. **Paper; consistent with the row.**

## 2. Restoration (881 fixtures)

**A host deriving the restored seed from the owner's position: fails deterministically.** Every saved seed in {0, `0x9e3779b97f4a7c61`, 2⁶⁴−1} defeats any re-derivation. For saved seed D(e,p):

- Deriving from slot j or owner index i agrees with D(e,p) only when p equals that position.
- In 18 of the 720 cells, both D(e,j) and D(e,i) equal the saved seed.
- Every rule still fails in other cells, and the row requires every cell ("Reject a missing fixture or silent remap").

I reproduced the report's table at e = 3, v = 7, n = 0 and amplitude 8. The anchor 0 x errors are **6.970431328**, **4.051006317** and **13.188652039** units. D(3,0) = `0x3aac1d5c9619888b`, D(3,1) = `0x144b15a70c4c7200` and D(3,2) = `0x238a04e5ff4c1031`. **Measured.**

**Correct for one deletion, wrong when two owners are deleted and restored in reverse order: not exercised, declared uncredited.** Case 11 deletes the sole owner. Case 21 deletes "only E", and the survivor is never deleted. Two cases are not exercised:

- Two consecutive deletions.
- One delete with two owners selected.

Such a host passes with probability 1. The row places it outside credit in two places: "consecutive edits outside the named walk and History fixtures" are uncredited, and "interactions with history … are uncredited unless that particular product is explicitly exercised". The report adds "Other stack lengths and positions are uncredited." **Paper.**

**Feasibility at the pin.** `ElementId(pub u64)` is at D/lib.rs:584. Load scans element IDs and sets `next_id = max(next_id, max_id.saturating_add(1))` (D/lib.rs:2226–2244, 2323). I found no remap and no u32 cast of element IDs. `ElementId(0)` is built only in tests and in the GPU self-test (render lib.rs:1304, svg.rs:574, stage.rs:3254, gpu lib.rs:566), never as a production sentinel. After loading e = 2⁶⁴−1, the next allocation would saturate and collide. The row's delete/Undo/Redo/travel trial allocates nothing (edit.delete, E/cmds_draw.rs:944–959), as the report states. **Source** (plugins-anicraft `3466648aa806`).

## 3. History: travel_to across two entries

**Issued: yes.** Cases 11, 17 and 21 each require one History-panel click back two entries and one forward two. Case 17 adds "Verify exactly two positions for each multi-step action". At the pin, a plain click sets `target` and calls `app.s.travel_to(t)` once (src/panels.rs:776–795, 832–837). `Session::travel_to` loops `self.undo()` or `self.redo()` until `undo_len() == target` and returns `{"steps": moved, "position": …}` (E/lib.rs:1181–1196). Each step's `restore` clears `dl_cache` (E/lib.rs:1123–1137). Selection changes record no entry, because only a changed `doc` records one (E/lib.rs:877–900). So "select E" does not shift H. **Source.**

**A host that caches the intermediate entry's picture: fails.** The intermediate state of "back two" is v = 7 with E present. The target is v = 0. At frame 0 and amplitude 8, they differ by **13.678801** units (case 1 seed) and **14.988299** units (D(3,0)). Forward two must show no E, and the intermediate has E. Case 17 requires distinct baseline, walk and third contours at its snapshot frames. It compares the first delivery against the previous and intermediate candidates ("A previous or intermediate state on first delivery fails"). Detection probability is 1. **Measured** (separations); **paper** (route).

**Runner observable (named, not more row text).** The panel route is a UI click, not a registry command. X71r lists AniCraft as exposing only `edit.undo` and `edit.redo`. The runner must inject an egui pointer click on the History row. The panel discards the `travel_to` return value apart from errors, so the two positions are seen through `obs.native_state@1` transitions inside the call. The row names that observable ("Inspect every native transition inside each call", report X71). RN2 names no UI-input injector. Case 14 already assumes the runner drives egui updates. A live run therefore needs the runner to inject a panel click. **Hypothesis** that this is in scope for X69; not verified.

## 4. Fixed-width stream ID suffix

Each formatter was run over all 1,001 values at case 1 frame 9. I counted the values where any coordinate differs from the reference by more than 1e-3. **Measured.**

| Formatter | Failing v | First failing v | Error at 1,000 vs reference / vs clamp |
|---|---:|---|---|
| `{:03}` pad | 100 | 0 (case 1 itself) | 0 / 14.045167 (Rust's width never truncates: 1000 stays `1000`) |
| Last three characters (`000`) | 1 | 1,000 | 15.226146 / 14.957072 |
| First three characters (`100`, snprintf-style) | 1 | 1,000 | 14.532074 / 14.138414 |
| `v % 1000` (`0`) | 1 | 1,000 | 14.249621 / 13.517716 |
| Clamp to 999 | 1 | 1,000 | 14.045167 / 0 |

Each wrong formatter fails separately from the clamp. Its contour at 1,000 differs from the clamp's by at least 13.5 units. A padding formatter already fails at v = 0 in case 1 and in every draw. The 1,001 legal suffixes give 1,001 distinct streams. The smallest maximum coordinate difference over 500,500 pairs is **11.154989243 units** (v 189 and 437). So any substitution of one legal suffix for another fails case 19. The stream words reproduce exactly: `1000` → `0x81add1f7` (2.151078224), `999` → `0x56a20305` (3.496680260), `000` → `0x539712aa` (−2.065397263), `0` → `0x8d75dfdf` (2.762986183).

## 5. Hard counterexample: variation × K (or any non-case-1 context)

**Not a covered pair.** Case 19 runs v = 0…1,000 only through case 1's input: K₁ 12, K₂ 18, seed `0x9e3779b97f4a7c61`, R 10,300, tick 264,600,000 and amplitude 8. Case 20 sweeps K, R and seeds with v = 0. Case 21 uses v ∈ {0, 7}. No draw's fixed witnesses set v.

My probe guest clamps v to 999 only when v = 1,000 and (tick, R, amplitude) ≠ (264,600,000, 10,300, 8.0). Its record:

- Case 19: 0 of 1,001 failures.
- Every v = 0 or v = 7 fixture: passes.
- Both transcripts: pass (no v, v′ or v″ equals 1,000).
- Each fresh draw: misses with probability 998/1001, because the generator redraws v′ and v″ distinct from v.
- Eight fresh draws: passes with probability **0.976274**.
- When exercised (RB109's candidate seed `0x9d9825dbde8024ea`, 13 fps, R 3,599, frame 21, step 5, amplitude floor 2): off by **3.754827 units**.

**Measured** (admission bias ignored; v enters admission only through visibility).

**Declared uncredited.** The held clause says "interactions with history, R, variation, geometry, route or cache state are uncredited unless that particular product is explicitly exercised". Adopted [X71](X71r-review.md#L35) says "Unproved pairs and faults requiring three or more axes are uncredited". The report's pair scope says "No full v × R, seed × suffix … or other untested pair is claimed". So this fault does not decide the verdict.

**Recommendation (not blocking).** R, a₁ and fps get both endpoints in every draw. v and the seed get them only in case 1 context. Two changes would close v = 1,000 × drawn context at a cost of two compared states per draw on each sink:

- Add "v to 0 and to 1,000" to the per-draw fixed witnesses, beside "R to 3,000 and to 15,000".
- Rerun the two fixed transcripts with it.

One wording nit: "Apart from the Round 6 scalar and restored-seed products" can be read as crediting cross-axis scalar products such as v × R. "The Round 6 one-axis scalar sweeps, the K₁ × gap × shift × frame product and the restored-seed product" would remove that reading.

## 6. RB109 closed, RB110 kept

- **RB109 finding 1 (min(v,999)): closed.** Case 19 fails it deterministically at v = 1,000 (`0x81add1f7` vs `0x56a20305`, anchor 0 x 2.151078224 vs 3.496680260). It no longer depends on a draw. **Measured.**
- **RB109 finding 2 (index-derived restoration): closed.** In case 21, D(e,j) gives the wrong seed in 1,368 of the 1,440 restoration checks (720 cells × Undo and panel Back), and the row requires every cell. My count of coinciding cells (36 per position rule, from p = j) matches the report's 72 surviving restorations. The cells are model controls until the proposed native format and runner exist, as the row states. That is the same status as the slot itself, which also does not yet exist. **Measured, paper.**
- **RB110 values: kept.** Case 7 still carries 7,615 bucket rows, 59,948,438 against the cached 59,948,437 at `0x430178a5` frame 11, and 168,820,312/313 and 256,867,188/187 at frame 35. Case 16 still carries `0x430f2ab9` → 66000/461, 230.5 ms, pinned 231 against 230, and prior 224. The transcript streams `0xbe1233f0` (6479) and `0x1fb03458` (19638) reproduce in my probe, as do all eight Round 6 stream words. **Measured** (streams); **paper** (text unchanged against RB110's figures).
- **Case 20 feasibility.** The pinned `fps_ratio` (E/anim.rs:77–88, copied verbatim) has a boundary pair for every r = 3,001…15,000. That is 11,693 at k = 1, 307 at k = 2 and **0 missing**, so "an absent threshold pair fails" never triggers. r = 3,001 uses k = 2, bits `0x40c00831` and 5971/995. r = 15,000 uses k = 1, bits `0x416ffdf4` and 15/1. The minimum separation is **4.547791 units**. The finite step check minimum is **3.410843372**. The request count 55,478 reconciles: 1,001 + 12,001 + 24,000 + 67 + 17,199 + 1,210. One wording nit: the report's "Every boundary worked by k = 2" means k ≤ 2. **Measured.**

## Probe

The probe is at `~/.cache/rb127-1213/probe/` and has no dependencies. It contains a hand-written SHA-256 (checked against `sha256("abc")`), the stream and D derivations, mix32, the case 1 contour and the pinned `fps_ratio`. It has no code comments.

```text
export TMPDIR=~/.cache/rb127-1213/tmp CARGO_TARGET_DIR=~/.cache/rb127-1213/target
cd ~/.cache/rb127-1213/probe && cargo build -q -j 3 --offline --release
~/.cache/rb127-1213/target/release/rb127probe            # all sections, about 0.2 s
```

| File | SHA-256 |
|---|---|
| `probe/src/main.rs` | `e0f23bbb474ab04a7f3d320e43ee176bdf9a51ea9e71a964d56416af24bd1884` |
| `probe/Cargo.toml` | `b7b624811e513c2ebbeda47d30523522c02c277215d67d504a1f0ba328b29f71` |
| `out-all.txt` (55 lines) | `88e962c84cd990fa34217eae412b1c672ce916ef4be512b14b559edd18542b89` |

## Not verified

- No live app, adapter, guest, runner, native placement record, history click, renderer, writer or reimport ran. Every figure is from the model or the source.
- I did not replay the generator or admission. The eight-draw probabilities assume uniform v, K and R and ignore admission bias.
- I did not recompute the clock plate, the APNG plate, the 144-comparison history product, the grid plate or the 0.635950-unit separation. Those belong to RB128.
- I did not check the runner's ability to inject the History-panel click (section 3).

Verdict AC116: accept 35da3956aac887f6
