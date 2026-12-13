# RB123 · correctness review of SolidCraft SO121 round 2 (gate SG1/SO-R1)

**Reviewer:** RB123 (Claude Opus 5.5, high). **Started 21:15 UTC, written 21:25 UTC, 13 December 2026** (`date -u`).
**Row:** `SO121` in `docs/system/plan/work/P20-solidcraft-gates/solidcraft.tsv`. `tools/xtask/target/debug/xtask joins docs --hash solidcraft SO121 docs/system/plan/work/P20-solidcraft-gates` printed `2cdbac1407f6e444`, as the brief states.
**Pin:** `solidcraft@979804475607` (commit 979804475607c41c, 13 Dec 2026 19:19 UTC), read with `git --no-lazy-fetch show`. The checkout's HEAD is `41a5c04bbed2`. I ran no cargo in any app checkout.

I read the row, RB101, RB102 and the pinned source first. I wrote my first findings to `~/.cache/rb123-1213/notes-pre-report.md` before opening `report.md`. I then read only the report's Round 2 sections (lines 3–303). I did not open the writer's probe under `~/.cache/p20b-1213/`.

## Decision

Reject. One wrong guest passes every case, the held procedure and the null with probability 1 over eight admitted draws. It is not in the row's declared residuals. Admission keeps only designs whose stock is taller than half its radius at insertion (`initial 2H>r+1`). No fixed control breaks that rule. A guest that refuses or mis-plans "squat" stock (2H ≤ r at plan time) is never asked to plan one. This is 17% of the row's own stated grid. The fix is one clause (below). Every RB101 and RB102 finding I checked is closed. The rest of the row holds up as far as I could test it on paper.

## F1 · reject · squat stock at insertion is never sampled

**Wrong guest.** `G_squat` plans F2 correctly unless 2H ≤ r for the requested axis. In that case it returns a typed refusal ("stock shorter than its radius") or, equivalently, plans an inscribed radius. Both are wrong under the row: "refusal of a valid request fails", and R defines r for every admitted H and r.

**Why it passes.**
- The guest plans exactly once per session, at P(2), on the baseline design (row P(2), compute `cad.feature` plan). Later edits change the native Cylinder's expressions and never call the guest again.
- Admission requires `initial 2H>r+1` (row, Draw/Admission; report lines 248–251 and 616–623). Every admitted design therefore has 2H > r at insertion.
- The fixed controls are never squat at insertion either. The probe recomputes C1–C4 and all 18 distinct C5 insertion states (3 axes × 3 allowances × 2 units). None is squat. The smallest margin 2H − (r+1) is 1.788897 mm.
- The probe recomputes all 16 printed drawn designs. All satisfy `2H>r+1` at baseline (`init=true`).
- So `G_squat` is never triggered. Its pass probability over eight admitted draws is **1**. The null still fails at P(2), so the row does not catch the guest there either.

**The region is valid and not narrow.** The probe samples 600,000 designs uniformly from the row's own grids (w,d,h and reopen cross on 0.001 mm in [2,40] mm or 0.0001 in in [0.08,1.5] in; a on 0.001 mm in [0.1,2] mm; axis uniform). This is my sampler, not the row's generator. **17.00% (mm) and 16.84% (in)** of designs have 2H ≤ r at insertion. **18.31% and 18.27%** fail `initial 2H>r+1`. One example inside the row's H and r limits: Z, [30,40,3] mm, a=0.5 mm, giving r=25.5 mm and H=3 mm (side area 480.664 mm², cap area 2042.821 mm²). Without that admission clause, the same eight draws (two designs each) would pass `G_squat` with probability 0.6902⁸ = **0.0515**. With the clause, the probability is 1.

**Why this is outside the declared residuals.** The row credits its stated grids. Its residual "unsampled values or narrow bands" covers single values the draw never lands on and bands narrower than a stated δ (X70(2)). It does not cover a sixth of the grid removed by an admission rule. The report (line 616–623) says this rule exists so that the area-rank host's stored index flips at the flip witness. That is conditioning the draw on a catalogue member, which amended X70(7) bars. The lead used the same reading for TextureCraft TG174 (plan README, the `--gates texturecraft` entry). The rule is also not needed. Flip and far bracket both area orders from any start: flip makes the caps dominate and far makes the side dominate (`far ≥ H+2r+1`). A rank host that stores its index at a squat insertion is therefore caught at far.

**One-clause fix (either).**
1. Delete `initial 2H>r+1` from admission and add one fixed squat-at-insertion control to C5. For example, C1 with [w,d,h]=[30,40,3] on Z, in both units, under every C5 mode it shares a block with. Keep flip and far as they are. Flip's own feasibility (flip H ≥ 1.5 mm, so reopen r ≥ about 5 mm) is a validity limit, not a catalogue rule. It removes about 1.6% of the grid and can stay as a declared range limit.
2. Or keep the clause and write "stock with 2H ≤ r+1 mm at insertion" into the uncredited list, accepting that the credited draw range is smaller than the stated grids.

