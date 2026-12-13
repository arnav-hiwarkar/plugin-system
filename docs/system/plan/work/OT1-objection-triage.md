# OT1 · Open-objection triage

**As of:** 2026-12-13 15:01 UTC (`date -u`). Evidence tags appear in each row; pin evidence is inherited from ledger rows. No app source was re-read. Planned gates are not passed unless stated.

## Decision-changing observations

- **X24 is still a first-proof blocker.** N2 specifies the discriminating two-placement check and E6 gate, but neither document reports that the test fails on current EffectCraft code and passes after a fix. Keep it open until that check is implemented and run.
- **X22 changes D48's premise.** H1 opened the cited browser support page and found JSPI listed for Chrome 137+, Firefox 153+ and Safari 27+. That removes W07's Safari-based reason to call web session entries premature; D48 still requires a passing deployed-page probe.
- **X39 must not silently enter the first proof.** D1 and RV2 keep `scene@1` withheld; the first EffectCraft → FilmCraft writer proof remains on buildable rows. Decide the later scene-read work separately.
- **X41 narrows the audio claim.** The measured desktop miss blocks a hard real-time promise on that class of machine. Current engine text permits only a separately qualified live path on a real-time target; that target measurement is still owed.

## Triage

Each proposed status is under 200 characters and ready to paste. “Carried” means a named test or gate now owns the check; it does not mean that gate passed.

