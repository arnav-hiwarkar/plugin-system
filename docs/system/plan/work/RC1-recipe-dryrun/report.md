# RC1 recipe dry run: ArtCraft (X12)

Date: 2026-12-13 UTC. Result: **the written recipe does not produce a validator-passing ArtCraft join.** I followed M1 §“Repeat for another host or another 100 products” (M1-adoption.md:104–120) using the first 10 AP1 rows (AR001–AR010), wrote 10 join rows and their 21 unique referenced seams, copied `docs` to `~/.cache/rc1-1213/docs`, added the worker table, and appended the seam rows to the copied canonical seams file. I did not edit recipe text or canonical joins.

## Validator transcript

Run from `plugins-home` with the prescribed join command:

```text
$ cargo run -q -j 3 --manifest-path tools/xtask/Cargo.toml -- joins /home/ash/.cache/rc1-1213/docs /home/ash/.cache/rc1-1213/docs/system/plan/joins
/home/ash/.cache/rc1-1213/docs/system/plan/joins/artcraft.tsv: unknown study
```

Exit status: 1. Existing canonical rows were checked after restoring the canonical `seams.tsv`; they raised no errors. The new ArtCraft table fails because the validator's sample has no `artcraft` study. `joins::run` calls `sample(root)` at `tools/xtask/src/joins.rs:498`; `sample` at `joins.rs:336–345` obtains IDs from `products::run(root, Some("--sample"))`. Product study registration is fixed in `tools/xtask/src/lib.rs:1–25` and `products::studies` (`products.rs:13–15`); the `products::source` match at `products.rs:54–59` has no ArtCraft reader. This is the decision-changing code prerequisite: scratch documentation alone cannot make an unknown study validate. `host_code` at `joins.rs:158–163` and `HOST_CODES` at `joins.rs:39–62` also lack an ArtCraft identity/code, so the subsequent extension-host checks need a code change too.

The brief's literal seam command uses the plugin-system workspace as root. That root has no `artcraft` or `artcraft-services` child, so the exact-path run fails to locate those checkouts. With the actual `work/main` root for the AP1 seam repo names, the seam validator passes:

```text
$ cargo run -q -j 3 --manifest-path tools/xtask/Cargo.toml -- seams /home/ash/.cache/rc1-1213/docs/system/plan/joins /home/ash/Projects/artCraft/work/plugin-system
fatal: cannot change to '/home/ash/Projects/artCraft/work/plugin-system/artcraft': No such file or directory
... (same for artcraft-services)
AR-07: this.save_manager = new SaveManager not found in artcraft:frontend/libs/components/pagescene/src/lib/engine/editor.ts at 14fefebf386f00bb6bd91ceb43c7067b67a02434
... (21 AP1 seam rows fail because this root has neither repo)

$ cargo run -q -j 3 --manifest-path tools/xtask/Cargo.toml -- seams /home/ash/.cache/rc1-1213/docs/system/plan/joins /home/ash/Projects/artCraft/work/main
seams	801	verified
```

The successful run verified the 21 added seams alongside all existing seams against the AP1 pins: ArtCraft `14fefebf386f00bb6bd91ceb43c7067b67a02434` and artcraft-services `b00b3dfa670a38dfbde4b0267b78836f68432612`. The local checkouts are at those exact revisions. The app checkout is read-only.

## Hard counterexample

AR010, Photographer 5, needs a camera lens model and scene output effect slot. The closest shared extension in `kinds.md` §3.2 is `scene@1`: line 1743 says it is withheld and lists only EC as a host. There is no ArtCraft host column or ArtCraft offer for it. It cannot support this ArtCraft workflow as written. This source fact is verified in the local chapter; product description/evidence is inherited from AP1 (`products.tsv` AR010), not independently re-opened in this run.

## Recipe friction and numbered fixes

1. **Add an explicit validator-registration step before drafting/validation.** List `STUDIES` (`tools/xtask/src/lib.rs`), the source/loader and exporter (`products.rs`), `HOST_CODES`/`host_code` (`joins.rs`), and the host's §3.2 offer rows. M1 step 2 mentions study declarations and `joins.rs` mapping for a second study on an existing host; it does not explain that a new host identity must also enter the validator's separate host-code table. Build the updated validator before running the scratch check.
2. **Say when a 10-row dry run is legal.** The recipe's sample exporter requires 100 selected IDs; the validator compares a join against that exported sample. AP1 has its own first-ten rows, but adding `artcraft.tsv` alone does not register those ten as a validator sample. Provide a supported small-fixture mode or require a complete registered sample before calling the worker table validator-ready.
3. **Make repo-root selection concrete for non-sibling sources.** M1 step 4 says canonical inputs use the workspace parent and relative paths for sibling checkouts. AP1 seams use repo names `artcraft` and `artcraft-services`, which resolve under `work/main`, not this plugin-system workspace. The prescribed workspace root fails; the actual source root passes all 801 seams. Explain that the root must contain the exact repo names recorded in `seams.tsv`.
4. **Clarify how the join schema represents “native control.”** M1 step 3 asks for native control, but `joins/README.md` has a `comparison` column and no `native` column. State that the native control belongs in `comparison`, or add the field consistently to the schema and validator.
5. **Expose extension incompatibility before row sign-off.** The README says to check operations against kinds §3.2, but a new host cannot pass that check until its code is registered, and withheld or absent extensions must be represented as `missing:`. Call out that missing offers are capability losses, not an invitation to infer support from the host's native product features.

## Evidence and limits

- Recipe/schema: M1-adoption.md:104–120; `joins/README.md` (12-column join header and seam protocol); plan README.md:137–139.
- Product rows/seams and product claims: AP1-artcraft `products.tsv` AR001–AR010 and `seams.tsv` AR-07 through AR-42; product URLs and excerpt status are inherited AP1 evidence, not fetched anew.
- Validator code: `joins.rs:39–62, 158–163, 336–345, 493–523`; `products.rs:13–15, 54–59`; `lib.rs:1–25`.
- Outcome: 10 product rows attempted, 10 join rows written, 21 unique seam rows written, 21 new seams verified against exact pins. Join validation remains blocked at “unknown study”; row-level operation, permission, UI and null semantics were not exercised by the validator. Source claims from the public product pages remain excerpt evidence; no fresh end-to-end ArtCraft plugin execution was done.