## Answers to the brief

### 1 · Observables (RB101 schema findings): pass

| Required output | At the pin | Verdict and clause |
|---|---|---|
| Analytic radius | `model.faces` returns `FaceCylinder { origin, axis, radius: f64 }` (`engine/src/schema/inspect.rs:536–545`). The radius comes from the kernel's analytic cylinder. The Cylinder build passes binary64 `radius` and `height` straight to `kernel::cylinder` (`doc/src/eval.rs:32646–32654`). | **Pass.** The row says "binary64 analytic model.faces cylinder radius … Do not use rounded parameter reports". `axis` is unsigned in the schema. The row signs it through cap roles and plane intersections, which is the right route. |
| Comparator | C4 first walk at h=20 mm: r=12.0498756211208899 mm. | **Pass, measured.** +0.99e−9 and −0.99e−9 mm are accepted; +1.01e−9 and −1.01e−9 mm are rejected in binary64. |
| Reuse evidence | `parameters.change` returns `restored: usize` (RB101). | **Pass.** The row says "parameters.change.restored is a count only" and binds reuse through trace fill, lookup and adoption. On a hit the pinned evaluator skips name resolution (`eval.rs:11010–11020`, `if cached.is_some() { Ok(None) } else { with_named_face_points(..) }`). The row asks for "F3's original hit provenance" on reuse, which matches. |
| Saved name slot | `face_names[0]`, parsed by `FaceName::parse`. Roles come from the cap origin end, not area or slot order (`doc/src/lineage.rs:706–730`). | **Pass.** The row requires `Made(actual F2 id,Top)` with no suffix. |
| Units | `Document.units`, user parameter units and named-input definitions. `param_defs` gives a non-literal length input the design unit (`doc/src/params.rs:1362–1399`). Bare coordinates in commands are mm (`engine/src/cmd/features.rs:2820–2823`). | **Pass.** The row binds the live display unit, user units and named input units at first reopen. The hole's "numeric position in mm" is right for inch designs at the pin. `hypot` needs equal dimensions and keeps the unit (`doc/src/expr.rs:1410–1416`). |
| Both history stacks | Single-step `edit.undo`/`edit.redo`, per history part (`engine/src/cmd/edit.rs:81–96,396–426,483–492`). Checkpoint restore is `.noundo()` and replaces both stacks (`edit.rs:105–116`). | **Pass.** The row compares ordered Undo and Redo snapshots, step counts and `redo_watch` through `obs.native_state@1`. It also consumes the restored history and tests both Redo states. |

Runner-only items the row names, so no extra row text is needed: owner of the name hit (`obs.route_trace@1`/`obs.handoff@1`), cache adoption and producer (`obs.handoff@1`), stacks and live units (`obs.native_state@1`), and file fields (`obs.file_fields@1`). The b(6) cap traversal swap is a runner intervention inside the pinned `locate_in` (`doc/src/name_lookup.rs:2619–2650`), not an observation. That function exists and loops `for face in 0..names.faces.len()`, so the swap is well defined. None of the RN2 predicates covers it yet. The row's evidence column says "runner proof owed".

### 2 · Draw blocks and admission: partly fail (F1)

- **Independent of mutants: yes.** No admission step runs a mutant or the catalogue ("No catalogue filtering"). The seeds are per draw. The fixed C5 controls each block carries (j=i or i+8) are deterministic and disjoint across blocks: 8 × 18 = 144. The random part of each block is therefore still an independent draw. Bundling the fixed controls into blocks adds no probabilistic power. Faults the two generated designs miss are closed only by the fixed suite, which X70(7) allows.
- **Independent of the catalogue's purpose: no.** `initial 2H>r+1` is a reference predicate chosen to expose the rank host. It removes 18% of the stated grid, and `G_squat` lives there (F1). The other admission predicates are gap and validity conditions. `flip 2H<r−1` and `far … >2r+0.5` follow from how flip and far are built. The binding parts are the H range [1.5,130] mm and r ≤ 60 mm.
- **Witness values recomputed.** For all 20 printed designs (C1–C4 and 16 drawn), the probe recomputes flip and far from the row's single class table X→(d,w), Y→(h,d), Z→(w,h). All 20 match the printed values, and every flip, far and initial predicate holds. RB102's five Z mismatches are gone. I did not replay the generator or the edge-gap admission; that is RB124's recomputation.

### 3 · Pair coverage: pass

