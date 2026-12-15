# RV-PK-STORE · Placement record review

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV-PK-STORE, file written 08:56 UTC, sha256 of
> the original `3029c5b1089d11f7…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: (none) **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · RV-PK-STORE · GPT-6.2 Sol Medium · Archbox · review
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · home context 1ac31f9
source reading and arithmetic only; nothing built or run

SHA-256 of frozen inputs (cur files checked against cur.MANIFEST.sha256):
```text
pk/PACKETS.md 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445
w5/PK-STORE/PK-STORE-final.md 9a413ef7c2724e60f735a3947c2a4343a78a0aa38430ac8639e333a7f28ac161
cur/D19-placement-record-r3.md 49022fb881dd262456174a67fb9d78bba4b6698510bd6140628413e9e868484b
cur/D19-placement-record-r4.md 6fe497455e65bde3fac6bd58b9fa0ab4638fe0f145f5499924dc1c2e296ef565
cur/R19d-d19r3-recheck.md a5d83276423a8c3596e86f7337f11ed08cf71b1ec4abdbe5f99b550b6958dca7
cur/R19e-d19r4-recheck.md 424026a5159c2a8f02cbb5e32e5ace1e2195d6b1bc10d1f114911d4e3732791e
cur/R19c-d19r2-review.md a00a9d6e87cf59720bcc2a952063b8d62c134b67d181745c0cf4baa0a054cc56
cur/D44-structured-edits-r2.md d6d5fed181583aeae85f548af71c34e0b3f574f5ef280ce7c3cb152c1bdcb5f7
cur/R44-structured-edits-review.md ef5e594c89bb79077d0d2c762d495e78d8f2163ffafdb37527098d4384002b95
cur/D46-peer-inputs.md 2d34d041a320c4598f184528ee7fbe228cf917a976e0fed1c8e351b8501098c0
cur/R46-peer-inputs-review.md 39e198231594da6d3241fa4a5a0bd55f6512475db59527167da38843e2638971
cur/D40-validity-rule-r2.md 0bcc05c1246992d562ab90c28a67f74367199dfe6857f0e54013f26c20fcee54
cur/cases.tsv 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23
```

Operating context digests:
```text
.projectash/design-worker-1215.md 335546c4730634d9ef5570a7f9945d772928069b627fc29673681c2f59e0b3d0
plugins-home/RULES.md 24bdede6a85469f76a1749141ecca3945f212f2f7e26ad844e15f18b416b14a9
plugins-home/STATUS.md 43adac9aab5519378dd43336bc29f4645240a1378602803e31f97d693407c55a
plugins-home/docs/NEXT-WORK.md 534be560210efe7cb2f138cddf7a5732855c59fc7f29c9cf17d7f7649cba3e89
plugins-home/docs/system/plan/design/PARALLEL.md ff5f8b42c5dd1293d9ca1e8d73a769f42cb730c9814053bdbc1bf20e6c4bf754
plugins-home/docs/system/plan/design/QUALITY.md 3ae52c303bfe625596435437e6753488ebfaf1b1c18ce639114b8b564995a6de
plugins-home/docs/system/plan/design/LIMITS.md ffb95581bb48cfe7edbb3d3956bb1f197cd60b1f5b80f05267ded543efcf4d40
```

**Verdict: revise.** Native authored lanes, a small placement stub and one durable Result table are the right
storage direction. The closing set is **not ready for a two-lead vote as a complete contract**. Three of eight
independent design attempts admit a wrong result, four refuse, and one preserves the expected result (counts).
No codec, editor release gate, carrier or PSD profile qualifies here.

X is the pinned closing set. The case IDs were loaded as a set: AE 100, PR 100, PC 100, 300 unique (counts).
No case delivery credit follows.

## Section verdicts

| X section | Verdict | Required edit or evidence |
|---|---|---|
| Decision for both leads, X:20–34 | Accept as storage direction | Native lanes own authored data, stub owns exact binding, Root owns durable records. Retain format freeze and installed round-trip gates. L-002/L-047. |
| Continuity, X:36–66 | Revise | Define a durable reconciliation transition for initial creation, ordinary save, Save As and recovery. Resolve same-definition peers using the consumer's instance path. Preserve historical owner evidence when its authenticated address changes. L-051 and R46 §2. |
| Checked content and freshness, X:68–111 | Revise | Use the actual pre-read PC seams and stage native child caches/pending work. Require one ordering for final freshness checks and every public hand-off. Preserve exact scoped witnesses and strict full-base Result publication. |
| Transfer and delivery, X:113–160 | Revise | Start with the positive equal-clock authored profile and deterministic atomic refusal tests. Pin the scaled parity control. Choose the baked provenance promise and keep any positive export gated on a proved carrier, independent decode and crash read-back. L-052/L-044. |
| Proposed replay outcomes, X:162–188 | Revise | Keep the 6 prior breaks and 8 lineage sequences as design fixtures (counts). Add the reopened head/trust-record split, twin nested instances, post-check revoke and post-child-stage failure. Preserve the G2 FC-1 proof qualification. L-032/L-045. |
| Exact residuals and owners, X:190–207 | Accept as residuals | Keep B9 correction 7 open separately and release gates closed. For R19e's 15 grouped dispositions (count), record explicit proposal/open status before integration. |
| Vote sheet, X:209–218 | Revise | Carry forward choices below. Limit the current endorsement to the native-lane storage shape. |

## Three required changes

1. **Make continuity and local binding deterministic.** Format and adapter owners, G1. Extend the existing
   expected-head journal in D19r3:302–307: persist an authenticated pending transition with carrier identity,
   exact old/new generations and roots, and monotone reserved ceilings before the conditional publish.
   On restart complete the trusted continuation record only from an authoritative match to the committed
   winner, validate prior floors, and refuse unknown state. Issue fresh incarnation. Save As creates a new
   continuation record before switching views. Local same-definition binding stores a typed definition target
   and stop; expand it relative to the consuming instance before graph checks. External captures stay fixed.
   Decline unresolved cross-scope binding in reused definitions. Fixture: reopen H1 after the head/journal
   split, then use distinct mattes in two instances of the same child; each instance must use its own matte.
   The twin without continuity authority may only read or fork and cannot inherit the old owner seal as current.
2. **Serialize freshness with the actual public effect.** Editor and kit owners, G1/G2. Import
   D44r2:82–85 as well as :12–55. A document writer can publish only with current admission, live authority,
   cancellation, consumed-generation and expected-head witnesses at the same ordered hand-off. A revoke before
   it wins. Keep all native work private until then. Gate before PC child render and its cache write at
   plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:315 and :345, and before mask refresh at
   plugins-photocraft/crates/engine-core/src/session/execute.rs:364. Keep :371 as final swap. Stage EC's pending
   work before plugins-effectcraft/crates/engine/src/session/edit.rs:67. Barrier fixtures pause after the final
   check and revoke, then pause after child cache staging and fail the parent. Each must leave all public state
   unchanged. Keep the unrelated-B tracker fixture as positive control.
3. **Qualify only the named transfer and delivery profiles.** FC editor and PC delivery owners, G1/F7/G3.
   Gate scaled copy until native equivalence has a stated domain. With in-range offset 7, source span 10 and
   destination span 45 ticks, rational ties-away sends the key to 32 and native f64 sends it to 31 (arithmetic).
   On the last linked target require whole-command refusal and verify the equal-clock positive control. For PSD,
   the leads must choose a pixel-only UI claim or durable exact-byte origin. For durable origin require one
   qualified no-replace carrier, verified layer and merged composite including transparent RGB, verified issuer
   and whole-byte digest, and interrupted publish/restart with neither half pair visible as a final delivery.
   Keep protected-source and Result-dependent delivery gated separately.

Evidence limits: no installed writer, filesystem/provider fault injection, signed Result reopen, cache probe,
decoder round trip or performance measurements. The PC pre-read issue is a pinned source observation. The
authority race and repeated-comp edge are counterexamples to permitted design interpretations. Existing review
objections and release holds remain with the integrator. Milestone arithmetic uses the pinned native expression
and independent integer arithmetic. M4 ends in 1 same, 4 refused, 3 wrong (counts).

## Vote sheet

| Decision | Choose | Alternative | Installed editor check still owed |
|---|---|---|---|
| Native storage | Native lanes, small stub and one Root | Separate authored-value attachment store | Missing-pin save, restore, raw-byte round trip and old reader refusal |
| Continuity and binding | Recoverable proven continuation, consumer-relative local bindings | Fork when proof is absent, with historical proofs under new ownership | Crash on both sides of switch, twins, aliases and reused nested instance sentinels |
| Freshness | Scoped frozen work and ordered final adoption | Whole-job global veto | Independent B lands, relevant ABA/revoke refuses, failed private child leaves no observation |
| Timed transfer | Qualified equal-clock authored copy with atomic refusal | Enable scaled copy after stated native equivalence qualification | Last-target ratio divergence, mask failure and same-clock positive control |
| Baked PSD | Explicit qualified pixel-only export unless durable origin is required | Exact-byte signed receipt plus atomic pair if the leads require durable origin | Transparent RGB and independent composite read-back. For paired profile also receipt swap and interrupted publish. |
