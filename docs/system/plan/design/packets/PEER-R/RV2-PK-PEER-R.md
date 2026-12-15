# RV2-PK-PEER-R · Second Template R pass on the D46 r3 delta (peer inputs)

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV2-PK-PEER-R, file written 09:07 UTC, sha256 of
> the original `cf9b0b967425360a…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:07 done RV2-PK-PEER-R · w5/RV2-PK-PEER-R/RV2-PK-PEER-R-final.md · cf9b0b967425360a ·
> change 1 closed; 2 open on reservation owner; 3 words only (no assembled D46 r3). New breaks 4 wrong: N2 retired
> root leaves shared reservation ownerless (overcommit); N3 shared full-frame result freed with its admitting plan; N4
> the 5 s wait; N1 redo after repick undefined. **Delivered, not accepted.** Votes are in the V records; findings in
> the [register](../../LIMITS.md).

15 December 2026 · RV2-PK-PEER-R · Opus 5.5, Medium effort · Mac · review of
`w5/PK-PEER-R-r2/PK-PEER-R-r2-final.md` (18c781afe102786d…c552, written by Sol) against PK-PEER-R
(`w5/PK-PEER-R/PK-PEER-R-final.md`, 637caaa42e492860…c816). Pins: EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f,
PhotoCraft f488dbacd4bb. Other inputs, with digests matching `cur.MANIFEST.sha256`: D46 r2 cur 93332928…ba57,
D46 r2 w5 base 79caf5c1…5bca, D06 r3 76855fde…5dad, D22 06c1f13d…302a, D04 r3 52645a8e…d553, R46 39e19823…8971,
cases.tsv 2b9705b1…ad23 (300 ids as a set), PK-CASES-AE-final 425dc996…366d, PACKETS 0407f4e1…0445.
Source reading and arithmetic only; nothing built or run. Scope per dispatch: replay of PK-PEER-R's three changes,
four new breaks, the export rule. Evidence: m1 (inputs, cites, replay), m2 (numbers, breaks), m3 (export rule).

## Findings, decision-relevant first

1. **Export wait should go (N4, wrong on determinism).** The 5 s wait (r3:211–214) makes the same document export or
   refuse depending on machine load. D06 r3 (:176–177), PK-CASES-AE (AE006, :303) and base D22 §4.8 (:309) all
   refuse at once. Recommend immediate named refusal plus a user-side "Export when ready" that re-runs preflight;
   fixture F-EXP in m3. This removes a timer and an in-export recapture.
2. **Backing reservation has no owner after the admitting root retires (N2, wrong).** r3:119–122 moves the *work
   charge* to the oldest joiner but not the reservation; a free-on-retire root lets the next root overcommit by m.
   Fix: move the reservation with the charge; with no live joiner, hold it on a host retiring account under the
   global cap until work retires. Fixture F-N2.
3. **Shared full-frame result dies with the plan that admitted it (N3, wrong on work).** r3:112–113 releases at plan
   retire; a second plan on the same key re-renders 132,710,400 B (arithmetic). Fix: live while any holding plan
   lives. Fixture F-N3 (producer calls = 1).
4. **Redo after repick is undefined (N1, wrong only if picks bypass native undo).** Add: "Pick, repick and Clear are
   native undoable edits; redo re-runs the repair." Fixture F-N1.
5. **Replay (count 3):** change 1 closed; change 2 closed for key and charge, open on reservation owner (= 2, 3);
   change 3 closed in words only: amendments drafted, none applied, no assembled D46 r3, copy (V10) unpicked.
6. **Paper checks:** 9 cites opened (count): 8 exact; B2's `color.rs:268` reads the track below (`idx - 1`), so
   "native lookup would recurse" is wrong in words. 17 numbers recomputed, all right (arithmetic, m2).

## Verdict per changed section

| r3 section | Verdict | Exact change |
|---|---|---|
| Closed 1 · One optional-input path (r3:68–93) | Accept with one line | Add N1 sentence after r3:85. |
| Launch sampling (r3:95–102) | Accept | |
| Closed 2 · Canonical work (r3:104–114) | Revise | r3:112–113: "release the result when the last admitted plan holding it retires." |
| Closed 2 · Settlement (r3:116–123) | Revise | r3:119–122: "transfer the work charge and the backing reservation to the oldest live joiner's root; with none, hold it on the host retiring account under the global cap until work retires." |
| Hops and caps (r3:125–140) | Accept | |
| Work rows (r3:142–146) | Accept | |
| Closed 3 · Sources and coverage (r3:148–181) | Accept | |
| Amendment text, D04 §1 / §§3.2–3.3 / D13br3 (r3:185–198, 219–222) | Accept as text | Leads apply; assemble one D46 r3 file. |
| Amendment text, D22 export (r3:211–217) | Revise | Replace with m3 rule (immediate refusal, "Export when ready"); keep r3:215–217 on §5/§6.1. |
| Export disagreement (r3:224–226) | Revise | Delete; settled by finding 1. |
| Replay table (r3:238–251) | Accept with one edit | B2: drop the `color.rs:268` recursion clause. |
| Vote sheet (r3:263–276) | Revise | V4 gains the reservation owner; V8 flips; add V11 (redo). |

## Three required changes

1. Export: immediate named refusal with "Export when ready" (m3 rule and F-EXP) in D46 and D22; D06 r3 already agrees.
2. Shared demand: reservation follows the charge (N2) and shared frame results live to the last holding plan (N3),
   with F-N2 and F-N3.
3. Assemble one D46 r3 from the w5 base plus this delta, with the N1 sentence and the B2 wording fix.

**Ready for a two-lead vote:** not yet. Residual is exactly changes 1–3, each one paragraph or less; with them the
sheet below can be voted. Nothing in them adds a concept for authors or a permission.

## Vote sheet

| # | Decision | Chosen | Alternative | Only an installed-editor run settles |
|---|---|---|---|---|
| V1 | Lost optional peer | Guest gets `None`, badge kept | Host bypass | Badge read in export |
| V2 | Cycle from native edit | Land edit; break newest binding until acyclic | Refuse edit | Frequency on real timelines |
| V3 | `sample = Exact` | Defer; hold only | Ship witnesses | Whether any case needs exactness |
| V4 | Shared demand on cancel | Charge **and reservation** to oldest live joiner; retiring account if none | Cancel with admitting ticket | F-N2 peak under scrubbing |
| V5 | Work key | Admitted producer granularity; result lives to last holding plan | Raw tile key; per-plan release | F-B6/F-N3 producer calls (expect 1) |
| V6 | Hops | 8 image hops; records not counted | 9 (EC parity) | None; policy |
| V7 | 24-demand cap | Keep until a work reservation bounds fan-out | Remove | Peak with 3-ary depth-8 graphs |
| V8 | Pending support at export | **Immediate named refusal + "Export when ready"** | 5 s wait then refuse | F-EXP wording and user acceptance |
| V9 | PC oversize peer | Refuse before `render_layer` | Native empty buffer | F-B7 zero native calls |
| V10 | Base copy | w5 D46 r2 + this delta, assembled | cur copy with fixes | None |
| V11 | Binding picks and undo | Native undoable edits; redo re-runs repair | Plugin-side store, replayed victim | F-N1 redo state |

Not verified: anything at run time; scheduler reservation accounting in the kit (not read); whether picks will live in
each editor's undo stack today; D04 r2 §1 text beyond what r3 quotes.
