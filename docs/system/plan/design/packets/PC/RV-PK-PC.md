# RV-PK-PC · PhotoCraft independent closing-set review

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV-PK-PC, file written 09:01 UTC, sha256 of the
> original `0d170cc2eb93ccb2…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: (none) **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · RV-PK-PC · gpt-6.2-sol Medium · PhotoCraft f488dbacd4bb, EffectCraft 212e73e0a0af,
FilmCraft 9a5b06ca4b9f. Home context 1ac31f9486b7. Input SHA-256 prefixes: PK-PC-final 20e15c3a216fdbbd,
PACKETS 0407f4e1315b6408, worker brief 335546c4730634d9, D08 r3 6d5c00e90fc85354,
R08c 6dc28da17f5e287c, R08b 54e572f84ccdda6c, R42 13cc16ef80f4468e, SINK1 0beb0cc3c2e1fa00,
D47 a597d5d082a77899, R47 d620a85654610ed5, AM1 3eba734758ddb944, cases 2b9705b1b5a2dbde,
XPS 0100f8b7f0e6e481. Writer M1 8b6ab2ad8fd4da91, M2 f67a50b242d04a13, M3 590fd8a8ea136bac,
M4 87ba2ced58d776f0, M5 0b948d58a2bd3aa2. Source reading and arithmetic only; nothing built or run.

**Revise before the two-lead vote.** Retain the normal four-click RGB U8 route as the target. A first-use
closure check cannot justify every later use of a mutable link. The format-specific return needs a complete
store rule. The typed compositor boundary leaves independent cache consumers and async handoffs to bind.

The strongest walk starts from the writer’s own F-M3. Export once with A installed, making the outer
cache Current. Replace the linked child’s authored color and preserve its length and timestamp. Keep A
installed with unchanged authority. Export again. A Loaded-only proof can publish the old color.
D08 r3 §5.1 already requires a final-use read even with identical metadata. D08 r4 must bind that rule
explicitly to every checked current use, including Rasterize and empty outer stacks. The smallest
deciding fixture expects the second color or a refusal on capture change. A third export after revocation
must refuse without changing the target. A control with a native-only child should preserve the supported
output and record read/decode costs. Zero extra decodes is incompatible with discovering plugins in
arbitrary mutable linked source bytes. Source: plugins-photocraft/crates/engine-core/src/link_watch.rs:203,
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:384, and
plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1080.

## Verdict by section of X

| Section | Verdict | Exact edit or missing evidence |
|---|---|---|
| §1 Deciding findings | Revise | Replace the strict half-code claim, correct the source-cache key characterization, and replace the all-readers and Loaded-only claims with the rules below. Keep typed pin and collision findings. |
| §2 Counterexamples | Revise | Keep T-R for captured placements. Bind dialog edit to the placement and revision at commit. Extend F-M3 to a same-stamp change after a successful Use, then revoke or cancel before publication. |
| §3 M1 and route dispositions | Revise | Private cache field and no general raw-pixel getter. Route direct profile conversions, CMYK derivations and Rasterize through the appropriate preflight. Preflight S63 before generating its proxy. Recheck queued outputs at publication. Keep both preset bindings. |
| §3 M2 | Block | Missing a fully specified registered recipe over the actual writer, including original-word bypass, equal-endpoint mix, clamp and rounded-zero alpha behavior, and Lock Transparency before final validation. AM1 C4/C5 must be decided. |
| §3 M3 | Block | Missing an explicit current-use recursive root for mutable links and a consistent native-only cost rule. Use D08’s final-use hash and immutable capture. |
| §3 M4 | Revise | Put minimum typed placement pin storage in F0 or merge F0 with A. Keep VE together. Scope Rasterize fallback by proven closure and include async final-use checks. Recount 11 release landings if F0+A combine, otherwise 12. |
| §3 M5 | Revise | Preserve the 19/72/5/4 planning statuses, attach depth availability to specific route/profile/lock requirements and actual fixtures. Do not attribute PC029/PC039 specifically to tray without evidence. |
| §4 D08 verdicts | Revise | D08 §4 and §5.3 depend on current-use evidence, not only admission. Carry the hard gate across §§0, 6–8, 12–13. The font citation correction stands. |
| §5 Required changes | Revise | Replace with the three changes below. |
| §6 Vote sheet | Revise | Withdraw the unconditional all-routes and all-depth claims. Use the decisions below. |
| §7 Limits | Accept | Add the lock, repeated Use, async handoff and census verification limits. Correct R08c digest prefix in the input paragraph to 6dc28da17f5e287c. |

## Three required changes for first release

1. **PhotoCraft and signal owners, close L-011/L-053/L-057.** Adopt AM1 C4/C5 only with a pinned return
   specification and actual final-store fixtures. For a positive stored alpha, state any numeric error in
   the correct domain with allowances for binary32. At encoded input with bits `0x3b008080`, native U8
   writes code 1, which is arithmetic 0.5000000298023224 code away from exact scaled input. Changed
   color is black when alpha rounds to zero. A native alpha rewrite after Q can turn that into visible
   opaque black on a locked layer. Either incorporate Lock Transparency into the return before the single
   store and check the final bytes, or refuse locked targets visibly in the first release. Test opaque white
   effect color with guest alpha .001 on opaque red and count 0 writes on refusal. For a mismatched known ICC
   profile, name an explicit supported conversion when available. Offer assignment only to establish a
   missing or incorrect interpretation. Sources: plugins-photocraft/crates/raster/src/lib.rs:492 and
   plugins-photocraft/crates/engine-core/src/filters.rs:584.
2. **PhotoCraft adapter and sink owners, close L-022/L-033/L-061.** Derive a transitive closure from
   the actual source snapshot at every current Use of mutable links. Preserve native fallback only for
   a proven native-only closure. Bind snapshot, parents, result and authority through the final handoff.
   Keep private cache storage, Display and Checked Use. Move direct writers and async endpoints along
   with compositor callers, or defer the unbound routes. Test a missing-pin nested child with an empty
   outer stack, a direct profile rasterization and a queued export revoked before publication. Each must
   refuse with no authored change or publish. The profile path reads the cache directly at
   plugins-photocraft/crates/engine-core/src/cmd/color_cmds.rs:1722; the compositor also derives a cache at
   plugins-photocraft/crates/compose/src/cmyk_split.rs:241. R47’s async and GPU-presentation limits remain.
3. **PhotoCraft runtime and release owners, close the R08c check cycle and update L-050.** Put the
   durable exact pin with the first real runtime, retain inert legacy ID-only records, keep VE atomic, and
   define cold folder duplicate handling and reload semantics under the same mutation boundary. Verify
   T-R through preview and OK, A/B/VE with a real placement before F, and H2 with native PSD and native
   Rasterize controls. Keep count 19 as a conditional routing classification. Validate each claimed
   profile/depth combination before widening delivery claims. PC111 still needs its fine-hair alpha and
   despill reference; successful quantization alone is insufficient.

## Evidence summary

Alternating citation review: count 13 exact, 1 moved, 1 wrong characterization. Eight break walks:
count 1 same, 1 refused, 6 wrong under the specified readings. The XPS last block joins to the PC case
ID set with count 0 differences. Count 19 routed with named native changes, 72 gaps, 5 cannot, 4 unknown.
The crosswalk and the required recipe design add count 0 proven editor routes. Candidate author-facing
delta for a scaffolded blur is count 0 added lines or mandatory concepts. Timing, preview parity,
rounding in the pinned writer, rollback at async exits, and installed-editor case coverage remain unverified.

## Vote sheet

| Decision | Choice | Alternative | Installed-editor deciding check |
|---|---|---|---|
| Integer return in release | Host offers registered recipe after the store and signal corrections | Ship explicit verified 32-bit-only scope | Default U8 and supported U16 blur, identity words and clipped/soft-edge fixtures |
| Locks and profile handling | Include lock in verified single store or visibly decline; require explicit supported interpretation | Post-store restoration or assignment as generic repair | White at .001 alpha over locked opaque red; tagged non-sRGB reference |
| Loaded vs Current | Recheck mutable transitive sources from actual bytes on every checked use; keep loaded history display | Recheck only on reopen | Same-stamp second export, then revoke; native output parity and analysis cost |
| Publishing boundary | Guard direct and async routes with the same current-use proof; defer unbound routes | Compositor preflight only | Profile-to-raster, both preset writers and a revoked queued delivery |
| First runtime landing | Minimum exact-pin persistence in F0, VE atomic; combine F0+A if persistence cannot land separately | F0 with ephemeral-only proof and late pin schema | Real placements through A and VE before F; T-R and plugin-free regressions |
| Coverage | Count 19 conditional crosswalk routes with cases and bound eligibility; no depth promotion yet | Credit all 19 uniformly at RGB 8/16/32 | Per-case XPS reference tests, beginning with PC111 at a fractional-alpha hair edge |

**Vote readiness: no.** The leads can choose the target recipe and source-proof strategy now. The revised
closing set needs those decisions propagated to the writer contract, patch checks, and coverage wording.
