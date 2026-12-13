# P22 · Adapter budget (`xtask adapter-budget`)

W8 package 22, X7. Code: `tools/xtask/src/adapter.rs` (`budget`, `HookRange`, `Budget`), dispatch in `src/main.rs`, 14 new tests in `tests/adapter.rs`. Usage: `xtask adapter-budget <app-root> [--limit N]`, default 2,500 ([limits.md:284](../../limits.md)). The formal count reuses the `adapter-lines` lexer and walker, so there is one implementation. Hooks come from `crates/plugin-adapter/hooks.tsv` (`path	start	end`). The output is TSV: `formal`, `hooks`, one `hook` row per range, `conservative`, `limit`.

**Checks run** (from `tools/xtask`): `cargo fmt --check` passed. `cargo clippy --all-targets -j 3 -- -D warnings` passed. `cargo build -j 3` passed. `cargo nextest run --build-jobs 3 -E 'binary(adapter)'` passed 16 of 16. The full `cargo nextest run --build-jobs 3` passed 66 of 67. The one failure is `products::studies_keep_their_own_sources_and_evidence`: it expects 101 craft-anything doc rows and finds 112. That test reads `docs/` and uses no code changed here. It is not caused by P22, but it was not re-run at the base commit.

**Counts in the tests.** 2,500 formal lines pass and 2,501 fail. The extra line sits in `src/projection/frame.rs`, two module levels down, so a counter that reads only `lib.rs` sees 2,498 both times. In the hard counterexample, 2,400 adapter lines plus 300 projection lines move into the engine behind `use plugin_adapter as pa;`. With only the `use` line listed, the tool reports 300 unclassified hooks. With all 301 lines listed, it reports conservative 2,701 over 2,500. Either way the app fails. A conservative count of 100 passes under `--limit 100`, and 101 fails while formal stays at 90.

**Falsification.** Each check was disabled in turn from a saved copy, the adapter tests were run, and the file was restored (`cmp`). Every mutation turned at least one test red:

| Check disabled | Red tests |
|---|---|
| Nested modules (count `lib.rs` only) | `one_line_over_in_a_nested_submodule` |
| Overlap check | `through_overlapping_ranges` |
| Stale range check | `through_a_stale_range` |
| Alias tracking | `through_an_alias`, `through_a_reexport`, `through_a_glob_import`, `through_overlapping_ranges` |
| `#[path]` resolution | `through_paths_and_includes` |
| Unclassified check | 5 tests |
| Cargo dependency rename | `through_crate_names_set_in_cargo` |
| Conservative check | `when_only_the_conservative_count_is_over`, `through_an_alias` |
| Symlink refusal | `through_a_symlinked_source` |

**Hidden-wiring routes the spec missed, now checked:**

- The crate identifier comes from the adapter `Cargo.toml` (`[lib] name`, else `[package] name`), not the fixed name `plugin_adapter`.
- Renamed dependencies count in both forms, `x = { package = … }` and `[dependencies.x]`, in any `Cargo.toml` under the app root.
- A target `path` in the adapter `Cargo.toml` moves the crate root outside `src`.
- Use-tree aliases and item imports (`use plugin_adapter::{emit as fire}`) are tracked. Cross-file re-exports are tracked through `::name` paths, as in `crate::pa::` and `engine::pa::`.
- Glob imports of adapter items are refused.
- `cfg_attr(…, path = …)` is checked.
- `include!` with a computed path is refused, which covers generated code from `build.rs` and `OUT_DIR`.
- `#[path]` or `include!` naming an uncounted file inside `src` is refused, such as a `.txt` file or `tests.rs`.
- A live `mod tests;` or `mod examples;` is refused.
- Symlinked `.rs` files or directories are refused. This also changes `adapter-lines`, which used to skip them silently.
- An app root under a directory named `tests` or `examples` is still counted. For budget runs, the skip rule now looks only at the path below the app root.

**Known gaps, not checked:**

- `@generated` is a self-applied marker, so a handwritten file can opt out of both counts.
- Method calls through an imported adapter trait name nothing on their line.
- Projection moved into an engine crate that uses only app or kit types, and never names the adapter, looks like ordinary app code. That needs a review, or a rule against kit crates outside the adapter.
- Proc macros and `macro_rules!` that emit adapter paths built from strings are not traced.
- `#[macro_use] extern crate` lets macros be used without the crate name.
- `super::name` reaching a private import counts only when written as a path. Unrelated `::Name` paths can collide with an imported adapter name (renaming the import avoids it).
- Test files in `tests/` or `tests.rs` that are wired live from outside the adapter are not checked.
- Offsetting new adapter lines against deleted old-loader lines needs a human or diff review.

No real app has `crates/plugin-adapter` yet, so this has only run on test fixtures. The diff is about 790 lines in `adapter.rs` after rustfmt, above the 180–320 estimate, because of the checks listed above.