- **Measured.** The 144 C5 rows give all **213 of 213** level pairs over the nine columns (levels 3,3,2,2,2,2,2,2,4). Each axis has 48 rows and each unit 72. Zero allowance occurs in 32 rows on X or Y, which closes RB101's axis × allowance escape.
- **By construction.** The six binary columns are b(4), b(5), b(6), b(8), b(9) and b(10). They are distinct linear forms over GF(2)⁴, and each has a bit outside the two low bits that select the last class. Six of the 84 column triples are incomplete; for example, b(4) ⊕ b(5) equals the low bit. Three-way faults are declared uncredited.
- **Stock axis × hole geometry.** The hole recipe has one level, so the pair is trivially complete. A fault such as "drill along +k on X only" fails on all 48 X rows: the classify-points checks at depths 0.01 and 0.99 mm expect "outside" on axis. Hole sizes other than 1 mm are unsampled and declared.
- **Unit on reopen × STL orientation.** "Flip the drilled export's winding after an inch reopen" fails on all 72 inch C5 rows and on each drawn inch design. P(12) checks unit normals against the winding and requires positive signed volume at first reopen and at all nine later deliveries.
- **Factorised claim.** The writer marks only "faults in separate outputs" as factorised, and only at the comparator, with predicate input digests. That is checkable and makes no claim about correlated production faults. I found no pair that is called factorised without a check.

### 4 · `missing:model.cylinder`: honest, not runnable for a guest

The SDK's `cad` library lists sketch, extrude, revolve, sweep, loft, boolean, fillet, chamfer, shell, pattern and split (`docs/system/kinds.md:579–600`). It has no Cylinder. An extruded circle would save `FeatureKind::Extrude`, and the row's file check correctly rejects it, since F2 must be a Cylinder whose base, axis, radius and height read F1's slots (`doc/src/document.rs:1559–1578`). So no guest can pass at the pin. The reference plan runs through native `solid.cylinder`, as the comparison column says. The row marks this through the `missing:` token, `partial+converted` and "Live control and runner proof owed". That follows the trace convention. **Suggestion, non-blocking:** add one sentence to the row saying the guest leg waits on an SDK `model.cylinder` (or an equivalent typed primitive). Right now only the report says it, and the manifest hash binds only the row.

### Hard counterexample: inside the declared residual, and observable only by runner trace

The host resolves `Made(F2,Top)` correctly on reopen but evaluates the hit on the Box's coplanar cap when targets are omitted.

- **Trigger never issued.** The row always passes `targets: ["Stock"]`. At the pin, targets become `participants` (`engine/src/cmd/features.rs:7417–7422`), and naming is scoped to them first (`features.rs:2259–2272`). "Omitted targets" is in the row's uncredited list. A defect that fires only on omission is outside credit, and the row says so.
- **Geometry cannot see the substitution.** The Box top is `(0 − s/2) + s` and the Stock top is `−H/2 + H`, with H read from F1's k-slot. Both equal H/2 exactly in binary64, and the pick at the top centre lies inside both caps. The probe confirms the caps are coplanar at every recomputed flip state, and the row's construction makes this true in every state. A host that hits Prism's cap but cuts Stock produces identical bytes. Only the row's "Stock owner … A matching point on Prism fails … Follow the producing resolution on hits" can catch it, through the runner trace. That trace is named.
- **Variants the targets binding does catch.**
  - A host that drops the saved participants on reopen drills under the shown-bodies scope, so Prism is drilled. "Prism must contain the axial samples" fails, and so does the live participants binding.
  - A host that names with unscoped `all` saves Prism's face name, which fails the `FaceName::parse` file check.

**Answer.** The row makes the counterexample observable only through the runner owner trace, never through geometry. Its omission trigger is declared uncredited. Not a reject ground.

## RB101 and RB102 findings

| Finding | Status in round 2 | Deciding row clause |
|---|---|---|
| RB101 literal admission admitted zero draws | Closed | Explicit edge list; unchanged states checked separately |
| `parameters.change` returns a count | Closed | "restored is a count only", trace of adoption |
| Hole name is `face_names[0]` | Closed | `face_names[0]`, `FaceName::parse`, `Made(F2,Top)` |
| Reimport needs a disposable session | Closed | P(3) disposable empty session, discarded |
| Fixed cap order with last-cap choice | Closed (runner) | b(6) traversal swap plus "No blind index … or last cap is evidence" |
| Shallow or filled hole | Closed | Analytic wall 0.5 mm and floor 1 mm; classify_points; two-sided axial tolerance |
| Numeric F2 re-derived from the Box | Closed | "Reject literals re-derived by a special loader"; `param_defs` bindings on cold read |
| Geometry-only checkpoint restore | Closed | Ordered stack snapshots; restored history consumed |
| Default display unit on reopen | Closed | Live display unit, user and named input units at first reopen |
| Flipped or coarsened STL import | Closed | Adopted `Body::triangle_mesh` compared with the pinned reader; orientation and chord re-checked |
| Zero allowance refused on X and Y | Closed | C5 a=0 on every axis (32 rows on X or Y) |
| Walk-order versus reverse-order cache | Closed | b(4) runs both orders for every design |
| `parameters.list` 12-digit rounding | Closed | Rounded reports banned; 1e−9 comparator controls |
| Model-name edit route | Closed | b(8) timeline or model-name E edits |
| RB102 E versus w class conflict | Closed | Single table X→(d,w), Y→(h,d), Z→(w,h); 20/20 witnesses reproduce |
| RB102 grouped step needs user names | Closed | The group is always two user parameters |
| RB102 seam pin `fbbba21c490a` versus row pin | Disclosed, unchanged | See below |
| RB102 inches versus mm for a and c | Closed | Row says 0.001 mm grids |

