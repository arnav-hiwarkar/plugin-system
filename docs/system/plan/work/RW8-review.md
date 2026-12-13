# RW8 · Second-model review of W8 (implementation order)

13 December 2026, 15:08 UTC. Reviewer: Claude Opus 5.5, high. Read-only. Home `be8ca5d678b3`. Pins: K `7c9c70be34e1`
(archive `68bd8c3e27f5` not needed), EC `c365cc90aa69`, FC `05825bc05f5a`, all read with `git --no-lazy-fetch show/ls-tree`.
Nothing was built. One command was run: `cargo nextest run` argument parsing in an empty scratch folder.

**Verdict: hand over with listed fixes.** No cycle. No missing roadmap edge. No batch where two packages both change
K `Cargo.toml` or EC's kit pin. Two findings change the plan before handover (1, 2). Four are local text or batch
fixes (3–6). Three are corrections that change nothing in the order (7–9).

## What holds

- **Graph.** I rebuilt the roadmap's Requires column (roadmap.md:63–85): 23 gates through F5. The longest chain is
  Base → E0 → A → E1 → E2 → E3 → E4 → E6 → E7 → E8 → F0 → F1 → F2 → F3 → F4 → F5, **16 gates**. This matches W8:7. Every
  roadmap edge appears in W8's Needs column, for example A ← 05, 07, 08; E2 ← 16, 23, 24; F0 ← 05, 14, 36, 37; FC Draft ← 09,
  14, 37. W8 adds serial edges but drops none. No cycle.
- **Batches.** Every batch number is 1 + the highest batch among its Needs. The path in W8:87 has 30 packages, and each
  edge in it is a real Needs entry. Exactly 15 batches hold two packages, as claimed.
- **CI claim.** True. `.github/workflows/` at K `7c9c70be34e1` holds only `ci.yml`. EC `c365cc90aa69` holds 18
  upstream files and FC `05825bc05f5a` holds 15. None of the three pins has `run-gate.yml`.
- **X46 placement.** 17 (batch 9) comes before E1, E2, F0 and the first guest execution (30, batch 18). The cited
  defect is real: K `crates/ext-store/src/store.rs:161` `install_staged` and `:200–202` enable the entry for every
  named app.
