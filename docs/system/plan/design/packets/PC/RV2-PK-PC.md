# RV2-PK-PC · PhotoCraft independent review of closing set r2

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV2-PK-PC, file written 09:11 UTC, sha256 of the
> original `131de52df73a02a9…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: (none) **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · RV2-PK-PC · gpt-6.2-sol Medium · Archbox · review · editor pins
plugins-photocraft f488dbacd4bb, plugins-effectcraft 212e73e0a0af, plugins-filmcraft 9a5b06ca4b9f;
plugins-home 1ac31f9486b7. Input SHA-256 prefixes: worker brief 335546c4730634d9, PACKETS 0407f4e1315b6408,
PK-PC-r2-final 5c38fb5726093f71, RV-PK-PC-final 0d170cc2eb93ccb2, writer M1 dec65f07d42c12838,
M2 132fb09eb3ad6e7f, M3 af1c5d0dcc51539bf, M4 a8c33008baca3b6d, AM1 3eba734758ddb944,
D08 r3 6d5c00e90fc85354, R47 d620a85654610ed5, cases.tsv 2b9705b1b5a2dbde,
XPS.tsv 0100f8b7f0e6e481. The cur/ digests match the manifest.
Source reading and arithmetic only; nothing built or run.

**Revise before the two-lead vote.** The landing merge, quantizer allowance and repeated linked reads
hold. The first-release recipes for locked alpha zero, transitive cache reuse and file publication
still admit outputs that violate their own contract.

## Verdict by section of X

| Section | Verdict | Exact change or reason |
|---|---|---|
| 1. Deciding findings | Revise | Keep default Background, Q bounds, private cache. State local decode reuse only and serialize actual rename with revocation. |
| 2. Strongest examples | Revise | Retain the same-stamp second export. Add changed grandchild under an unchanged parent and a linked replacement while the read is open. Extend the lock fixture to stored zero alpha. |
| 3. Required changes | Revise | Write-back open, current Use and final handoff open, landing/coverage closed in design with named tests. Remove “rasterize with history” from the legacy error because M3 cuts that repair. |
| 4. Replay summary | Revise | Label walk 3 terminal outcome as refused. The writer's 2 same, 5 refused and 1 correct then account for eight prior walks. §5.3 latency stays open. |
| 5. D08 section verdicts | Revise | Carry locked-zero semantics into §8 and fresh transitive closure plus a commit gate into §§5.1 and 6–7. PC's native F32 is Straight and B5 uses divide/reload; replace writer M1's “direct P” label. |
| 6. Vote sheet | Revise | Update rows 2, 4 and 7 to specify the invariants below. Rows 1–2 retain their AM1 C4/C5 dependency. |
| 7. Limits | Accept with updated source anchors | Both Export As proxy calls and headless writer backends are located. Decoder inventory, latency, installed fixtures and import parity are open. |

## Three required changes for the first release

1. **PhotoCraft and signal owners, L-011/L-053/L-057.** For locked pixels whose original alpha code is zero,
   preserve all original words in the Image path. Keep F-M2h's normal opaque locked success. Add a raw
   sample to the same fixture at (255,0,0,0), guest blue at alpha .25, k=1, and demand unchanged bytes.
   Step 6 currently stores (0,0,255,0), a hidden RGB edit that AM1 B3 reserves for Straight. Anchor the
   default document at plugins-photocraft/crates/engine-core/src/cmd/table/store/file_menu.rs:34, :49 and
   plugins-photocraft/crates/doc/src/lib.rs:1204. Use encoded Q inputs in the bound fixture.
2. **PhotoCraft adapter owner, L-022/L-033/L-061.** Cache a decoded local node keyed by content and decoder
   context. Traverse its linked edges and derive the transitive verdict from every Use's own captures.
   A same-hash parent can point to a newly replaced grandchild. Keep the fixture that replaces an open child
   during export and verify handle/path identity through capture, with the prior target intact on refusal.
   Source precedents are plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:103–119, :384–387
   and D08 r3 lines 103–109. Gate S63 at both proxy callers and its protected result handoff, or defer the
   worker preview. Call sites are plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:955, :991, :1003.
3. **PhotoCraft sink owner, L-022/L-033/L-061.** Make the authority check and actual rename one ordered
   operation against revocation. Check each replacement attempt, including retry. Refuse protected output
   through any writer that cannot share that boundary. Extend F-V4 to force revocation after a final-epoch
   sample and after a failed replacement, with a pre-existing target and temp cleanup assertions. Check
   desktop and headless backends independently. Actual commit sites are
   plugins-photocraft/crates/format/src/atomic.rs:576–591 and
   plugins-photocraft/crates/automation/src/workspace.rs:249. Headless dispatch is
   plugins-photocraft/crates/automation/src/headless.rs:538–544.

## Independent results and release limits

- **Arithmetic.** At encoded U8 0x3b008080 and U16 0x37000080 the stored code is 1 for each. Exact errors
  are 0.5000000298023224 and 0.5000000001164153 code. Two binary32 rounding errors plus half a code give
  bounds 0.5 + 2^-16 = 0.5000152587890625 and 0.5 + 2^-8 = 0.50390625 code. The checked equality is to Q.
  Locked U8 opaque test passes on paper. The unlocked .001 case rounds to zero at U8 and to 66 at U16.
- **Counts.** H1, H2, H3, I, P, F0A, VE, B, Q, F, L give 11 first-release landings. R and T give 13
  total. The 300-case set contains 100 PC IDs and equals the final XPS block on those IDs. Counts
  19 routed, 72 gap, 5 cannot and 4 unknown. PC111 needs the separate fine-hair reference.
- **Four new walks.** Locked Background's hidden RGB changes (wrong). Child replaced during capture
  triggers the specified abort (refused, stable reader required). Fresh bytes for a grandchild with a
  cached native-only parent verdict can be ignored (wrong). Revocation between sample and actual rename
  can publish unless the guard serializes both (wrong). Count 1 refused, 3 wrong under the described
  paths. These are design deductions.
- **Open release evidence.** Leads still decide AM1 C4/C5. Installed tests must establish actual final
  bytes, decoder coverage, legacy byte preservation, no-plugin parity, proxy and writer guards, and
  read/hash latency. Child import re-rendering remains unverified. No permission or author-code expansion
  is needed by these edits.

Before vote: preserve locked-zero Image words, rebuild each transitive verdict, and serialize rename with revocation.