**Seam pin.** `docs/system/plan/joins/seams.tsv` still records all seven SO seams at `fbbba21c490a` (lines 159–163, 298, 316, 362). `xtask joins docs --hash` passed. RB101 traced the seam checker as resolving symbols at each record's revision (`tools/xtask/src/joins.rs:853–886`); I did not retrace that. I compared ten of the row's cited spans at the two revisions by content hash. Six are identical: `document.rs:1559–1578`, `1761–1793` and `6214–6244`, `edit.rs:396–426`, `name_lookup.rs:2619–2650`, and `inspect.rs:1016–1114`. Four differ: `features.rs:2259–2272` and `7417–7424`, `io/src/lib.rs:1599–1629`, and `eval.rs:25644–25778`. The row cites `979804475607` explicitly, and the report lists file-level blob differences, so this is honest. The seam records themselves still certify the older commit.

## Other observations (no reject)

- **Hole following the face.** The pinned evaluator moves the start point along the hole's axis to the named face (`hit.along`, `eval.rs:25764–25778`). A host that ignores the name and keeps the saved numeric point fails at the first height-class walk edit. The hole is then either buried (the on-axis sample at depth 0.01 mm is inside) or above the stock (no cut).
- **Flip feasibility.** Flip H ≥ 1.5 mm needs reopen r ≥ about 5 mm, which drops 1.6–1.7% of designs. Fixed walk states reach r=4.236 mm (C4, h=4), so small radii are sampled there. This is a validity limit, not a catalogue rule.
- **Checkpoint retention.** The pin keeps 16 checkpoints, and restoring without `keep` drops the later ones (`edit.rs:105–116` params). The row takes one checkpoint per session, so this has no effect.

## Probe

- Source: `~/.cache/rb123-1213/probe/src/main.rs`, SHA-256 `3198f35929d51c571822ed7e3827b27d142af857d131984ac6c4f9a91abec9fd`. Manifest: `Cargo.toml`, SHA-256 `93a6db0cf253b15b4e4942dfc384d6c6fe445b9e57a3f60ad24b9fb833635e39`, with no dependencies and no comments.
- Build and run: `TMPDIR=~/.cache/rb123-1213/tmp CARGO_TARGET_DIR=~/.cache/rb123-1213/target cargo build -j 3 --offline --release`, then `target/release/rb123probe`.
- Output: `~/.cache/rb123-1213/probe-out.txt`, SHA-256 `46582ba53b903067d7eb9addf11b36eddc9130aa5b205849643c9d145cd30795`.
- Sections:
  - C5 pair and triple coverage.
  - Squat check of the C5 insertion states, plus the example squat design.
  - The 1e−9 comparator at C4.
  - Recomputed witnesses and admission predicates for the 20 printed designs, with cap coplanarity at flip.
  - The uniform-grid region estimate. Its xorshift seed is `0x0b12312130000001`; it is my own sampler, not the row's generator.
- The eight-draw figure 0.0515 is `((1−0.1700)·(1−0.1684))^8`, computed with awk from the probe's region fractions.

## Limits

- I ran no SolidCraft build, guest, runner, mesher, STL reader or importer. The pin findings are source deductions. "Measured" means the dependency-free model only.
- I did not replay the generator, the edge-gap admission or the 69 catalogue mutants. Those belong to RB124. The region fractions come from my own uniform sampler over the row's grids, not from the row's stream.
- I did not trace whether the pinned evaluation cache keeps the pre-prime F2 state long enough for "each prime reset requires an actual cached F2 adoption". I saw that the change store is keyed by input (`eval.rs:10913–10927`), but its capacity and eviction are unverified. If it does not keep that state, the positive control fails at the pin.
- I did not check whether `model.faces` exposes cap roles directly, or whether the runner must join them through lineage.
- No web sources were used.

Verdict SO121: reject 2cdbac1407f6e444