- **S1/S2 placement.** 25 (batch 14) closes the file hole after Trust (24) and before the first guest code runs (30).
- **X54/X63 placement.** FC rows (04) come before EC rows (06), as X54 asks (README:43). Both come before E0.
- **F5 = L1.** This does not contradict the roadmap or the chapters. See roadmap.md:59, filmcraft.md:1100 ("Withhold
  public L1 until … the F5 repeat") and filmcraft.md:1110 ("must come back under `adapter.lines` before L2 (§7,
  X7)"). The only conflict is inside W8 itself (finding 5).

## Findings, most severe first

**1 · Every `T` command and both Base controls fail before any test runs. This changes the plan.** W8:35 expands `T` to
`cargo nextest run -j 3 -p crate --test-threads 3 test`, and W8:26 uses the same form. In cargo-nextest 0.9.151,
`-j` is short for `--test-threads` (`run --help`: "-j, --test-threads <N> … [alias: --jobs]"). Build jobs use
`--build-jobs`. Measured: `cargo nextest run -j 3 -p x --test-threads 3 y` stops with "the argument
'--test-threads <N>' cannot be used multiple times". This is the failure seen with plugins-home xtask. Under W8:32 a
setup failure earns no behavioural red. So packages **02, 11, 15, 17, 19 and 22** currently have no command that can
fail for the right reason. Neither do the cryptomatte and EXR Base controls. Fix in W8:26 and W8:35:
`cargo nextest run --build-jobs 3 -p <crate> --test-threads 3 <test>`. The test anchors are correct:
`fx_depth.rs:318` and `:347`, `exr_planes/tests.rs:875`, packages `effectcraft-gpu` and `effectcraft-media`. Note that
`cryptomatte_` also matches `:266` and `:365`.

**2 · Owner waits on the critical path are listed but not scheduled. This changes the plan.** All 30 critical-path
packages belong to writer slot A (finding 7). Three owner dependencies sit on that path:
- **Publishing.** K changes reach EC and FC only after a push and a re-pin. W8:23 says so, and the workspace learning
  says there is no `[patch]`. Pushing needs the owner (workspace CLAUDE.md, "Ask the user before: push"). On the path,
  01, 11, 13, 15, 17, 19, 21, 23, 24, 25, 27–31, 35 and 37 each move a kit pin. W8:20 lists "publishing" among the owner
  approvals, but no row or batch shows the wait. *Replacement for W8:20, new first bullet:* "Before batch 1, ask the
  owner for a standing authorization to push the project branches of the registered K, EC, FC and L forks for this
  unit. Without it, every pin-moving A package waits for the owner."
- **L does not exist yet.** 13 (on the path, batch 7) moves EC's L pin, and that needs 10 and 12 published to a
  writable fork. W8:16 says "still to confirm". The home rules call `plugins-craft-libs` history only. EC's
  `Cargo.toml` has 44 `storytold/craft-libs` entries at four revisions (`842aedc`, `33be356`, `241ed38`, `1f6c3a2`).
  FC's has 46, all at `51ae85b`. *Add to W8:20:* "Owner gate before batch 5: name the L fork and its base revision.
  13 and 14 must move to that same L revision."
- **There is no Tier 2.** 25 requires the "Tier 2 `saved_file_value_cannot_authorize_media_read` …" tests before E2
  (W8:116). Goals step 1 asks for three green Tier 2 runs at exact SHAs, and W8:26 keeps that requirement. No pin has
  a gate workflow (see "What holds"). W8:26 leaves CI out of the estimate, but no package or owner gate provides it.
  *Add:* "Owner decision before batch 1: restore a targeted gate workflow on the forks, or name its replacement. Until
  then each exit names the local command and records 'CI owed'."

**3 · The "auto-discovered tests" escape does not exist in EffectCraft.** EC enforces one integration-test binary per
crate. `xtask/src/test_binaries.rs:1–10` runs as a Lint leg (`xtask/src/main.rs:935`), its `EXCEPTIONS` list is empty,
and EC `AGENTS.md:51` states the rule. So 08's `EC project/tests/old_reader.rs` (W8:48) would fail EC's own lint.
Every new EC test must also add a `mod` line to `crates/<c>/tests/it/main.rs`. That file is then shared within a batch
in two pairs that touch the critical path:
- **25 + 26.** 25's validator lives in `engine/src/cmd/prop.rs` (W8:105). 26 edits `engine/src/session/edit.rs`.
  25's `tests/it/gate.rs` names no crate.
- **31 + 32.** Both edit the new `crates/plugin-adapter`, which does not exist at `c365cc90aa69` (only `crates/plugin`
  does). `raster.rs` and `persistence.rs` both need a `mod` line in its `lib.rs`.

*Replace W8:22 "All other B work uses existing targets or auto-discovered tests" with:* "In EC, tests are modules of
`tests/it/main.rs` (`cargo xtask test-binaries`). A owns each shared crate's `tests/it/main.rs` and `src/lib.rs`. B
hands its `mod` lines to A at merge. Name the crate for every test path." *In 08:* `crates/project/tests/it/{main,old_reader}.rs`.
FilmCraft states the rule only as SHOULD (`AGENTS.md:51`), and its engine already has four separate test binaries.

**4 · 33 (E6, on the path) and 34 (EC stamps) share their meaning.** E6 must change "equal-size source identity" and
get the same output warm as cold (W8:73, roadmap.md:77). EC keys source identity by `FileStamp::Native { len, modified }`
in render (`crates/render/src/cache.rs:1147–1319`). 34 changes stamp validity at the same time. Either 33 passes on
semantics that 34 then changes, or 34 must edit render's cache key, which 33 owns. *Fix, no change in length:* give 34
"Needs 32, 33" and batch 21, paired with 35 (whose files are disjoint). 36 already waits for 35, so the critical path
stays 30. State that 33 owns `render/src/{cache,reads}.rs`.

**5 · The X7 "recovery" is a relabel, not a saving.** The arithmetic is right: 8×35 + 37×55 + 200 = 2,515. F-27 and
F-29 are L, and F-30 and F-43 are M (W06 lines 28, 30, 31, 44). 10 + 10 + 5 + 5 = 30 gives 2,485. The fallback gives
2,515 − 110 = 2,405, and the 60-line case gives 2,700 − 120 = 2,580. But S2's 35/55 already price "real shared helpers"
(S2:27). S2:37 already names one shared coverage/staging primitive on these four seams as the condition for any lower
figure. W8:124 adds per-seam targets and states the same condition. The 15-line margin is 0.6% of the cap. One
assumption, an L seam at 60 lines instead of 55, moves FC by 185 lines (S2:35). Row 45 also lists "X7" among F5's
matches, but W8:122 says F5 cannot certify L2. *Replace W8:124's sentence "That gives **2,485 lines**, 15 spare" with:*
"If measured at 45/45/30/30, the paper total is 2,485. This is a target, not a recovery. X7 stays open until an L2
count." *In row 45 replace "and X7" with:* "and the L1 adapter count with its L2 projection (X7 stays open)."

**6 · Row 02 duplicates work that has landed.** After W8's base `36e6e520d0ae`, commit `2c2f51c` added the
`+converted` check in `tools/xtask/src/joins.rs:347–374`. It requires two or more `case:` clauses, rejects a repeated
input, requires distinct expected outputs and requires `null:`. Its tests are `tools/xtask/tests/joins.rs:114–146`.
X63 was decided at `2a4a0fb` (README:51). *Replace 02's exit with:* "`T xtask gating_rows_cover_required_ids`:
reject an unmapped gating ID, a deliberately unmarked row and a stale source hash, and add `--gates`. The structure
check is already in `joins.rs`." Resize 02 to about 100–200 lines. W8:20's "Check the X63 disposition before 02" is
now met.

## Corrections that do not change the order

**7 · The serialization reason is wrong, and "30" is the length of slot A's queue.** W8:11 says A and "the first Kit
membership change" both touch K `Cargo.toml`. That reason fails twice:
- K uses `members = ["crates/*"]` (`7c9c70be34e1` `Cargo.toml:3`), so a new crate changes only `Cargo.lock`.
- The first membership change is 01 (K test/runner and CLI, batch 1), not A.

The real constraint is that A is the only K writer. The roadmap lets Kit start at Base (roadmap.md:68). All 30
critical-path packages are A packages, while B is idle in 15 of the 30 batches. Any slip in A moves the end one for
one. *Replace W8:11's first two sentences with:* "A is the only K writer, so Kit 1–4 (11) queues behind A (09). The
roadmap would let Kit start at Base. The critical path is slot A's queue."

**8 · Hard-counterexample search came back empty.** I checked all 15 pairs: 01+02 through 21+22, 25+26, 31+32, 33+34
and 43+44. Under W8:22 only A touches K manifests, K locks or EC's kit pin, and I found no B row that needs them. The
closest case is 31+32, which W8:11 already handles: if E5 needs a K change, that change goes back into the preceding
interface package.

**9 · Smaller points.**
- EC and FC patch egui to different fork commits: EC `Cargo.toml:263` `b9770908`, FC `Cargo.toml:174` `c4550042`.
  13's "one resolved UI type universe" can only mean one per host.
- 01's `G provenance` needs the runner that 01 itself builds. Give 01 a `T` exit for the runner first.

## Not verified

- The meaning of every converted row, and whether later batches need different sizes.
- Whether 15 and 16 share an EC crate: 15's "EC inspect fixture" names no crate.
- Whether FC 43 and 44 share `crates/engine/tests/it/main.rs`. This is likely, but FC does not enforce one binary
  per crate.
- Whether `2c2f51c` passes on this machine. I ran no xtask build or tests.

Counts: 9 findings. 2 change the plan, 4 are local fixes, 3 change nothing in the order. 0 cycles. 0 hard
counterexamples. 1 command class broken (6 packages and 2 controls).
