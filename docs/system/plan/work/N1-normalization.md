# N1 · EffectCraft join normalization

## Result

The W05 case set fits the canonical validator and both requested validators pass. It is not strictly lossless as a table conversion: the canonical schema has no product-name column, `supported-on-paper` is collapsed to `paper`, and several W05 operation spellings need lexical normalization. Those losses are traceable through the original W05 rows and the `paper:W05:<id>` evidence cell. The canonical schema is adequate for validator coverage, but it cannot retain every W05 label verbatim.

No W05 `compute_path` contains two routes. All 100 cells are one of four exact labels, so this source has no CPU-fallback-plus-GPU counterexample in that column. Two other W05 cells mention fallback behavior (AE029 and AE030), and AE091 mentions CPU in non-compute prose; those details remain in refusal, comparison, or acceptance text, not in the canonical compute value. The four canonical compute values record the W05 primary route only.

All 42 output seams use one `plugins-effectcraft` file, one exact symbol, and pin `c365cc90aa69`. Other W05 source references remain in each seam's `today` text. The pinned-symbol validator verified all 42 selected symbols.

## Mapping rules

1. `id` is copied verbatim. `name` has no canonical column; it remains recoverable from the W05 row with the same ID, and the evidence cell points to that row.
2. `sdk_operations` is split on ASCII whitespace and joined with commas, as required by `joins.rs`. Tokens are lowercased and literal `()` is removed to meet the validator's lower-case operation grammar. `missing:` stays attached to the following token. No operation token is otherwise dropped.
3. `permission_scopes`, `ui_surface`, `refusal_case`, `saved_state`, `perf_comparison`, and `acceptance_test` are copied verbatim to `scopes`, `ui`, `refusal`, `saved`, `comparison`, and `acceptance` respectively.
4. Space-separated W05 `host_seams` become comma-separated canonical links. `S-NN` maps to `E-NN`; the seam table is numbered E-01 through E-42 in original S-01 through S-42 order.
5. Exact compute labels map as follows: `not needed` → `none`; `host kernel` → `host-kernel`; `GPU plan` → `gpu-plan`; `guarded Wasm` → `wasm`. The canonical enum records the primary execution family. It has no `guarded` qualifier.
6. `partial` and `blocked` copy verbatim. Every `supported-on-paper` is mapped to canonical `paper`; this preserves the unverified/on-paper status family but loses the more specific support qualifier.
7. `evidence` is `paper:W05:<id>` for each row. No row is marked `verified`.
8. For each seam, the first W05 source reference supplies the canonical `path` and exact symbol (the text between `:` and `@`). Repo is `plugins-effectcraft`; rev is `c365cc90aa69`. Remaining full source references are copied into `today` after the original W05 `today` text. Contract, size, and risk copy from `api4_contract`, `size`, and `risk`.

## Compute and status decisions

Every compute row was classified by its exact W05 label; these are mechanical mappings, not inferred routes. The validator accepts comma-separated compute enums, but no W05 compute cell required a multi-route representation.

| W05 compute label | Canonical value | Rows |
|---|---|---|
| `GPU plan` | `gpu-plan` | AE002, AE016, AE017, AE018, AE019, AE020, AE021, AE022, AE023, AE024, AE026, AE027, AE028, AE031, AE035, AE037, AE039, AE040, AE041, AE043, AE048, AE049, AE050, AE051 |
| `guarded Wasm` | `wasm` | AE004, AE005, AE011, AE025, AE052, AE053, AE054, AE055, AE056, AE057, AE058, AE059, AE060, AE061, AE062, AE063, AE064, AE066, AE068, AE069, AE070, AE071, AE072, AE073, AE074, AE075, AE076, AE077, AE078, AE080, AE081, AE082, AE084, AE086, AE087, AE090, AE092, AE093, AE094, AE095, AE096, AE097, AE099, AE100 |
| `host kernel` | `host-kernel` | AE001, AE003, AE006, AE007, AE008, AE009, AE010, AE012, AE013, AE014, AE015, AE029, AE030, AE032, AE033, AE034, AE036, AE038, AE042, AE044, AE045, AE046, AE047, AE065, AE067, AE079, AE085 |
| `not needed` | `none` | AE083, AE088, AE089, AE091, AE098 |

Status required a judgment only for the 41 source rows labelled `supported-on-paper`; all became `paper`: AE003, AE005, AE006, AE007, AE008, AE009, AE010, AE011, AE012, AE025, AE029, AE030, AE031, AE033, AE034, AE035, AE036, AE039, AE041, AE043, AE047, AE048, AE049, AE052, AE055, AE057, AE058, AE060, AE061, AE062, AE063, AE066, AE068, AE070, AE071, AE074, AE079, AE087, AE093, AE095, AE100. Remaining statuses are 54 `partial` and 5 `blocked`.