| # | Class | Evidence and falsifiable check | Proposed ledger status |
|---|---|---|---|
| X6 | carried | **source** · FilmCraft requires shader-only plans to run on real or software wgpu and decline unsupported paths before accepting output (`apps/filmcraft.md:534`); L1 backend proof (`:525–529`). Planned, not passed. | carried by FilmCraft L1 software-device and unsupported-path proof (`apps/filmcraft.md:525–534`); gate not run |
| X13 | open | **paper** · The 86-script NoteCraft sample, mixed StencilCraft sample and VS Code-only Craft Anything evidence have no later decision that validates representativeness (`LEDGER.md:269`). | open: Package A lead decides whether these samples support host coverage or need replacement cases |
| X15 | carried | **source** · N2's pixel-level caption-order probe and F4 early-caption negative (`work/N2-writer-path.md:141,149,178`). Planned, not passed. | carried by F4 caption-order negative (`work/N2-writer-path.md:149,178`); gate not run |
| X16 | carried | **source** · N2 requires missing-definition effects to execute or visibly refuse; F3 must fail on absent dispatch (`work/N2-writer-path.md:156,177`). Planned, not passed. | carried by F3 missing-definition refusal (`work/N2-writer-path.md:156,177`); gate not run |
| X17 | carried | **source** · N2 removes a required middle EXR and requires typed missing-input refusal before publication; F4 repeats missing-media negative (`work/N2-writer-path.md:150,178`). Planned, not passed. | carried by F4 missing-media refusal (`work/N2-writer-path.md:150,178`); gate not run |
| X18 | open | **source** · FilmCraft offers `layers@1` via `FxEnv::track` but no chapter/gate changes its track-position semantics or tests temporal predecessors (`apps/filmcraft.md:149,173`). | open: Package A decides whether `layers@1` is explicit-clip/time scoped; add predecessor refusal to F3 before offering it |
| X19 | carried | **source** · N2 seeds prior principal and sidecar bytes, injects pre-handoff and switch failures, and checks hashes/receipt; F4 owns publication negatives (`work/N2-writer-path.md:151,178`). | carried by F4 whole-set publication negative (`work/N2-writer-path.md:151,178`); gate not run |
| X20 | carried | **source** · FilmCraft reviewed-ripple proof changes sequence, locks a linked track and revokes independently; every failed acceptance must leave the edit unchanged (`apps/filmcraft.md:1144–1146`). Planned, not passed. | carried by FilmCraft L2 reviewed-ripple locked-track/revoke cases (`apps/filmcraft.md:1144–1146`); gate not run |
| X21 | carried | **source** · N2 inspects actual sample entries and decoded output; zero-track control, cue/tail checks and float qualification distinguish claims (`work/N2-writer-path.md:152,178`). | carried by F4 sink specimen checks (`work/N2-writer-path.md:152,178`); gate not run |
| X22 | owner | **public** · H1 opened the support source and corrected the browser matrix; only a deployed-page wait/suspension probe can satisfy W07's test (`work/H1-runtime-citations.md:13,23`; `work/W07-challenge.md:242,298`). | owner decision: reopen D48 only after a deployed Chromium, Firefox and WebKit session-entry probe passes |
| X24 | open | **source** · N2 names a two-placement positive/negative and E6 (`work/N2-writer-path.md:153,171`), but it is a proposal, not a demonstrated failing-current/passing-fixed gate. Hard counterexample remains. | open: E6 owner implements and runs the two-placement missing-spec test; close only on fail-before/fix-pass evidence |
| X25 | carried | **source** · Compensated parent contract rejects a singular inverse (`apps/effectcraft.md:252`); parent/list edit proof requires an invalid row to change nothing (`:1252`). Planned, not passed. | carried by EffectCraft L2 atomic parent/list-edit proof (`apps/effectcraft.md:252,1252`); gate not run |
| X26 | open | **source** · EffectCraft describes checkpointing jobs and `collapse_undo`, but no listed proof interleaves a user edit between job units and checks its undo suffix (`apps/effectcraft.md:443,941`). | open: Package A adds a job/user-edit interleave case proving only job-owned history is collapsed |
| X27 | carried | **source** · EffectCraft L2 explicitly requires key IDs to survive retime, undo, save and reopen (`apps/effectcraft.md:1227`); stable identity is specified in the document API (`document-api.md:767`). Planned, not passed. | carried by EffectCraft L2 key-ID survival proof (`apps/effectcraft.md:1227`); gate not run |
| X28 | carried | **source** · One checked writer is assigned across save and autosave, with schema-2 reader refusal (`apps/effectcraft.md:805–806,830`); persistence requires autosave to use the committed snapshot (`persistence.md:1411–1415`). Planned, not passed. | carried by EffectCraft format/recovery gate (`apps/effectcraft.md:805–806,830`); gate not run |
| X29 | carried | **source** · EffectCraft requires replacing regenerated instance IDs and time-zero snapshots before the edit path (`apps/effectcraft.md:281`); persistence gate exercises reorder/copy/undo/autosave/recovery and exact identity (`persistence.md:1719`). Planned, not passed. | carried by EffectCraft placement identity and persistence gate (`apps/effectcraft.md:281`; `persistence.md:1719`); gate not run |
| X31 | open | **source** · Queue rows now pin an immutable enqueue snapshot (`apps/effectcraft.md:234,1271–1276`), but no named proof covers first-light truncation or route-specific mask/source behavior. | open: Package A adds multi-light and masked/source route parity negatives alongside the enqueue snapshot proof |
| X34 | carried | **source** · CP1 specifies stable place key, inert placeholder and named `disabled_plugin_place_restores_as_placeholder`; UI T21 checks missing panel at workspace load (`work/CP1-ui-features.md:334`; `ui.md:2275`). | carried by CP1 H5 and UI T21 (`work/CP1-ui-features.md:334`; `ui.md:2275`); gates not run |
| X36 | owner | **source** · Existing network reach is a direct conflict between purge parity and RULES 16; README owner question 1 retains the choice and joins must mark blocked (`plan/README.md:90–97`). | owner decision: keep network closed and accept named losses, or approve a brokered exception; keep affected rows blocked meanwhile |
| X37 | carried | **source** · Craft Anything names the failing branch and requires absent runtime, incomplete fixture, stale candidate and independent failure to stay out of Passed (`apps/craft-anything.md:119,250–252`). Planned, not passed. | carried by Craft Anything L2 check-dispatch gate (`apps/craft-anything.md:250–252`); gate not run |
| X39 | superseded | **paper** · D1 selects a narrow first kit; EffectCraft refuses `scene@1` at binding and its L1 proof asserts refusal (`work/D1-core.md`; `apps/effectcraft.md:526,980`). RV2 keeps the first proof unchanged (`plan/README.md:82–85`). | superseded for first kit by D1: keep `scene@1` withheld; retain 11 rows in F1 as blocked capability work |
| X41 | open | **measured** · B2 measured 2.87 ms max and 1,269/135,000 missed/coalesced slots (`work/B2-runtime.md`, ledger X41); engine requires real-time-target qualification before hard live claims (`engine.md:1965`). | open: Package B measures the separate live profile on a real-time host before any hard real-time claim |
| X44 | duplicate | **measured** · X54 makes joins coverage maps and acceptance cells drafts; host tests become gates under review (`LEDGER.md:300–301`, `plan/README.md:130–133`). X44's template-shaped A2 joins are the same assurance gap. | duplicate of X54: keep A2 acceptance cells draft until host gate conversion and independent review |
| X50 | carried | **source** · CP1 corrects `asset.theme` to 7 linked hosts and assigns built-in themes to trusted surfaces; named H2/T49 tests check theme isolation and report cards (`work/CP1-ui-features.md:253–257,334`; `ui.md:2303`). | carried by CP1 H2/T49; correct `asset.theme` host count to 7 (`work/CP1-ui-features.md:253–257,334`; `ui.md:2303`) |
| X51 | carried | **source** · AP1 records both lossy camera round trips and tests centered-camera edits, reader rejection, save/reopen and keyed-frustum identity (`work/AP1-artcraft/plan.md:137–177`). No live round trip reported. | carried by AP1 camera round-trip and keyed-frustum gate (`work/AP1-artcraft/plan.md:166–177`); proof owed before adapter |
| X52 | superseded | **paper** · CP2 explicitly decides that multi-GB libraries need a later content-root/sound-pack contract; bank is only an inert preset index, and IR format remains undefined (`work/CP2-content-packs.md:3,97–120`). | superseded by CP2: no sample/IR asset in API 4; content-root/sound-pack decision remains later work |

## Counts

| Class | Count |
|---|---:|
| carried | 15 |
| duplicate | 1 |
| superseded | 2 |
| owner | 2 |
| open | 6 |
