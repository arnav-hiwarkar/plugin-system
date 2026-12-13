# Host joins

One table per source study maps every selected case to what must exist for it to work end
to end. `seams.tsv` lists each host seam once, pinned to a source revision. The integrator
writes these tables from worker outputs. Workers never edit them directly.

```sh
cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3
tools/xtask/target/debug/xtask joins docs
tools/xtask/target/debug/xtask seams docs/system/plan/joins ..
```

`joins` fails unless each `<study>.tsv` covers exactly the study's 100 selected IDs from
`products docs --sample`. A study without a file is reported as `pending`. The output gives
status counts, `missing:` operations and the number of cases that use each seam.
`distinct_shapes` counts distinct operations-and-seams pairs. A low value means rows were filled from templates: R4 found 50% of sampled rows wrong in the template-filled studies; in the lead's validator run that day those studies scored 6–10 shapes and the hand-traced ones 79–95 (unreviewed run output, not in R4). Review a study before trusting it when the count is low.

Meaning reviews follow one protocol (R10: two blind reviewers agreed on 14 of 20 rows, kappa 0.45, and every split was the
lenient reviewer missing a cheap plugin). For every sampled row the reviewer names the cheapest wrong plugin (constant,
shortcut or pass-through), not only a do-nothing one, and checks each operation against the extension table in
[kinds.md §3.2](../../kinds.md#32-additions-and-the-extension-list). Two blind reviewers judge the same 10 rows and settle
every split. A single reviewer's count decides a study only at 0 wrong (accept) or 4 or more (reject).

`repeated_nulls` counts unblocked rows whose text after `null:` is identical to another row's in the same study. A null outcome must name what a do-nothing or wrong plugin would leave for that case, so it is rarely shared. R5 found 62.5–70% of sampled text rows wrong, many sharing one generic outcome. Hand-traced studies score 0–10; at 13:50 on 13 December the templated studies scored 64–99. After the rewrites every study scored 0, and `joins` now rejects a study with more than 10.
`seams` checks that every symbol occurs in its file at the pinned revision, without fetching.

## `<study>.tsv`

| Column | Content |
|---|---|
| id | Sample ID |
| operations | Comma list of SDK operations or kinds. Prefix `missing:` when no chapter defines it. `xtask joins` collects inline backticked names only, so a method that appears only inside a fenced signature (for example `automate`, document-api.md:1926) is listed by its backticked entry point (`tx.audio`) and named in the acceptance text |
| scopes | `none`, or a comma list of families and declarations from permissions.md §2 (`document.read`, `media.read`, `common::OwnData`, `Derived::People` …), each with optional `(…)` or `[…]` qualifiers. A row needing `network`, `local-service` or `devices` must be `blocked`: plugins get no network |
| ui | UI surface from ui.md |
| seams | Comma list of seam IDs for this host, or `none` |
| compute | Comma list from `none`, `host-kernel`, `wasm`, `gpu-plan`, `native-helper`, `job` |
| refusal | The input that must be refused or degrade |
| saved | What persists in the document |
| comparison | The native control for equal-quality timing |
| acceptance | One observable end-to-end check, then `null:` and what a do-nothing or pass-through implementation would produce, which must differ (R2: half the unblocked EffectCraft tests it sampled passed a do-nothing plugin). The passing check may use only operations the chapters define; each `missing:` feature is tested as a refusal, never as part of the passing check (R5 class b; R7 found it behind 5 of 6 wrong GridCraft and MailCraft rows). `xtask joins` rejects an unblocked row without `null:` |
| status | `paper`, `partial`, `blocked`, `host-only` or `verified`. A host work package that converts a row's test appends `+converted` (for example `paper+converted`); the acceptance then reads `case: <input> => <expected output>; case: …; held: <input drawn after freeze> => <property>; null: …` with at least two distinct inputs and outputs and at least one held-out case whose input is drawn at test time from a recorded seed or chosen by the reviewer after freeze (X65), enforced by `xtask joins` (X63, [PX63](../work/PX63-varied-inputs.md)); meaning stays a reviewer's call. Every converted row is named with its FNV-1a line hash in `../gates/<study>.tsv`, checked by `xtask joins docs --gates <study>`. A converted pixel row also carries a held whole-plane comparison against a cited reference model over seeded inputs whose constraints force every discriminator, and receipts bind byte-exact SHA-256 hashes that the verifier recomputes. Held strengths are drawn off the 0.01 and 0.005 grids (a guest rounding to either fails), and kernel plates put an impulse on each of the four borders. The work report carries one explicit seed that meets every held constraint jointly, so an infeasible draw cannot be installed. The row itself states its oracle, draw constraints and receipt chain: the manifest hash binds only the row, so normative text left in a report is not part of the gate. Each manifest line names at least two distinct review files in `plan/work/`, each written `<file>=correctness` or `<file>=recomputation`, and at least one must be a correctness review (oracle, feasibility, the applicable X70 and X71 closures and declared residuals); a recomputation review only checks figures it lists. Each file holds exactly one line `Verdict <row>: accept <hash>` for the row's current hash; `--gates` rejects a rehash without fresh accepting reviews, a review without a role, and a line whose reviews are all recomputations ([AR2](../work/AR2-gate-method.md)). Proposed X67: when the host caches or reuses results, the held run ends with a seeded edit walk. On every sink, after a primed and receipted warm hit, the walk applies one kept edit at a time from every input class in the row's closed list of cached inputs (the row states that list. inputs outside it are held at stated values and are uncredited), in seeded order, with a whole-output comparison after each step. Refusing a valid edit fails the step, and every reuse binds the SHA-256 of the full current input bytes. A draw is admitted only if every reachable one-edit transition changes the reference by more than twice the tolerance. Inputs are restored before each sink, with receipts naming their sink. The row lists its cached input classes, and every other input is held at a stated value and is uncredited. The held draw is replayed from the runner's recorded values, and the report's witness lists every drawn value. A geometric edit must change every band it crosses. The first delivery after each restore is compared. The walk ends with an Undo followed by a different value of the undone class. The runner executes eight independently admitted draws, and all must pass. Because draws never issue a trigger outside their support, the walk also carries fixed witnesses: a dense lit row that every geometric edit crosses, isolated small geometric steps of every size in both directions, continuous levels that are not exact in reduced precision, and a reverse-order return pass. Small steps also run from five covering-array states. Plates present out-of-range input, admitted by its effect after storage, with fixed endpoint samples, and the row states its credited range. A sink whose writer legitimately floors or clamps compares against the reference transformed the same way. Every range endpoint is a fixed sample in each channel, any output tolerance has a fixed witness just inside the band a flush guest would alter, errors that never exceed the tolerance are uncredited, and the row names the compositor of every compared plane. Each frame side's padding must be distinguishable from edge repeat and reflection, near-tolerance witnesses also cross a tile boundary, and the runner observes the compositor and stored format of each delivered plane. Every field of a written file that the app's own reader consumes on reimport is bound (`obs.file_fields`, [RN1](../work/RN1-runner-observables.md)). Faults that depend on three or more classes together, or on edit adjacency, are uncredited (X66; template: FilmCraft PR071, [P04 report](../work/P04-filmcraft-gates/report.md); second instance EffectCraft AE029, [P06 report](../work/P06-effectcraft-gates/report.md)). |
| evidence | Tag and reference. `verified` requires `measured:<record>` |

SoundCraft's two studies and SolidCraft's two studies share their host's seams.

## `seams.tsv`

| Column | Content |
|---|---|
| seam | Unique ID such as `E-07` |
| host | Host study key without a source suffix |
| repo | Folder below the workspace root |
| rev | 12–40 hex digits |
| path | Repository-relative file |
| symbol | Exact text that must occur in the file at that revision |
| today | What the code does now |
| contract | The API 4 section it would serve |
| size | `S`, `M` or `L` |
| risk | Main way the change could go wrong |
