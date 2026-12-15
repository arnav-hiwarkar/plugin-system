# RV3-PK-IMPL-ORDER · Implementation order delta review

15 December 2026 · RV3-PK-IMPL-ORDER · GPT-6.2 Sol Medium · EC 212e73e0a0af, FC 9a5b06ca4b9f, PC f488dbacd4bb.
Source reading and arithmetic only; nothing built or run. The previous reviews stand.

**Verdict — ready.** The full unified diff was printed and inspected. It contains the requested handoff and fixture
changes and their associated headers, cross-references, closure entries and vote-sheet wording.

| Check | Decision and evidence |
|---|---|
| Handoff authority | Accept. R3:31–48 points to the three r3 handoffs at the verified digests below. It replaces “review pending” with HR:8–13 and identifies the local D1 fixture as controlling CLI r2:217. R3:330 and :338 carry the reviewed status forward. |
| PhotoCraft Copy | Accept. R3:154 links to Writer C/P5 at :274–281, matching A:269–298 and IR:66. Activate B after checked send and before receipt while A's original caller and receiver remain live and authorized. For both creation and approved replacement, only A receives one typed PublishedUnconfirmed with the corresponding durability warning, original destination and parent EIO. A retains the EIO success-effect exclusions. B must show zero reports, pending-state changes and success effects. This catches a handler that validates A and routes the report to the active document. |
| Pack frozen-input loss | Accept. R3:105 and :331 match K:157–161,174 and IR:65. First damage the export and add a forbidden live branch, then require Pack to republish committed A. Restore valid byte-identical live inputs before each isolated loss of frozen source, frozen generated input or recorded pin. Trace through refusal and reject any attempted live fallback even when the command exits nonzero with empty stdout, unchanged export and no publication. A fallback attempt followed by refusal fails the trace. |
| Merge order and scope | Accept. The dependency graph sections compare byte-for-byte. R3:51–82 retains kit → EC → FC → PC and pins merged revisions before consumers. The diff contains no other substantive change. |

Pending PK-A5-NATIVE-REV (L-004) slots into the coder index as an EC engine prerequisite immediately before
Review EC (R3:123) and an FC engine prerequisite immediately before Review FC (R3:137). Make both prerequisites
explicit at the start of the Grant acceptance section (R3:222–229), before the atomic grant check consumes the
native revision. The pending unit is outside this verdict.

The integrator can carry the r3 index to the vote. The PC adapter and QA own the live receipt check. CLI and QA own
the per-loss Pack trace. Both checks remain to be exercised during first acceptance.

## Inputs

Paths starting with w5/, pk/ or cur/ are relative to the design cache. Digests are the first 16 hex of SHA-256.

| Key | Path | Digest |
|---|---|---|
| R2 | w5/PK-IMPL-ORDER-r2/PK-IMPL-ORDER-r2-final.md | 5842bce73a38f0fc |
| R3 | w5/PK-IMPL-ORDER-r3/PK-IMPL-ORDER-r3-final.md | e0c4d407335a4e9f |
| RV | w5/RV-PK-IMPL-ORDER/RV-PK-IMPL-ORDER-final.md | 2189731bf10e26fe |
| IR | w5/RV2-PK-IMPL-ORDER/RV2-PK-IMPL-ORDER-final.md | 910deae6ac4a4cf7 |
| K | w5/PK-HANDOFF-EDITS-APPLY-r2/PK-HANDOFF-KIT-CLI-r3.md | 540663296e082aa9 |
| S | w5/PK-HANDOFF-EDITS-APPLY-r2/PK-HANDOFF-SDK-GLOW-r3.md | a9a3585e73bbb984 |
| A | w5/PK-HANDOFF-EDITS-APPLY-r2/PK-HANDOFF-ADAPTERS-r3.md | 68c30c582d0582c3 |
| Delta | w5/PK-HANDOFF-EDITS-APPLY-r2/PK-HANDOFF-EDITS-APPLY-r2-final.md | bb765db2f687fb66 |
| HR | w5/RV2-PK-HANDOFF-EDITS-APPLY/RV2-PK-HANDOFF-EDITS-APPLY-final.md | 0d098dc230895820 |
| L-004 | cur/LIMITS.md:58 | b76454feca803b0ca |
| Brief | pk/PACKETS.md | 0407f4e1315b6408 |
| Worker instructions | .projectash/design-worker-1215.md | 335546c4730634d9 |
