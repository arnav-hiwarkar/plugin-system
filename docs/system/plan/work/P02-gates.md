# P02 · Gate manifests (`xtask joins --gates`)

W8 package 02 (writer B). This answers RW8 finding 6: a host package must not claim a converted gate row that is unmapped, unconverted or edited after review. Code: `tools/xtask/src/joins.rs` (`command`, `gates`, `row_hash`, `fnv1a`). Dispatch: `tools/xtask/src/main.rs`. Tests: `tools/xtask/tests/gates.rs` (11 tests).

## Format

`docs/system/plan/gates/<study>.tsv`, tab-separated, with the header `gate	row	hash`.

| Column | Meaning |
|---|---|
| gate | Roadmap gate or subset ID, such as `X54` or `EC-R1`. Not empty. |
| row | A join row ID in `docs/system/plan/joins/<study>.tsv`. |
| hash | 16 lower-case hex digits: FNV-1a 64-bit of that row's whole TSV line as frozen at review. The line has no line ending. |

One row may serve several gates. A repeated (gate, row) pair is an error. The manifest sits beside the joins folder: `<joins-dir>/../gates/<study>.tsv`.

## Commands

From plugins-home:

```sh
tools/xtask/target/debug/xtask joins docs                         # unchanged, byte-identical to before
tools/xtask/target/debug/xtask joins docs --hash effectcraft AE029 # prints the row's hash, e.g. 7cdaea9e7931005a
tools/xtask/target/debug/xtask joins docs --gates effectcraft      # join checks, then the manifest
```

`--gates <study>` runs every existing join check first. It then fails, listing every problem, when:

- the manifest is missing or has no rows;
- a row names a join ID that is not in the join (unmapped gating ID);
- the named join row's status does not end in `+converted` (deliberately unmarked row);
- the hash is not 16 lower-case hex digits, or differs from the current line (stale source hash);
- a (gate, row) pair repeats.

On success it prints the join report, then `gate	rows`, then one line per gate with its row count. Both options take an optional joins directory last, as `joins` already does.

## Writer and reviewer rules

1. A writer freezes a row only after its conversion is reviewed. Hash it with `--hash`, and paste the value into the manifest.
2. **Reviewer rule.** A manifest diff that changes a hash is a re-review of that row. The reviewer reads the join-row diff in the same change and signs off on both. If a writer edits the acceptance cell and updates the hash in one commit, the tool passes. Only this sign-off stops it. The code cannot tell a reviewed hash from an unreviewed one.
3. A manifest diff that removes a row needs the same sign-off. The tool does not know which rows a gate needs.

## What it cannot catch

- **Rows dropped from a manifest.** The manifest is the only list of required IDs, so deleting a gating row together with its `+converted` mark passes. A `+converted` join row that no manifest names now fails, in plain `xtask joins` as well as with `--gates` (added by the lead after this report, with two tests that fail when the check is removed). Removing a gate row still needs the reviewer's sign-off on the manifest diff.
- **Meaning outside the line.** The hash covers all 12 cells, so no join field escapes. It does not cover what the row points to. Examples: the seam record in `seams.tsv` (rev, path, symbol), the SDK chapters behind an operation, the product sample row and the executable test. A seam re-pin changes what a row means without changing its hash.
- **Line-ending-only edits.** The hashed text is the line without `\n` or `\r\n`, so a CRLF switch passes. `table` rejects stray control characters in cells.
- **FNV-1a is not a signature.** It detects accidental and casual edits. Anyone can recompute it, so it gives no protection against a deliberate writer. See rule 2.
- **Correctness of the conversion.** A text check never shows that the cases are the right ones (W8 §"Host conversions").

## Evidence

- Run on 2026-12-13 from base `19a2e69`: `joins docs` output before and after the change is byte-identical (`cmp`, 779 lines).
- `cargo fmt --check`, `cargo clippy --all-targets -j 3 -- -D warnings` and `cargo nextest run --build-jobs 3` pass: 47 tests, 11 of them new.
- Falsified: with the status check and the hash comparison disabled, `rejects_an_unmarked_row` and `rejects_a_stale_hash` fail. The run was fail-fast, so it stopped at 2 failures. Restored, all 11 pass.
- The FNV-1a hash is checked against an independent oracle in the test, and the oracle against the published vectors `""` → `cbf29ce484222325` and `"a"` → `af63dc4c8601ec8c`.
- Not done: no real manifest exists yet (packages 04 and 06), so `--gates` has run only on fixtures. On the real docs it fails because the manifest is missing, as designed.
