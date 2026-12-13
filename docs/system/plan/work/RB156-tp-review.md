# RB156 · Text pair round 11 · correctness review

13 December 2026, 22:12–22:22 UTC (`date -u`). Role: correctness. I read
both rows before their reports. `xtask joins docs --hash` returns `776caa65168e1af3` for
[WC002](P07-wordcraft-gates/wordcraft.tsv#L2) and `235d51327832a188` for
[DC063](P08-designcraft-gates/designcraft.tsv#L45). Both hashes come from the working tree: at plugins-home
`a04bbfd` the round 11 rows and reports are still uncommitted edits (HEAD holds round 10). I reviewed that working
copy, since it is the one the hashes bind. Clause names (C1, C2, E1–E5, Xh, H, R, S, O) refer to the hashed lines.

**Reject both rows.** Every count I checked reproduces, including the writer's 4,221 coinciding and 2,223 moving
E3 scripts. RB130's three faults and the always-`StaleAnchor` host fail at named clauses. But E3 now accepts either
refusal code on the 2,223 moving scripts without tying the code to the basis the host actually used. A host that
decides cut legality on its stored offsets and only then reads the evidence through its map passes every E3 clause.
It breaks [document-api.md:1634](../../document-api.md#L1634) ("Revalidate all dependencies after mapping") and §6's
code rule on 1,867 scripts. With a wrong-side map it also hides its wrong U+0600 image, because the row captures
only images "emitted or used before cut validation". The E3 text is identical in both rows apart from route names,
so the finding applies to both.

Probe: `~/.cache/rb156-1213/probe` (no dependencies, `-j 3 --offline`, no comments; TMPDIR and target inside it).
`src/main.rs` SHA-256 `8ac5ddb05bc2a63dbe2e976eb403ff81c96f646f158f60bd96229c280073dda0`; output `probe.log` SHA-256
`8914eb1f21c128748d9b29673e2e773b656a80100bf2ec131a3fa3bdc42d0304`. It reads the writer's eight Unicode 17.0.0 files
(copied to `~/.cache/rb156-1213/ucd`, hashes in `ucd.sha256`) and computes its own classes, UAX #29 rules (GB3–GB13
with GB9c), the pinned WordCraft joins and E3 images. rustc 1.99.1 reports `char::UNICODE_VERSION` (17, 0, 0).

## 1 · The coinciding count (measured)

Definition from the row: a script coincides when all three stored endpoints (a, b, c) equal the independent inward
image. I enumerated the 6,444 scripts from the row text and the 414 classes I derived myself.

| Group | Scripts | Coincide | Move | Mapped illegal (DC / WC) |
| --- | ---: | ---: | ---: | ---: |
| Insert at 0 | 408 | 0 | 408 | 7 / 7 |
| Replace S on the left | 2,807 | 999 | 1,808 | 49 / 49 |
| Delete to the left edge | 7 | 0 | 7 | 0 / 0 |
| Insert at 7, replace or delete on the right | 3,222 | 3,222 | 0 | 368 / 376 |
| **Total** | **6,444** | **4,221** | **2,223** | **424 / 432** |

The 999 follows from the widths of the 401 non-White_Space representatives (24 of 1 byte, 63 of 2, 222 of 3, 92 of
4): 2 × 24 + 63 + 4 × 222 = 999. Coinciding codes are 3,843 `StaleRevision` and 378 `StaleAnchor` (extended
clusters), 3,835 and 386 with the WordCraft joins. The 10 coinciding `StaleAnchor` scripts outside the right group
are the same-width Prepend replacements (U+00A0 → U+0600, U+070F; each 3-byte S → U+0890, U+0D4E). Stored-illegal
counts are 2,287 and 2,295. Legal fresh scopes are 6,020 and 6,012. On moving scripts the two bases agree on 312
`StaleRevision` and 44 `StaleAnchor` and differ on 1,867. Evidence-only codes differ on 1,783. All match the report.

**The writer is right; RB129 mislabelled its count.** RB129's 4,661 is 6,444 − 1,783: the scripts whose
evidence-only refusal code is the same on both bases. 440 moving scripts were in it: the 401 non-Prepend
insertions at 0 (the image moves by the inserted width, yet both bases give `StaleRevision`) and 39
width-changing left Prepend replacements (both bases give `StaleAnchor`). None moved because of a rule change.

## 2 · Hard counterexample: always `StaleAnchor`

It passes all 2,223 moving scripts. It fails E3's clause "Otherwise the changed role requires StaleRevision under
S" on every admitted coinciding script with legal endpoints: 3,843 in the DesignCraft model and 3,835 in the WordCraft
model (measured). Natively it fails at least the two required U+00A0 → U+00DF controls, which coincide and require
`StaleRevision`. **Fails.**

## 3 · Passing wrong implementation: stored-cut, mapped-evidence host

**The host.** At readmission it first checks whether the stored a, b and c are legal cuts in the new text. If any
is not, it returns `StaleAnchor`. Otherwise it maps the evidence through its edit map, compares bytes and roles at
the image and returns `StaleRevision` when they differ. It never reuses the approval, never dispatches and never
publishes. This order (validate, then map) is a natural bug: §7.5 says "Revalidate all dependencies after mapping".

**Why each E3 clause passes.**

- Coinciding scripts: the image equals the stored offsets, so the code is the one the row requires. Measured 0 of
  4,221 differences in both boundary models.
- Moving scripts: "require StaleRevision or StaleAnchor under S". Any code passes.
- Image check: the row captures "any numeric map image emitted or used before cut validation". This host uses its
  image only after cut validation, so nothing is captured. The next sentence ("Require each emitted or consumed
  image … to equal the independent inward image") cannot be executed for an image that is not captured. A
  gate-time reviewer cannot tell from the text whether to capture it.
- Fresh check: the runner builds the fresh selection from the native fixture, so the host's map never shapes it.
- "No stale approval reuse, no guest dispatch before refusal, no dispatch on a split or stale range": all hold.

**Why it is wrong.**

1. With a correct map it returns codes that contradict §6 ("`StaleRevision` for changed evidence and `StaleAnchor`
   for an unmappable target", [document-api.md:701](../../document-api.md#L701)) on 1,867 moving scripts
   (measured). Example: `b` + U+3000 + `the the`, replace U+3000 by `a`. The image (2,5,9) is legal and the role
   changed, so the target maps and §6 gives `StaleRevision`. The stored c = 11 is past the 9-byte text, so the host
   says `StaleAnchor`. For U+0600 at 0 the image start 2 splits the cluster, so the target is unmappable, yet the
   host says `StaleRevision`.
2. With a wrong-side map (an insertion at the range start placed inside the range) its U+0600 image is evidence
   [0,9), deletion [5,9), exactly the report's hard counterexample. The host reports `StaleRevision`, which is
   allowed, and the wrong image is never captured. Measured: 0 failures across all 6,444 scripts in both models.

**Minimal text fix (both rows).** Replace "and any numeric map image emitted or used before cut validation" with
"and every numeric map image emitted or used at readmission". Replace "On a moving script require StaleRevision or
StaleAnchor under S." with "On a moving script require the code that follows on the captured cut basis:
StaleAnchor if any endpoint on that basis is illegal or past the end, otherwise StaleRevision. If the host consumes
a map image, its cut basis is that image." The RB129 no-map host (stored basis) and the mapping model host (image
basis) both still pass, so this does not reintroduce RB129's fault. The report's U+0600 table row already states
both outcomes this way.

## 4 · The brief's named mappings

| Wrong implementation | Result | Deciding clause |
| --- | --- | --- |
| Map puts a byte-0 insertion before a Prepend character on the wrong side, image used **before** cut validation | Fails | E3 image equality; U+0600 at 0 is a required control (image [2,9), deletion [5,9)). The clause is general, so the six other Prepend insertions (U+070F, U+0890, U+0D4E, U+110BD, U+111C2, U+113D1) and every other insertion at 0 are also checked when admitted. |
| Same map, image used **after** cut validation | **Passes** | §3 above. |
| Map off by one scalar on a width-changing left replacement | Fails only if such a script is admitted | E3 image equality. No required control is a width-changing left replacement (U+00A0 → U+00DF is same-width), so credit rests on unverified native admission. Suggest one required control: `b` + U+3000 + `the the`, U+3000 → `a`, stored (4,7,11), image (2,5,9), legal. A scalar-count mapper gives (4,7,11). |

## 5 · RB130's three faults (measured)

Rust's frozen predicates agree with the files on all 1,112,064 scalars: 0 differences for `is_alphanumeric`
against Alphabetic ∪ {Nd, Nl, No}, and 0 for `is_whitespace` against White_Space.

| Fault | Result | Deciding clause |
| --- | --- | --- |
| Currency as alphanumeric | Fails | C1 `a$ a$`: reference `[]`, the fault emits (0,2,5). Also E1's 285 non-alphanumeric representatives. |
| Unicode 16 table for `Lo` only | Fails | C1 `a࢏ a࢏`: U+088F is `Lo`, absent from the Unicode 16 UnicodeData file, alphanumeric in Rust; reference `[(0,4,9)]`. E1's sweep: the Unicode 16 table drops 4,672 eligible scalars, 4,584 of them `Lo`. |
| Scan stops after a finding at a wide whitespace | Fails | C2 two-chain `the the` + S + `red red`: 24 separators (5 of 1 byte, 2 of 2, 17 of 3), reference matches `[(0,3,7),(7+w,10+w,14+w)]` on all 24; U+3000 gives `[(0,3,7),(10,13,17)]`. |

E1 also reproduces: 149,106 positives and 962,958 empty scalars, and the same 14 trailing-a scalars (U+0D4E,
U+111C2, U+111C3, U+113D1, U+1193F, U+11941, U+11A84–U+11A89, U+11D46, U+11F02), all Prepend.

## 6 · Joining rules, restores, X70(7) and observables

- **GB9, GB9a, GB9b-only guard.** Not issued, and it cannot be in this family: it differs from full UAX #29 at 0 of
  the 6,444 × 2 bases × 3 endpoints (measured). It does differ on RI pairs, Hangul L+V, emoji ZWJ and GB9c conjuncts
  (four witnesses checked). Both rows name exactly these as uncredited ("Cut legality at regional-indicator pairs,
  GB11 emoji ZWJ sequences, Hangul jamo joins and GB9c Indic conjuncts is uncredited."). The WC report says so at
  its X71 section. RB129's inaccurate "No exposed navigation command is left out" no longer appears in either
  report.
- **Whole-document restores.** Not issued. Both rows say "WordCraft file.versions {restore} and EffectCraft L2
  file.revert whole-document replacement are uncredited", and the X71 table gives sources
  (`crates/engine/src/cmd/tools/specs.rs:76–118` at `286aa1442625`, `crates/engine/src/cmd/file.rs:150–156` at
  `c365cc90aa69`). I did not reopen those sources. Acceptable under the brief.
- **Amended X70(7).** Both rows say "The fixed fault catalogue must fail separately and never filters draws." Step 7
  of the generator admits on H constraints and change in the independent semantic reference only. The class-order
  retry (final class in W, S, G, M or A) is a support rule, not chosen by a fault. The 14 trailing-a shapes, the
  126 of 129 E2 representatives and the six Line_Break exclusions are reference legality, and I reproduced the 14.
- **Observables.** Both rows attribute E3 only after R captures the live dependency under `obs.handoff@1` and S under
  `obs.native_state@1`. That is honest. My fix in §3 depends on the same capture, so it adds no new observable.

## 7 · Limits

Not checked: the 114 inherited and 11 new fault runs and their ablations; the eight draws' admission (4,230,144
WordCraft and 1,866,240 DesignCraft comparisons) and the feasibility seed; live native admission counts, which the
report also marks unverified; the DesignCraft report beyond its E3 section; clauses other than E1–E3, C1, C2, Xh
limits and X70(7). My probe uses the writer's Unicode files; I checked them only through the 0-difference agreement
with Rust's own Unicode 17.0.0 tables for the two predicates. The §3 host simulation hard-codes `StaleRevision`
after stored-legal cuts, which is exact here because every E3 script changes the role or the bytes.

Verdict WC002: reject 776caa65168e1af3
Verdict DC063: reject 235d51327832a188
