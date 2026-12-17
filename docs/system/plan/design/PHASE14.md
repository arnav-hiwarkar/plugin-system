# Local v1 preparation and export checks

17 December 2026 · [Reproduction and limits](../../../../../phase14-local/README.md) · [Starter walkthrough](../../../../../phase14-local/starter/START-HERE.md) · [Exact commits and patches](../../../../../phase14-local/candidate/sources.json) · [48 distinct tests](../../../../../phase14-local/proof/tests.tsv)

## Changes on plugin-system

| Repository | Local commits | Scope |
|---|---|---|
| Kit | eaf6bed | Audit a directory of source/package pairs, check host offers while Off and align the PhotoCraft fit command with V17. |
| EffectCraft | 1d8683652, c381f2199, 9c4ddec2f | Overlap P010 validation and transfer, avoid exhausted surface setup and report retained GPU, readback and host conversions even with sharing disabled. |
| FilmCraft | 99188c20 | Queue planar Main 10 from the CPU HDR renderer and preserve PQ or HLG through the native encoder. |
| PhotoCraft | 897890453, 70e97f680 | Drop late cancellations and reuse matching high-depth optical passes when Strength changes. |

The author CLI rebuilt all 144 example pairs, with 100 compatible with EffectCraft, 74 with FilmCraft and 76 with PhotoCraft. These counts overlap. The starter archive covers all ten operation families and was audited again after extraction. The kit backup resolved all three app pins in a new bare repository. The four review patches reproduced the exact trees against the recorded local bases. The kit remains in development. No version change, tag, publication, PR or CI.

## Evidence and decisions

On M5, two ordered pairs per transfer on 10-second synthetic 1080p24 FilmCraft projects reduced mean peak process RSS by 24.4% for PQ and 22.9% for HLG. Decoded video and audio hashes agreed in all four comparisons. Export times moved in opposite directions. EffectCraft reported 24 shared or 24 host-converted Main 10 frames in each respective chart run and 48 shared NV12 or 48 read-back frames on Halo. A fused bloom arithmetic trial matched the CPU comparison but showed no consistent benefit. Keep the existing shader. The PhotoCraft tests cover exact reuse, draft verification, cancellation and keyboard consent. The EffectCraft development CLI linked with a compact unwind size warning.

## Next release decision

See [the private handoff](../../../../../phase14-local/candidate/README.md). Recorded kit pins are c3ca484 in EffectCraft, f025d68 in FilmCraft and 3e97a11 in PhotoCraft. Their manifest and lockfile identities agree within each editor. Before distribution, agree on an approved reachable kit source, reconcile all three pins, check the current clean bases, perform a fresh dependency build and repeat the editor lifecycle on the final desktops. Validate Windows hardware, a second GPU and calibrated HDR with camera footage. Project rules forbid direct Storytold writes. The private bundle contains historical metadata and must stay local.
