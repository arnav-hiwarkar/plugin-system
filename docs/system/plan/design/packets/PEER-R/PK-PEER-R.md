# PK-PEER-R · Independent review of D46 r2 (peer inputs)

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-PEER-R, file written 08:58 UTC, sha256 of the
> original `637caaa42e492860…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:07 THREAD PK-PEER-R STOPPED after RV2 · residual for the leads (3 paragraphs, no new
> mechanism): (1) export refuses at once naming placement, record and first pending support, offers "Export when
> ready" (re-runs preflight); drop the 5 s wait (fixture F-EXP, AE006); (2) reservation and shared result move with
> the charge to the next live root; (3) assemble D46 r3 as a file. Leads decide V4, V5, V8, V10 (which copy), V11.
> Next check F-N2 on the kit scheduler. **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · PK-PEER-R · Opus 5.5, Medium effort · EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f ·
PhotoCraft f488dbacd4bb · inputs (sha256): `D46-peer-inputs-r2.md` 93332928c9664e0e…5ba57,
`R46-peer-inputs-review.md` 39e198231594da6d…38971, `cases.tsv` 2b9705b1b5a2dbde…b69ad23 (300 ids as a set),
XAE 4aa570a4723f…35f9, XPR 76aa80ae6a80…c5a, XPS 0100f8b7f0e6…13. Source reading and arithmetic only; nothing
built or run. Milestones m1–m5 in this folder hold the evidence.

**Input flag.** `w5/D46r2/D46-peer-inputs-r2.md` (79caf5c14390…bca) is a later edit than the `cur/` snapshot. It
fixes two citations and adds a Row ledger. This review grades `cur/` as assigned; the leads should pick one copy.

## Findings, decision-relevant first

1. **Lost optional peer takes a second path (B1, wrong).** r2:25 and r2:34 bypass the effect at the host, while
   Clear gives the guest `None`. An effect whose optional peer is a modifier (depth blur) loses its whole output.
   Fix: a lost optional peer arrives as `None`; keep the badge and repairable binding. One mechanism fewer.
2. **Shared in-flight demand on cancel is undefined (B4, wrong).** r2:102 charges the admitting ticket but never
   says what happens to joiners when that ticket is cancelled. Fix: run while any lease lives; move the charge to
   the oldest live joiner; never publish a cancelled result.
3. **Dedup key ignores route granularity (B6, wrong, inferred).** FC renders whole track canvases
   (`plugins-filmcraft/crates/render/src/lib.rs:242,248`). Region-keyed demands give 256 full-frame renders per
   UHD instant at r2's own 240 × 135 tile (arithmetic). Fix: key on the region rounded to the declared granularity.
4. **A native drag can be refused by a plugin binding (B3).** r2:69 refuses any topology edit that closes a cycle.
   Simpler: accept the edit, mark the newest binding broken "Cycle · Pick again".
5. **Citations:** 19 opened (count): 17 exact, 1 moved (`commands.rs:5119` in `nest` at :5076), 1 wrong
   (`plugins-filmcraft/crates/render/src/transitions.rs:44` is `flicker_progress`; use `lib.rs:263`).
   "Guard rejects" (r2:121) is wrong in words: `fx_host.rs:72` returns `None`. PR072's next token is `gesture`.
6. **Numbers:** 24 checked, 21 right (count). EC natively serves 9 hops, not 8 (`fx_host.rs:72` tests before
   `pipeline.rs` `nested()` adds 1; root depth 0 at `pipeline.rs:193`); FC serves 8. Whether a record read is a hop
   is unstated (21 vs 22 over-limit roots). User concepts are 7 by R46's rule, not 1.
7. **R46 replay:** 22 items (count): 17 closed, 2 in words only (cold-peer cost, fixtures), 3 open (peer headline
   21 rows, analysis-algorithm split, D04 §1/D22 amendments) in the `cur/` copy.

## Verdict per section

| Section | Verdict | Exact change |
|---|---|---|
| Author and user | Revise | r2:34 and r2:25: "A lost optional peer reaches the guest as `None`; the host keeps the binding and shows the badge." Recount user concepts (7). |
| Defaults table | Accept | |
| Binding and native owners | Revise | r2:69: replace "refuses atomically" with "accepts the native edit and breaks the newest binding on the cycle". Fix r2:76 and r2:195 citations. |
| Bounded work · limits | Revise | r2:90: "EC allows 9 hops, FC 8; the SDK uses 8." State whether record edges count as hops. |
| Bounded work · charging | Revise | r2:102–103: add the cancel/joiner rule (finding 2) and "dedup keys use the granularity-rounded region". |
| Authority | Accept | |
| Time on another cadence | Revise | Defer `sample = Exact` from the first release (vote V3); keep hold. Arithmetic is right. |
| Shared results | Accept | |
| Combined placement | Revise | r2:196: PR072 next unmet token is `gesture`. Add the 21-row peer headline and analysis split (or adopt w5 ledger). |
| Amendments | Block | Missing: the D04 §1 and D22 text R46 asked for. |

## Three required changes

1. **One path for "no peer".** Lost optional peers reach the guest as `None`; drop the host bypass. Post-edit
   cycles break the newest binding instead of refusing the native edit.
2. **Shared demand rules.** Cancel and joiners (finding 2), granularity-rounded dedup keys (finding 3), with
   fixtures F-B4 and F-B6 (m4).
3. **Close the paper trail.** Fix the 3 citation errors and the EC 9-hop wording; state hop counting for records;
   carry the 21-row headline and the D04 §1/D22 amendments into the chosen copy.

**Ready for a two-lead vote:** not yet. Ready after change 3 plus a lead choice of copy; changes 1 and 2 are each
one paragraph and can be voted with the sheet below.

## Vote sheet

| # | Decision | Chosen | Alternative | Only an installed-editor run settles |
|---|---|---|---|---|
| V1 | Lost optional peer | Guest gets `None` | Host bypasses effect | Whether users read the badge in export |
| V2 | Cycle created by a native edit | Accept edit, break newest binding | Refuse the edit | How often real timelines hit it |
| V3 | `sample = Exact` | Defer; hold only | Ship with witnesses | Whether any case needs frame-exact cross-cadence |
| V4 | Shared demand on cancel | Run while a lease lives; charge to oldest joiner | Cancel with admitting ticket | Wasted work under scrubbing |
| V5 | Dedup key | Region rounded to route granularity | Exact region | FC peer render count per UHD frame (fixture: 1) |
| V6 | Hop limit | 8, record edges not counted | 9 (EC parity) or count records | None; design choice |
| V7 | 24-demand cap | Keep only if reservation cannot bound fan-out | Remove | Peak memory with 3-ary depth-8 graphs |
| V8 | Export wait | 5 s, then refuse with cause | Refuse at once | Retrack finish times at export |
| V9 | PC oversize peer | Admission refuses before `render_layer` | Trust native empty buffer | F-B7 refusal text |
| V10 | Which D46 r2 copy | Leads choose (w5 adds ledger, fixes 2 cites) | `cur/` | None |

Not verified: anything at run time; the w5 Row ledger's counts; D04 r2/r3 and D22 texts (not inputs); whether FC
peers will ever be asked per tile (B6 is inferred from r2's own tile fixture).