## Lossy or doubtful cells

- **All 100 `name` values:** omitted because canonical joins have no name column. The ID and evidence tag recover the matching W05 row; this is a schema omission, not a failed case join.
- **41 statuses above:** `supported-on-paper` becomes `paper`. The narrower support claim cannot be recovered from the canonical status alone; the W05 source retains it.
- **All compute rows:** the canonical enums collapse descriptive wording. In particular, all 44 `guarded Wasm` rows lose the `guarded` qualifier; this report retains the original wording and row IDs. The other labels lose only capitalization/spacing.
- **Operation spelling normalization:** case and call parentheses are not representable under the validator grammar. Affected rows are AE002, AE004, AE011, AE013, AE014, AE020, AE037, AE044, AE045, AE046, AE052, AE053, AE055, AE061, AE063, AE068, AE070, AE071, AE074, AE075, AE077, AE079, AE080, AE093, AE095, and AE096. `cx.media().frames` becomes `cx.media.frames`; `cx.files().<method>` becomes `cx.files.<method>`; capitalized names such as `Binding::Input`, `ExpressionPlan`, `Op::Bin`, `Streams`, and `MuxPlan` become lowercase. In AE063, the original two-word `Deep IdMap` remains two normalized tokens (`deep,idmap`); whether `Deep` was intended as a separate operation or a qualifier is doubtful and cannot be resolved from this schema alone.
- **Fallback mentions outside `compute_path`:** AE029 and AE030 discuss direct/fallback delivery in acceptance text; AE091 mentions CPU outside its compute cell. The primary compute mapping does not encode these additional comparison routes. Those original text cells were copied unchanged.
- **Seam source locations:** one selected source reference is promoted into `path` plus `symbol`; extra references remain verbatim in `today`. The line suffix is not a canonical column. At least the selected path/symbol pair per seam is verified against the pinned revision.

No row was discovered whose W05 `compute_path` names multiple execution routes, and no selected seam symbol failed the pinned validator. Thus the schema conversion is validator-valid and meaning-preserving for the sampled case intent, with the explicit lexical and granularity losses above. The source case's primary compute route remains intact.

## Falsifiable 10-row check

Selection used a Fisher–Yates shuffle driven by a 64-bit LCG, seed `20261213`, then sorted the ten selected indices for reporting: AE002, AE003, AE007, AE020, AE023, AE024, AE028, AE030, AE083, AE096. I compared each normalized row with its W05 row across operations, scopes, UI, seam references, compute intent, refusal, saved state, comparison, acceptance, status, and evidence trace. The operations in AE020 are lowercased (`Op::Bin` → `op::bin`), and AE003's status is coarsened (`supported-on-paper` → `paper`); the original W05 row preserves both details. **Meaning changed: 0/10.** This result is falsifiable by comparing the listed IDs in the two TSVs and applying the mapping rules above.

## Validation

Commands were run from `plugins-home` as requested.

```text
$ cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s

$ tools/xtask/target/debug/xtask joins docs docs/system/plan/work/N1-joins
study	rows	paper	partial	blocked	host-only	verified	missing_operations
anicraft	pending
cadcraft	pending
craft-anything	pending
deckcraft	pending
designcraft	pending
effectcraft	100	41	54	5	0	0	55
figcraft	pending
filmcraft	pending
gridcraft	pending
lightcraft	pending
loopcraft	pending
mailcraft	pending
materialcraft	pending
notecraft	pending
pdfcraft	pending
photocraft	pending
solidcraft	pending
solidcraft-fusion	pending
soundcraft	pending
soundcraft-protools	pending
stencilcraft	pending
texturecraft	pending
vectorcraft	pending
wordcraft	pending
seam	cases
E-01	100
E-02	100
E-04	96
E-05	96
E-06	87
E-15	74
E-03	61
E-09	54
E-08	53
E-13	53
E-14	53
E-11	52
E-18	51
E-23	51
E-10	49
E-12	49
E-16	33
E-32	28
E-07	27
E-20	24
E-19	20
E-21	19
E-25	19
E-37	18
E-24	14
E-33	14
E-22	12
E-34	12
E-38	12
E-17	10
E-27	10
E-35	9
E-36	9
E-30	7
E-39	6
E-40	6
E-28	5
E-31	5
E-26	3
E-29	3
E-41	2
E-42	1

$ tools/xtask/target/debug/xtask seams docs/system/plan/work/N1-joins ..
seams	42	verified
```
