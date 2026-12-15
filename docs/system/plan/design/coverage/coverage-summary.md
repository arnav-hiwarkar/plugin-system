# COVERAGE-300 · Ranked targets · 15 December 2026
Proposed · 234 basic tasks by T7, 64 excluded and 2 unplaced. No measured, implemented or delivered coverage.  
Proposed · Prioritize family 2. It contributes to 120 basic tasks, including all 61 proposed at T2.  
Observed · START.md:3–21 from f02ca22 (local differed). EC 212e73e0a0af, FC 9a5b06ca4b9f, PC f488dbacd4bb.  
Observed · START.md:90–115 separates private Glow from durability. All three lack selection revision A5.  
Inferred · Ranks prioritize mixed evidence with opaque weights. No usage inference follows from position.  
Observed · See targets/pass3/{ae,pr,ps}-notes.md:3–22 for ranking limits. Tiers differ from tranches.  
## Observed join · targets/pass3 and crosswalk at f02ca22
Observed · pass3/*.tsv:2–101 joined by app + ID, then rank checked. 300 unique IDs and 300 matching PK-TOP titles.  
Observed · X*.tsv:2–201 has 100 pass2 targets then 100 cases per app. Target wins ties. All pass3 IDs resolve.  
Observed · pass2/*.tsv vs pass3/*.tsv agrees verbatim on basic, advanced and edge for all 249 retained targets.  
Observed · Pass3 narrows XPR:T-PR-010 to the panel. XPS:PC078 names ProEXR without version 2.6.7.  
| Observed source | Pass3 | X target | X case only | PK-TOP only | Dropped pass2 IDs |
| --- | --- | --- | --- | --- | --- |
| AE | 100 | 93 | 1 | 6 | AE024, AE048, AE051, AE072, T-AE-080, T-AE-101, T-AE-102 |
| PR | 100 | 66 | 3 | 31 | PR002, PR003, PR004, PR006, PR008, PR023, PR024, PR027, PR028, PR029, PR030, PR031, PR037, PR043, PR048, PR050, PR051, PR052, PR055, PR056, PR062, PR063, PR065, PR066, PR067, PR068, PR071, PR079, PR082, PR084, PR087, PR089, PR101, T-PR-013 |
| PS | 100 | 90 | 1 | 9 | PC044, PC060, PC064, PC075, PC098, PC113, PC120, T-PS-010, T-PS-015, T-PS-020 |
| All | 300 | 249 | 5 | 46 | 51 |

| Observed replacement IDs | Case fallback | PK-TOP only · no X row |
| --- | --- | --- |
| AE | AE097 | T-AE-107, T-AE-110, T-AE-118, T-AE-120, T-AE-121, T-AE-122 |
| PR | PR074, PR093, PR098 | T-PR-043, T-PR-045, T-PR-101, T-PR-102, T-PR-103, T-PR-104, T-PR-105, T-PR-106, T-PR-107, T-PR-108, T-PR-109, T-PR-110, T-PR-111, T-PR-112, T-PR-113, T-PR-114, T-PR-115, T-PR-116, T-PR-117, T-PR-118, T-PR-119, T-PR-120, T-PR-121, T-PR-130, T-PR-131, T-PR-132, T-PR-133, T-PR-134, T-PR-135, T-PR-136, T-PR-137 |
| PS | PC078 | T-PS-006, T-PS-027, T-PS-028, T-PS-029, T-PS-030, T-PS-031, T-PS-034, T-PS-065, T-PS-066 |

Observed · Cases and D28-ladder-r2.tsv:2–301 share 300 IDs. PK-GAPMAP.tsv:2–601 agrees on all 600 X statuses.  
Observed · CACHE/w5/PK-{TOP-AE,TOP-PR,TOP-PS,GAPMAP,HONEST-r2,COV} finals decoded and adjacent TSV widths passed.  
Observed · PK-HONEST-r2-final.md:20–29 omits PR ranks. PK-COV-final.md:6–16 audits registers.  
Observed · Brief lists 18 fields in coverage.tsv. coverage-17.tsv combines overlap and note with “ | ”.  
## Proposed coverage · conditional on all named prerequisites
Proposed · Basic uses the latest mandatory family. Later lists higher tranches, with X for excluded extensions.  
Proposed · T0 and T1 cover Glow only. AE029 needs multiple scales at T2, then a peer at T3.  
Proposed · T2 assumes metered Wasmtime CPU work including global passes. T3 adds peers, masks and clocked reads.  
Proposed · T4 adds undoable edits and placement. T5 adds UI and type. T6 adds jobs and media. T7 adds scenes.  
Proposed · Rungs follow D28 r2:24–27 for basic scope. A recipe after T0 needs its own admitted host operations.  
| Proposed first tranche | T0 | T1 | T2 | T3 | T4 | T5 | T6 | T7 | X | U | Total |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| AE | 0 | 0 | 21 | 7 | 29 | 15 | 8 | 9 | 9 | 2 | 100 |
| PR | 0 | 0 | 10 | 2 | 4 | 13 | 33 | 0 | 38 | 0 | 100 |
| PS | 0 | 0 | 30 | 2 | 15 | 9 | 27 | 0 | 17 | 0 | 100 |
| All | 0 | 0 | 61 | 11 | 48 | 37 | 68 | 9 | 64 | 2 | 300 |

| Proposed cumulative | T0 | T1 | T2 | T3 | T4 | T5 | T6 | T7 | X | U |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| AE | 0 | 0 | 21 | 28 | 57 | 72 | 80 | 89 | 9 | 2 |
| PR | 0 | 0 | 10 | 12 | 16 | 29 | 62 | 62 | 38 | 0 |
| PS | 0 | 0 | 30 | 32 | 47 | 56 | 83 | 83 | 17 | 0 |
| All | 0 | 0 | 61 | 72 | 120 | 157 | 225 | 234 | 64 | 2 |

Inferred · Status describes prior design evidence with scope corrections. A proposed tranche can still have a gap.  
Observed · X + PK-TOP-only before edits gives 9 routed, 30 native changes, 181 gaps, 69 cannot, 11 unknown.  
Inferred · AE094, AE077, AE078, PR032, PR016 and PR100 move from cannot to gap for local tasks.  
Inferred · T-PR-010 becomes a panel gap. T-PS-026 and PC068 need excluded system access.  
Proposed · T-PR-131 retains PK-TOP cannot. T6 addresses short local clips only, never the account-gated duration.  
Proposed · Eight unknowns have a conditional design. U means a required step has no assigned tranche.  
| Inferred status | routed | routed-native-change | gap | cannot | unknown | Total |
| --- | --- | --- | --- | --- | --- | --- |
| AE | 6 | 19 | 61 | 9 | 5 | 100 |
| PR | 3 | 8 | 47 | 39 | 3 | 100 |
| PS | 0 | 3 | 79 | 17 | 1 | 100 |
| All | 9 | 30 | 187 | 65 | 9 | 300 |
## Proposed family coverage · GAP1-capability-packages.md:131–148
Proposed · First four columns count mentions, even advanced and excluded work. One row may count several times.  
Proposed · Basic counts T0–T7 prerequisites only. Primary counts the first family of every row including X and U.  
| Proposed family | AE | PR | PS | Any | Basic | Primary |
| --- | --- | --- | --- | --- | --- | --- |
| 1 Structured edits and undo | 39 | 18 | 31 | 88 | 75 | 30 |
| 2 Raster fidelity and global work | 41 | 20 | 62 | 123 | 120 | 62 |
| 3 Peers and nested inputs | 26 | 5 | 25 | 56 | 17 | 7 |
| 4 Panels, gestures and actions | 14 | 11 | 24 | 49 | 29 | 21 |
| 5 Offline inference | 4 | 10 | 17 | 31 | 24 | 20 |
| 6 Time, state and cels | 19 | 11 | 1 | 31 | 23 | 8 |
| 7 Text, graphics and cues | 9 | 12 | 5 | 26 | 14 | 10 |
| 8 Formats and delivery | 11 | 13 | 19 | 43 | 30 | 27 |
| 9 Paths and shapes | 17 | 0 | 5 | 22 | 15 | 9 |
| 10 Reusable analysis | 10 | 16 | 0 | 26 | 17 | 10 |
| 11 Expressions and editable graphs | 19 | 2 | 8 | 29 | 14 | 8 |
| 12 Scene, camera and particles | 10 | 3 | 0 | 13 | 9 | 10 |
| 13 Combined placement | 1 | 15 | 0 | 16 | 11 | 9 |
| 14 Audio processing | 2 | 6 | 0 | 8 | 6 | 5 |
| 15 Network services | 6 | 29 | 11 | 46 | 0 | 35 |
| 16 External integration | 11 | 20 | 11 | 42 | 0 | 29 |
## Proposed overlap · 15 most frequent shared capabilities
Proposed · Count one leading SDK capability per T row using the SDK cell prefix. Ties sort by name.  
Proposed · The overlap ID reuses that capability. Each row still needs its own algorithm, grants and editor checks.  
| Proposed capability | AE | PR | PS | Total | Example IDs in app order |
| --- | --- | --- | --- | --- | --- |
| Local image inference | 1 | 1 | 14 | 16 | T-AE-001 / PR100 / PC001 |
| Atomic media output | 3 | 4 | 6 | 13 | AE094 / PR085 / PC081 |
| Stencil filters | 3 | 2 | 6 | 11 | T-AE-009 / PR032 / PC015 |
| Procedural pixels | 6 | 2 | 2 | 10 | T-AE-012 / PR034 / T-PS-021 |
| Panel actions | 7 | 1 | 1 | 9 | AE057 / PR001 / PC063 |
| Path geometry | 8 | 0 | 1 | 9 | T-AE-006 / - / PC106 |
| Editable type and graphics | 4 | 4 | 0 | 8 | T-AE-007 / PR020 / - |
| Global image statistics | 1 | 1 | 6 | 8 | T-AE-015 / PR041 / PC025 |
| Spatial resampling | 3 | 0 | 4 | 7 | T-AE-002 / - / T-PS-022 |
| Versioned motion analysis | 2 | 5 | 0 | 7 | T-AE-023 / PR033 / - |
| Local asset browser | 4 | 1 | 1 | 6 | T-AE-008 / T-PR-024 / PC115 |
| Optical blur | 4 | 0 | 2 | 6 | AE029 / - / T-PS-019 |
| Seeded film rendering | 0 | 2 | 4 | 6 | - / PR038 / PC004 |
| Atomic edits | 3 | 0 | 2 | 5 | T-AE-013 / - / PC121 |
| Colour transforms | 1 | 1 | 3 | 5 | T-AE-098 / PR035 / PC008 |

Proposed · Unique leading capabilities are PC003 (editable filter graph) and PC076 (cel exposure).  
Proposed · Recount the basic raster rows without global statistics and nonlocal repair and T2 falls from 61 to 51.  
Proposed · Split global work from fixed tile work if budgets remain open. Move shared selection checks ahead of T0.  
## Proposed exclusions and remaining uncertainty
Proposed · X has 35 network-first and 29 external-first tasks (13 device, 10 process or system, 6 native or script).  
Inferred · Network services are the largest gap. PR090, PR099 and PC066 require accounts or remote rights.  
Proposed · 22 more basic tasks retain local work but flag X later, including conditional service dependencies.  
Proposed · U covers T-AE-003 and T-AE-020. CPU maps at T3 and particles at T7 cannot prove requested GPU behavior.  
Inferred · Model rights, output fidelity, exact budgets, platform codecs and live deadlines remain unverified.  
Observed · D06/D07/D08 r3:3–8 retain open issues on colour, export paths and write-back respectively.  
## Proposed artist-to-editor checks
Observed · XAE:AE001 U5. video/sapphire.tsv:2–299 gives 241 core/core, 40 core/binding, 3 gap/binding, 14 gap/gap.  
Inferred · 298 entries describe one suite. SP232 tests alpha weights. SP293 still lacks selected-side tracking.  
Proposed · AE001 keys and transitions two clips. Author declares a key and mix recipe, families 3, 2, then 10.  
Proposed · EC T3 renders two float stacks. Check quarter weights, distinct transforms and HDR against a swap.  
Proposed · At T6 reject late masks after a trim. Suite parity, SP216 fan-out and vendor tracking stay unproved.  
Observed · XPR:PR010 names R07§5c and a marker spanning a cut. PK-TOP-PR:PR010 expects a named native change.  
Proposed · Move a sequence note to clips. A family 1 reducer splits the interval and proposes a guarded move.  
Proposed · FC T4 maps [8,12) across cut 10 onto [8,10) and [0,2) for zero-trim clips. Keep both texts in one undo.  
Proposed · Reject a stale trim before deleting the original. Speech recognition and caption layout stay out.  
Observed · XPS:PC035 names PC-G8. PC097 names PC-G10 and an external backend. These are distinct fill tasks.  
Proposed · PC035 repairs a scan. A family 2 program searches charged donor tiles and stages only damaged pixels.  
Proposed · PC T2 uses one scan. T3 adds a family 3 selection. Check a cross-tile scratch and protect intact pixels.  
Proposed · A changed selection cancels publication. T6 family 5 could add local weights, never a PC097 daemon.  
## Inferred differences from earlier assignments
Observed · D11-release-plan.md:35–36 uses P phases. PK-GAPMAP-final.md:20–35 identifies first intervention.  
Inferred · Compare P4–6 with T1–2, P7 with T3, P8 with T4–5, P9 with T6. T7 has no equivalent.  
Inferred · 54 of 164 comparable rows differ. Skip 89 dashes, 46 missing X rows and one phased U.  
Inferred · 75 of 246 assigned primary families differ. Eight X rows lack one. 94 IDs differ on either measure.  
Observed · PK-TOP differs from X on 26 of 254 raw statuses. Notes record competing full-scope verdicts.  
| Inferred example | X phase → proposed | GAPMAP → proposed | Why |
| --- | --- | --- | --- |
| AE029 | P7 → T2 | 3 → 2 | Multiscale bloom precedes a second layer. |
| AE097 | P5 → T6 | 4 → 8 | Variant delivery needs file and render custody. |
| PR034 | P7 → T2 | 3 → 2 | Single-shot noise precedes offset peers. |
| PR064 | P7 → T4 | 13 → 13 | A real cut requires overlap ownership beyond paired pixels. |
| PC003 | P4 → T4 | 2 → 11 | A reopenable filter requires an editable graph. |
