# RV02 · W8 package 02 gate manifest review

2026-12-13 15:30 UTC · Reviewed `5c92776` against its parent `19a2e69` and the conversion grammar in `2c2f51c`.

**Accept with fixes.** Fix the manifest lookup and use one read of each input before relying on this check for X54/X63. On stable files at ordinary paths, `--gates` rejects stale hashes, unconverted and unmapped rows, and missing coverage as required by W8 package 02 and RW8 finding 6. The gate reuses the existing conversion grammar. Sharing the parsed rows would also remove the duplicate TSV reader.

## Findings, highest first

1. **High · A symlink can select a different manifest.** Both lookups use `joins/../gates` (`tools/xtask/src/joins.rs:661,693`). In the scratch fixture, `apparent/joins` links to `../physical/joins`. The manifest at `apparent/gates/effectcraft.tsv` lists `X54 / AE029 / 0000000000000000`. Its counterpart under `physical/gates` has the current hash `9edbc7c11023a5dc`. The command below exits 0 with `X54  1`. Swapping the hashes exits 1. Removing the apparent manifest entirely also lets plain joins exit 0. **Fix.** Use one helper to take the parent of the caller's absolute joins path before following a symlink in its final component. Open `gates/<study>.tsv` from that parent in both modes. Cover relative paths and document how the helper handles terminal `.` and `..`.
2. **Medium · The report and hash check can validate different rows.** `gates` calls `run`, then reads the join and manifest again (`joins.rs:688–718`). The snapshot fixture supplies a valid two-case AE029 to `run`. Opening the manifest FIFO confirms the join has been read. The fixture then atomically replaces the join with a one-case AE029 and places its matching hash in a regular manifest at the FIFO's former path. The running command exits 0. A stable rerun exits 1 with “at least two case: clauses.” The separate `join_lines` parser also lets `--hash` print a digest for a 13-column line with a trailing tab. **Fix.** Parse each table once per invocation. Keep the parsed status and raw line together, and use those same rows and manifest entries for coverage and hash comparison. Have `--hash` use the same TSV parser.
3. **Low · A previously valid plain invocation now exits 1.** With `--fixture` linked to the unconverted scratch joins directory, `joins "$docs" --fixture` exits 0 on `19a2e69` and 1 on `5c92776` (`joins.rs:605`). `./--fixture` still works. **Fix.** Reserve only the exact single-token flags `--gates` and `--hash`.

## Reproduce

From plugins-home. The scratch scripts recreate their fixtures.

```sh
repo=$PWD
docs=$repo/docs
cd ~/.cache/rv02-1213
target/debug/xtask joins "$docs" --gates effectcraft apparent/joins
timeout 15s python snapshot.py "$repo"
base-target/debug/xtask joins "$docs" --fixture
target/debug/xtask joins "$docs" --fixture
target/debug/xtask joins "$docs" --hash effectcraft AE029 trailing-tab/joins
python probe.py "$repo"
```

## Verification and limits

49 nextest tests passed with 3 build jobs and 3 test threads. Fmt and Clippy passed. The 29 CLI probes covered CRLF (same hash), trailing tabs, tab and path-like IDs, relative paths, uppercase hex, a missing FilmCraft manifest during plain joins and AE029 in two studies (FilmCraft rejects the foreign ID). No panic call, unchecked input index, comment or lint suppression was added to production code. The installed binary, the scratch build and the parent each emitted the same 779 lines and 7,281 bytes for plain joins on the installed, unconverted tables (`cmp`).

Plain joins checks manifest membership for converted rows. The direct stale and unconverted fixtures both passed plain joins and failed `--gates`. Use the host's `--gates` command for conversion acceptance. The reviewer still owns the required row list and test meaning (P02, W8 “Host conversions”). No installed manifest or executable host conversion was available to verify.
