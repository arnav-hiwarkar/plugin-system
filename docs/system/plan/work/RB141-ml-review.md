# RB141 · MailCraft MA119 round 3 recomputation

## Scope and inputs

Reviewed the installed row `docs/system/plan/work/P19-mailcraft-gates/mailcraft.tsv:84`, the committed Round 3 report `docs/system/plan/work/P19-mailcraft-gates/report.md`, and the pinned source commit `d5f3bbfe5acadac12db3ccb5381d8485bd2db382` in the read-only MailCraft checkout. The gate hash command printed `e5b0461e3676b03e`, matching `gates-mailcraft.tsv:2`.

For the source cross-check, `crates/vcard/src/lines.rs` at the pin unfolds CRLF plus the first continuation whitespace, and `crates/vcard/src/text.rs` `single` trims the ends of a one-line value. `crates/vcard/src/read.rs` parses `ORG` components on unescaped semicolons. `crates/model/src/address.rs` `same_mailbox` ignores case for the entire address, which is why the row separately states its local-part case rule. I did not build MailCraft or run the guest.

## Independent probe

Wrote a dependency-free Rust probe at `/home/ash/.cache/rb141-1213/probe/src/main.rs`, before consulting any writer cache. It implements the row's K9 enumeration, K10 OA and masking rules, K11 fold fixture, SplitMix64 stream and draw file serializer. Its only external command is `sha256sum` for the generated files. The eight derived draw seeds match the report.

Command:

```text
TMPDIR=/home/ash/.cache/rb141-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb141-1213/target cargo build --release --offline -j 3 --manifest-path /home/ash/.cache/rb141-1213/probe/Cargo.toml
/home/ash/.cache/rb141-1213/target/release/rb141probe
```

The build and run completed in under 10 minutes. Probe source SHA-256: `a2220d5584711ee4906677330c8bbc70ae428a2ef28dd4e1f6a235bb01a4bdc8`. Full stdout, including each of the 84 K9 lookups, is at [run.txt](/home/ash/.cache/rb141-1213/run.txt), SHA-256 `1085b88c23c4bfe2a8ff24386b5f40c6ea9e58fba802ec4b2291844d56abf16a`.

Key probe output:

```text
base=0x19132026 draw_seeds=[fdd94e74aebb26e5, e6a51aacca7e9fc8, d1d4dec504aa0e9c, 201170d9bd185494, 4c0bb386b9c0e940, 541c38b36dde34cf, bc7c58be36e909b4, 9e47f91a509fe28b]
K9 count=84 formula=7x3x2x2 errors=0
K10 rows=121 factors=13 OA_pairs_all_unique=true delete_row=0 removed_values=[0, 0, 0, 0, 0, 0, 0, 0] missing_pair_columns=0,1 levels=(0, 0) reduced_OA_valid=false
K10 applicable_level_pairs=520 uncovered=0 least_unmasked=1
K11 fold=space placement=before covered
K11 fold=space placement=after covered
K11 fold=space placement=between covered
K11 fold=tab placement=before covered
K11 fold=tab placement=after covered
K11 fold=tab placement=between covered
K11 unfolded_title=TITLE:a b-c d-e  f-a b-c d-e  f- normalized_title=TITLE:a b-c d-e  f-a b-c d-e  f- unfolded_org=ORG:Sea Co Ltd;Unit
draw 0 seed=0xfdd94e74aebb26e5 ToB=odf.b@EGstHE.ExaMple ToA|absent=bjx.a@XYIASF.ExAMPlE|tap.z@srnniq.example sha256 V0=eecedecbf6afc609def57b942b8996350dcb599ccd29e137a19716c0988bb3b2 V1=670092c04994472f63ace1e65fb679bf6ccc67126f0b60f36be842e57a67dddc
draw 1 seed=0xe6a51aacca7e9fc8 ToB=ukl.b@PjVqyp.ExAMPLe ToA|absent=brt.a@LlpxBH.eXAMPlE|saw.z@jdnkim.example sha256 V0=3266c2a6d231d23c3f1f3766ff3276743907fe4c2fef9ea40ce1fde996f1e675 V1=369095e4929160a434580ab9b6f72771c322d285e03633ed6e2e95a4f6fbe267
```

The four file hashes for draws 0 and 1 match the report exactly. K9’s 12 T cases produce a greeting, its 24 Z/none cases produce `missing`, and its 48 multi-address cases produce `several`; Cc, Bcc and Reply-To vary across each To shape. Thus the second-address counterexample is among the rejected `several` cases.

## Hard counterexample and falsifiable check

K10’s row `r=0` is `[0,0,0,0,0,0,0,0]`. The probe first checks every pair of OA columns has all 121 pairs exactly once. It then removes that row. The `(column 0, column 1) = (0,0)` pair disappears, and the reduced array check fails. The probe asserts both outcomes; the unmodified case passes and the deleted-row case fails.

## Limits

I checked all K9 cases, all 121 K10 OA rows and the report’s 520 applicable-pair count, the stated K11 fixture, all eight derived seeds, and file hashes for draws 0 and 1. I did not recreate hashes for draws 2–7, independently recompute K1–K8, test the guest against a live MailCraft process, or verify the report’s mutant failure counts. These are unchecked areas, not observed mismatches.

Verdict MA119: accept e5b0461e3676b03e
