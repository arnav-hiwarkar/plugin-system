# RV2-PK-STORE · Second review of the placement record closing set

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV2-PK-STORE, file written 09:04 UTC, sha256 of
> the original `331332b9aef5390b…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:04 RV2-PK-STORE · w5/RV2-PK-STORE/RV2-PK-STORE-final.md · 331332b9aef5390b · THREAD
> STOPPED. Exact residual for the leads: PK-STORE-r2:162–163 must stage the PC placing.rs:345 cache write (a cache
> shared across documents, source.rs:85,131–150) in the draft until adoption, and move the child check before
> execute.rs:336 (action recording already mutates history there, action_history.rs:90–92). All other sections ready
> for the storage vote. Note: signed PSD receipt contradicts prefer-removal; say whether FC source-handle keys are
> covered. **Delivered, not accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · RV2-PK-STORE · claude-opus-5-5 Medium · Archbox · review (reduced Template R)
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · source reading and arithmetic only; nothing built or run

Inputs relied on (SHA-256; cur files match cur.MANIFEST.sha256):
```text
pk/PACKETS.md 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445
w5/PK-STORE-r2/PK-STORE-r2-final.md ae013bc878c1047d4abbe67f4a7e4906d0cefdb06cfd5b479a8008c1c536bc72
w5/PK-STORE/PK-STORE-final.md 9a413ef7c2724e60f735a3947c2a4343a78a0aa38430ac8639e333a7f28ac161
w5/RV-PK-STORE/RV-PK-STORE-final.md 3029c5b1089d11f76db850d7d30e957796eb98a0a9261efc3b6ba08905f198b1
w5/RV-PK-STORE/RV-PK-STORE-m4-break-attempts.md ec50f98a76238956c8cd96a1f65e1e46be2d88321aaa09da945925547a51bb1a
cur/D19-placement-record-r3.md 49022fb881dd262456174a67fb9d78bba4b6698510bd6140628413e9e868484b
cur/D19-placement-record-r4.md 6fe497455e65bde3fac6bd58b9fa0ab4638fe0f145f5499924dc1c2e296ef565
cur/R19c-d19r2-review.md a00a9d6e87cf59720bcc2a952063b8d62c134b67d181745c0cf4baa0a054cc56
cur/R19e-d19r4-recheck.md 424026a5159c2a8f02cbb5e32e5ace1e2195d6b1bc10d1f114911d4e3732791e
cur/D44-structured-edits-r2.md d6d5fed181583aeae85f548af71c34e0b3f574f5ef280ce7c3cb152c1bdcb5f7
cur/D46-peer-inputs.md 2d34d041a320c4598f184528ee7fbe228cf917a976e0fed1c8e351b8501098c0
cur/R46-peer-inputs-review.md 39e198231594da6d3241fa4a5a0bd55f6512475db59527167da38843e2638971
cur/cases.tsv 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23
.projectash/design-worker-1215.md 335546c4730634d9ef5570a7f9945d772928069b627fc29673681c2f59e0b3d0
```

Milestones: RV2-PK-STORE-m1-citations.md, -m2-arithmetic.md, -m3-replay.md, -m4-break-attempts.md (this folder).
Cases loaded as a set: 300 unique IDs, AE 100, PR 100, PC 100 (counts). No case credit follows.

## Findings

- **M1.** 16 new or changed citations (count): 13 exact, 2 moved (EC edit.rs:63 → first sync :61; RV-final
  :52–89 → :55–83), 1 exact line with a wrong description: PC placing.rs:345 is a process-wide static cache
  (source.rs:85, :131–150), not a "private cache insertion" (X:162).
- **M2.** Every new number recomputes (count of errors 0): 16/20 control, 63/2 → 32 versus binary64
  31.499999999999996 → 31, 6 + 8 + 8 = 22, 4 + 9 + 2 = 15, 12 attempts with 6 named.
- **M3.** RV change 1 closed, change 3 closed, change 2 closed in words only (counts 2/0/1). X:317's "3 closed"
  overstates by one.
- **M4.** Four new attempts: 0 same, 2 refused, 2 wrong (counts). Both wrong results are PC seam placement:
  A, a failed parent leaves the child in the shared source cache (observable via source.rs:153); B, a gate at
  execute.rs:364 refuses after :336 already cleared coalesce and opened a visibility capture
  (action_history.rs:90–92). C (Save As versus shared-window job) and D (FC handle keys) refuse safely; D needs one
  sentence on whether handle keys are in the qualified profile.

## Verdict per section

| X section | Verdict | Exact change |
|---|---|---|
| Decision for both leads, X:31–45 | Accept | None |
| Continuity, X:47–97 | Accept | None. RV change 1 is answered with fixtures X:94–97, :264–265 |
| Checked content and freshness, X:99–142 | Accept | None for direction and arithmetic |
| RV change 2 and seams, X:144–164 | Revise | X:162: replace "validate again before :343 encode and :345 private cache insertion" with "validate before :343; redirect the :345 `cache_put` into the draft and install it at adoption". X:163: move the child gate ahead of `edit_with` (before execute.rs:336). X:159: ":63" → ":61" |
| Transfer and delivery, X:166–226 | Accept with one wording edit | After X:178 state whether keys in source media handles are qualified (offset rule) or a named refusal |
| Proposed replay outcomes, X:229–273 | Accept | Add M4-A and M4-B as rows to the PC child fixture X:267 |
| Grouped dispositions, X:275–296 | Accept | None; counts reconcile |
| Residuals and owners, X:298–320 | Revise | X:317: "2 closed, 1 closed in words only (PC seams)" until the X:162–163 edit lands |
| Vote sheet, X:322–332 | Accept | PSD row: the leads should note that the packet rule "prefer removing a feature to adding a mechanism" favours the alternative (pixel-only, no signing key); X's choice adds host signing and issuer trust |

## Residuals

1. PC seam placement for RV change 2 (owner PC editor, G1): the two edits above. Text-only; no new mechanism.
2. FC handle-key scope (owner FC editor, G1): one sentence.
3. PSD origin choice is a lead decision with a simplicity cost on X's side. Not a defect.
4. Unchanged from RV-PK-STORE: no installed writer, fault injection, signed Result reopen, decoder round trip or
   measurement. All release gates stay closed; storage vote only.

Observed: pin source lines quoted above. Inferred: the cache and history leaks follow from that code under X's
seam list. Proposed: the edits. Nothing was executed.

**Residual for the leads: X:162–163 must redirect PC placing.rs:345 `cache_put` into the draft and move the child
gate before execute.rs:336; all other sections are ready for the storage vote.**
