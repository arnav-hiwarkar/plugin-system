# RV-PK-RASTER · Independent review of the whole-image raster closing set

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV-PK-RASTER, file written 09:01 UTC, sha256 of
> the original `5ccf0ba8b2f19b80…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:01 RV-PK-RASTER · w5/RV-PK-RASTER/RV-PK-RASTER-final.md · 5ccf0ba8b2f19b80 · READY
> FOR VOTE with three amendments the leads adopt in the vote (no r2): (1) freshness check in save.rs:265 encode and
> each file writer (PC batch_run.rs:518/519 writes after revoke; only check at :583); FC plugin frames take CPU route
> on direct RGBA8 export until qualified; (2) masked min/max only, drop sum/mean/moments/histogram; (3) define
> repeated tap vs shared work in limits.md; second two-colour PR051 case to catch FMA. 16/16 numbers, 58-row census
> reproduced. **Delivered, not accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · RV-PK-RASTER (Template R) · claude-opus-5-5 Medium · EffectCraft 212e73e0a0af · FilmCraft
9a5b06ca4b9f · PhotoCraft f488dbacd4bb · plugins-home 1ac31f9. Source reading and arithmetic only; nothing
built or run. Reviewed file X = PK-RASTER-final.md (Sol), with its four milestones. Input SHA-256:
- PK-RASTER-final.md 12f7f5dcfe60c31ff3fac907b23b5e12e50227f3634ca55b832babd944066884
- PACKETS.md 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445
- D45-global-raster.md c207f068acc723a76cf762e9fec0c3c6e8a90eacdc0dc8bac5460e891b39a368
- R45-global-raster-review.md 4d51b88d1daf4ac53db8ae290b5bbf6671402ffb122263ab2fb5340df4773091
- D41-host-operations.md f77654499519b2d4dec40f027150e41efff8107d6b5213f47940991b88017b04
- D14-gpu-memory.md 72346002f060e11d328eac715d5684d366eaff27a59854060ce2b52d43c96e56
- cases.tsv 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23
- GAP1-capability-packages.md c3912eeaabfefd331ddc4876e5089dcb8a8154a46f1a93c644c5befc2a87e00e
- XAE.tsv 4aa570a4…35f9, XPR.tsv 76aa80ae…5c5a, XPS.tsv 0100f8b7…3e13 (from w5/X*/; not in the cur manifest)
All manifest digests matched. Case ids were loaded as a set (300; 100 per prefix).

## Findings first

- **Numbers hold.** 16 of 16 recomputed items match X (count): per-step visits, new bytes and peaks at UHD
  and 45 MP, PR041 inclusive and counterfactual totals, PR033, tiles, quantization and the f32 examples.
  The 58-row census (EC 4, FC 5, PC 49; 32 gap, 26 native change) reproduces key for key.
- **Citations hold.** 16 opened: 13 exact, 3 moved, 0 wrong (count).
- **Strongest counterexample (B6, observed at the PC pin).** A batch with unique names encodes at
  plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:518 and writes at :519 with no
  checkpoint. The engine's only `batch_before_write` call is batch_run.rs:583. A grant revoked after encode
  still yields a file. X demands a commit check "including unique" but names no choke point, while `encode`
  has 62 call sites in engine-core (count).
- **The PR051 fixture cannot catch contraction (B1, computed).** A sole constant donor mixes back to itself
  with or without fused multiply-add (0 of 20,000 mismatches, count). Two donors 0.22876222431659698 and
  0.9452707171440125 at 0.75/0.25 give 0.40788936614990234 rounded per step vs 0.40788933634757996 fused.
- **The register text admits PR041 two ways (B2).** plugins-home/docs/system/limits.md:117 charges repeated
  taps; limits.md:122–123 charges shared work once. Read the second way, UHD totals 144,428,400 < 2^28.
- **Float reductions are underpinned (B4)** and no direct row needs them. Removing them is simpler than
  pinning stripes, accumulator and merge tree.
- **FilmCraft RGBA8 direct export (B8).** plugins-filmcraft/crates/export/src/pipeline.rs:297–316 returns
  before `finish`. X gives no first-release rule for plugin frames on that route.

## M1 to M5 in one line each

M1 16 citations: 13 exact, 3 moved (limits.md:111 heading, pipeline.rs:288 fn start, variables_cmds.rs:224
inside `replace_pixels`). M2 16 of 16 match. M3 of 13 R45 items: 8 closed, 3 closed in words only, 1 closed
by demotion, 1 open and correctly held blocked (PR051). M4 eight breaks: same 0, refused 3, wrong 5.
M5 the first release can shrink to one reduction kind, one host schedule and one PhotoCraft refusal rule.

## Verdict per section of X

| X section | Verdict | Exact change |
|---|---|---|
| Disposition and census | accept | none; keep "delivery credit zero" and the 3 + 4 + 1 scenario wording |
| Resource decision (ledgers) | accept with one revise | Add: "PR051 peak assumes push level i retires at pull level i's fence; a backend that keeps all levels peaks at about 337.50 MiB at UHD." Name the 45 MP admission threshold: declared 686.65 MiB new needs an adapter budget of at least 1373.3 MiB (arithmetic, limits.md:115) |
| Edit 1, D04/D28 cumulative boundary | revise | Add the B2 sentence to limits.md §5 so "repeated tap" and "shared work" cannot be read two ways |
| Edit 2, D04/D41 closed reductions | revise | First release offers masked min and max only. Move sum, mean, moments and histogram to "with a consumer profile and a pinned partition". Offer "mask > 0 counts" as a declared binding or refuse with that text (B3). Reject the custom fold (agree with X) |
| Edit 3, D07 plate selection | revise | Mark it outside this package; cite D38 §2/§8 and D39 §1 as proposals (R45 item still open); move the text to D07/D46 rather than this vote |
| Edit 4, D08 descendant proof | revise | Name the choke point: the proof check lives in plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:265 `encode` on a ticket-checked input, and the commit recheck in each file writer (`write_file`, `write_noreplace`, `save_unique_output`). The unique and no-ctx batch arms gain the checkpoint (B6) |
| Edit 5, exact vs quantized sinks | accept with owner note | Conflicts with D41:142 ("explicit bounded edition … outside this set"); D41's owner must accept the new edition in the shared amendment (L-057). Add for FilmCraft: a frame with a plugin placement is a CPU frame (plugins-filmcraft/crates/render/src/plan.rs:314) until the RGBA8 direct route is qualified (B8) |
| Eight fixture groups | revise | PR051: add the two-donor pair above with a no-contraction binary32 oracle. Merge/row: add a partial-alpha HDR sample. PC101: add the unique-name batch arm with revoke between encode and write |
| Vote sheet | revise | Collapse to the five rows below; PR033 and merge/row stress leave the vote |

## Three required changes

1. Put the descendant proof at one place per editor: the shared encoder entry and each file writer's commit,
   with a ticket-checked input type. Patch the PC unique and no-ctx batch arms; make plugin frames CPU frames
   on FilmCraft's direct RGBA8 route until qualified.
2. Cut the first-release reductions to masked min/max, with a fixed empty refusal and a declared binary mask
   rule. Every other kind waits for its consumer profile and a pinned partition.
3. Make the meters and fixtures able to fail: one sentence defining repeated taps against shared work, and
   a two-donor non-dyadic PR051 arm that rejects contraction.

## Ready for a two-lead vote

Yes, on the five rows below, if the leads take the three changes as amendments in the vote itself. The
disposition, numbers and census need no further round. PR051 delivery credit stays zero either way.

## Vote sheet

| Decision | Chosen | Alternative | Only an installed editor run can settle |
|---|---|---|---|
| First-release reductions | Masked min/max only, empty refuses, mask > 0 binding declared | X's closed set incl. sum/mean/moments/histogram | Retiled far extrema with a masked-out larger value; stable tint; refusal on empty mask |
| Custom tile fold | No | Author summarize/merge fold | Nothing: no direct row needs it (count 0) |
| Visit meter | Inclusive: every lane read is a tap; shared work = identical sub-request | Shared preload charged once | Real ticket trace with a tap sentinel refusing PR041 before submit |
| PR051 | Named host profile, credit zero until parity | Tile-local fill or open pass graph | Odd grid, raw donor words, two-donor no-contraction oracle, fence and peak trace, writer parity |
| PC descendant proof | Leaf and native-composite proof; refuse other compounds; check at `encode` and at every writer commit | Recursive resolver; batch-only gates | Revoke between encode and write on unique, formatted and nested outputs; destination unchanged |

Owners: Graphics (meter sentence, PR051 oracle), SDK (reduction kinds), PhotoCraft engine (choke point, P4/P5),
FilmCraft adapter (CPU-frame rule, P7), integrator (limits.md text, L-050 and L-053 entries). Observed facts
are marked by file:line; B1 and M2 values are computed; every change above is proposed. Uncertainty: I did
not trace which of the 62 `encode` callers reach a plugin compound, nor whether `commit_child` re-encodes a
linked leaf by path (inferred in B5). Milestones: RV-PK-RASTER-m1-citations.md to m5-simplicity.md, scripts
census.py, arith.py, fma.py in this folder.
