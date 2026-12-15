# PK-OWNER · Owner decision sheet, final draft

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-OWNER, file written 08:55 UTC, sha256 of the
> original `d03a59e48b6eec24…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:06 THREAD PK-OWNER STOPPED after RV2 · residual for the leads (wording, no mechanism): (1)
> reconcile OD-17 with OD-35 on display of a missing build; (2) say OD-8/OD-24 replace the prior model deferral (and
> align with GA-7's P9 deferral); (3) each nondefault answer names support duration, weight grant and codec/patent
> owner. Hold vote until fixed. **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · packet PK-OWNER · Opus Medium · editor pins EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`,
PhotoCraft `f488dbacd4bb` (taken from the brief; no editor source was read for this sheet) · inputs (sha256, first
16 hex): OD1 `43899f985c5812d5`, OD2 `27fe25958d8d7dac`, D43 r2 `d412ef4bc487d97f`, D47 `a597d5d082a77899`,
D48 `3472462fbe0f328d`, R40b `5c431df34803226f`, R42 `13cc16ef80f4468e`, R08c `6dc28da17f5e287c`, cases.tsv
`2b9705b1b5a2dbde` (300 ids loaded as a set) · source reading and arithmetic only; nothing built or run.
Draft for the two leads. It has not been sent to the owner.

## Summary in ten lines

1. 36 owner decisions (count): 7 needed now, 10 block the first build, 19 can wait.
2. Built from OD2's 35 rows plus D47's two user-visible questions; OD-18 merged into OD-35 (30 − 2 + 6 + 2).
3. Two defaults change from OD1/OD2: OD-31 and OD-5. Both need the owner's word, not silence.
4. OD-31: R08c blocks a first release that refuses every plugin on 8- and 16-bit documents, PhotoCraft's default.
5. Proposed: the host offers a named rounding, the artist picks once per placement, the author may opt out (R42).
6. OD-5: committed D115 and this run's "Wasmtime-first" goal say compiled Wasmtime in the editor; D11 says interpreter.
7. OD-35 now asks one question for a missing or revoked build: show, bake or export. R40b blocks until it is answered.
8. Models (OD-8, OD-24) take D48's three questions; generated media (OD-32) takes D43 r2's three, with r2 limits.
9. Five that unblock most: OD-9, OD-17, OD-31, OD-5, OD-35. Hard to reverse: OD-3, OD-12, OD-19, OD-21, OD-25, OD-34.
10. The six orphaned old owner choices (O5, O6, O7, O9, O10, O17) go to the leads unless the owner objects (OD2 §4).

**How to answer.** One line each, for example "OD-31: b". Silence keeps the default as a working assumption only.

## The sheet

Rows 1–7: needed now. Rows 8–17: block the first build (P0, P1). Rows 18–36: can wait.

| # | ID | Question (18 words or fewer) | Options | Default if you say nothing | What it blocks | Reversible later |
|---|---|---|---|---|---|---|
| 1 | OD-9 | May the team run installed editors and make signed measurement builds? | (a) yes, P0–P2, no pushes; (b) only after each plan is shown to you; (c) no | (a) | All evidence; P0 exit; X1a–X8 | yes |
| 2 | OD-36 | Is the in-app download path withdrawn, and does the Plugins window stay in scope? | (a) local files only, window stays; (b) download path kept for later; (c) window also out | (a) for this run | Scope of D04 r3; UI chapters | yes |
| 3 | OD-29 | Accept the After Effects corrections, the Premiere third pass, a Photoshop third pass and missing categories? | (a) accept all; (b) accept corrections only; (c) keep lists as they are | (a) (RT1) | Crosswalks, GAP1, NET1, OD-12 | yes, but each change reruns six counts |
| 4 | OD-28 | In other apps' web builds, do plugins get a browser tier or a named refusal? | (a) refuse by name per host; (b) browser-engine Worker tier; (c) bundled interpreter | (a) | D04 r3; D35 runtime | yes |
| 5 | OD-31 | On a new 8-bit or 16-bit document, may plugins write back through a visible rounding choice? | (a) refuse until the user converts to 32-bit; (b) host offers a registered rounding, artist picks once per placement, author may opt out; (c) convert silently | (b) (changed; see note 1) | D41, D42 §5, D45, first plugin, PC first release | yes |
| 6 | OD-5 | Where does guest code run for P1 to P6? | (a) Wasmtime compiled inside the editor; (b) compiled in a separately signed runner; (c) interpreter in the editor | (a), with (b) or (c) only if X1 refuses (a) (changed; see note 2) | D04 §4, D13b, L-007, P7 kernels | yes until P7 |
| 7 | OD-17 | If a plugin is missing, unapproved or fails, does export stop by name with an explicit bypass? | (a) stop by name; bypass is a visible native edit; (b) stop, no bypass; (c) skip silently | (a) | X7, public S1, SINK1's 80 unbound routes | yes before a public build |
| 8 | OD-1 | Does the API 4 proof replace old API 3 milestone steps 1, 3, 4 and 5? | (a) yes, keep retirement tests; (b) run both | (a) | P1, K-01 | yes |
| 9 | OD-3 | Approve file versions, old-build refusal, support windows and how long operation revisions stay available? | (a) conditional bump, mixed versions locked; (b) a fixed support window per version | (a) | P0 locks, P3 data, D41 pins | no, once files ship |
| 10 | OD-4 | Name the shared-code destination now, and reserve format numbers later? | (a) name craft-libs now; (b) decide at P3 | (a); no push follows | P1, SL-1 | yes |
| 11 | OD-11 | Will you forward native fixes upstream yourself, or do they stay in our forks? | (a) you forward P0 fixes; (b) they stay in forks | (a) | P0 entry only | yes |
| 12 | OD-21 | After a crash or rollback, where does recovered plugin work live? | (a) new recovery folders old builds ignore; (b) inside existing recovery files | (a) | Every durable write; 4 P0 patches | no, once files ship |
| 13 | OD-33 | When the document changed under a plugin edit, may it retry or apply only part? | (a) refuse whole, offer a fresh run; (b) retry automatically; (c) apply parts still valid | (a) | D04 §1, D18 §3, D15 | yes |
| 14 | OD-34 | At cutover, which old in-editor paths are removed, and which stay as gated host features? | (a) remove loaders and the legacy effect helper, gate automation; (b) remove every script route; (c) keep all until P6 | (a) | P2 entry, P6, SINK1 routes | no, once code is removed |
| 15 | OD-35 | When the exact build is gone or revoked, may a saved result be shown, baked or exported? | (a) nothing current: badged view only while the build is missing, cleared on revocation; (b) labelled export allowed; (c) as today | (a) (merges OD-18; see note 3) | PC-P2, P5/P7 exceptions, D47 V rows, R40b | yes |
| 16 | OD-37 | May old plugin records with only an id bind automatically to an installed plugin? | (a) no, the user picks once and a new pin is recorded; (b) bind to the only installed match | (a) (D47) | PC P4 loads, recorded actions | yes |
| 17 | OD-38 | Where a destination cannot publish a file set at once, refuse or allow incomplete sets? | (a) refuse before writing; (b) write and warn | (a) (D47) | EC c, FC c, PC c export patches | yes |
| 18 | OD-2 | Design PhotoCraft fully now, and qualify it separately in P4? | (a) yes; (b) defer PhotoCraft design | (a); costs PhotoCraft design time before any proof | P4 | yes |
| 19 | OD-6 | Keep the no-network rule, or allow manual hand-off or host-brokered requests? | (a) keep, 0 rows gained; (b) easier manual file hand-off, about 31 rows; (c) brokered requests to approved destinations, about 38 rows | (a) (RULES 16) | 24 ranked targets; P9 | yes |
| 20 | OD-7 | In PhotoCraft's web build: Worker tier, bundled interpreter, or a stated loss? | (a) Worker if the test passes, else stated loss; (b) interpreter; (c) no plugins on web | (a) | PC-P8, P6 | yes |
| 21 | OD-8 | Which model weight licences are allowed, and how do weights reach the machine? | (a) EC's 7 licence ids plus CC-BY-4.0, separate model file; (b) also code-only grants; (c) defer all to P9 | (a) (D48 q1; see note 1) | P9 model jobs; 2 of 39 model rows | yes |
| 22 | OD-10 | Do repeated GPU shared-memory reads count against the per-pixel visit cap? | (a) count every read; (b) count once per tile | (a) | P7 temporal | yes |
| 23 | OD-12 | What may the first release promise while most target rows lack a route? | (a) hold claims until P5 passes in all three; (b) promise per editor as each passes | (a) | P6 | no, once promised |
| 24 | OD-13 | Host VST3, AU and CLAP audio plugins, or exclude them in writing? | (a) exclude in writing; (b) plan a host bridge; (c) leave unstated | (c) today; (a) proposed | Audio rows, L-012 | yes |
| 25 | OD-14 | May licence checks go online, or only use offline licence files? | (a) offline files only; (b) online checks | (a) | Commercial authors | yes |
| 26 | OD-15 | May plugins drive control hardware or send live picture and sound to output devices? | (a) reserved and refused; (b) host-owned devices only; (c) allow | (a) | 11 "cannot" rows; P8 | yes |
| 27 | OD-16 | May plugins run scripts or link directly to other running apps? | (a) no: typed host edits, manual file round trip; (b) recorded guest actions; (c) live links | (a) | P8; AE077–AE088 | yes |
| 28 | OD-19 | At cutover, may an old plugin block rendering until the user acts? | (a) yes, named, as in R06b; (b) render without it | (a) | P6 | no, after cutover |
| 29 | OD-20 | With no window (batch, command line, farm), which plugins run and who consented? | (a) none until a consent record exists; (b) consent copied with the project | (a); farm renders fail without a record | Public S1; farm rows | yes |
| 30 | OD-22 | Should plugin audio follow time remapping in EffectCraft? | (a) no, uncoupled like native; (b) yes | (a) | P7 sound | yes |
| 31 | OD-23 | May code-free content packs exceed 512 MiB? | (a) up to 4 GiB; (b) keep 512 MiB | (a) | P8 | yes |
| 32 | OD-24 | Model files: what size cap, may plugins embed them, and may the pool grow? | (a) 4 GiB per file, separate file, pool fixed until P9; (b) 1 GiB per file; (c) embed small models | (a) (D48 q2, q3; see note 2) | P9 large models | yes |
| 33 | OD-25 | Move PhotoCraft to manifest 2 the first time a file holds a plugin? | (a) yes, keep a legacy original; (b) stay on manifest 1 | (a) | P4 | no, once files ship |
| 34 | OD-26 | Per codec and direction: host codec, vetted vendor code, or withhold; who holds licences? | (a) withhold until qualified; (b) host codec; (c) vetted vendor binary | (a) (OD2's reading; D18 r2 states none) | P9 decode; PR083, PR087 | yes |
| 35 | OD-30 | Does the first release include live guest audio, and where would it run? | (a) offline audio only until P9; (b) live in a runner; (c) live in the editor | (a) | P9; SoundCraft cells | yes |
| 36 | OD-32 | Where do plugin-made clips live, in which formats, under which disk limits? | (a) project-adjacent folder; ProRes LT MOV, mono WAV, PC embedded raster; D43 r2 caps; (b) app cache; (c) embed small assets | (a) (D43 r2; see note 3) | D04 r3 Job, D13c, D22, P9 | yes |

## Where each change comes from

- OD-31 (row 5): `cur/R08c-d08r3-recheck.md:9`, `:227`; `cur/R42-signal-identity-review.md:214`, `:228` (D41
  conflict C4 stays for the leads). Cost (a): every PhotoCraft user converts each document first. Cost (b): one
  visible choice; changed pixels rounded by a named recipe; unchanged pixels keep their stored words.
- OD-5 (row 6): OD2 §3.1 (`cur/OD2-decision-sheet-check.md:104`) quotes committed D115 "guarded Wasmtime" against
  D11/D38's interpreter. Whatever the owner says, the leads retire the other line.
- OD-35 (row 15): `cur/R40b-validity-r2-replay.md:214`, `:232`; `cur/D47-output-routes.md:66`, `:383`. Default
  separates "build missing" (badged view, never exported or baked) from "revoked" (cleared), as R40b asks.
- OD-37, OD-38 (rows 16, 17): `cur/D47-output-routes.md:384`, `:385`, `:326`.
- OD-8, OD-24 (rows 21, 32): `cur/D48-model-custody.md:5`, `:294`, `:319`–`:327`. Licence sufficiency is for
  owner and counsel (`:335`).
- OD-32 (row 36): `cur/D43-generated-media-r2.md:126`–`:136`, `:187`, `:272`–`:275`. Limits: Job 4 GiB, document
  12 GiB, staging 16 GiB, floor max(8 GiB, 5 %) (arithmetic in D43 r2; products rechecked). OD2's r1 text
  ("H.264 only as explicit delivery") is superseded.
- All other rows: wording and defaults from OD2 §1 and §6; options from OD1 §§2–10.
- Case ids cited (AE077–AE088, PR083, PR087) are all present in the 300-id set (count 14 of 14).

## Not owner rows (for the leads)

From OD2 §2 and the read reviews: editor upgrades and who declares them compatible, and how a bad declaration
is withdrawn (R40b `:229`, block); suspension per digest per session (R13e §5); a panel extension surface; revoke
order for committed jobs; D41's 26 operations under O17; D41/D42 conflicts C1–C7 (R42); R08c's linked-child
refusal owner and the two unbound preset routes (`cur/R08c-d08r3-recheck.md:226`).

## Vote sheet

| Decision | Chosen | Alternative | Only a run in an installed editor could settle |
|---|---|---|---|
| Sheet size and order | 36 rows, by urgency | OD2's 35 rows | — |
| OD-31 default | Host-offered rounding, artist picks once | Refuse on 8/16-bit (OD2) | Blur on a new 8-bit PC document reaches a picture in 4 clicks; identity output changes 0 stored words (R08c test) |
| OD-5 default | Wasmtime in the editor (D115) | Interpreter first (D11) | X1: signed macOS build accepts the compiled engine; startup and kernel speed |
| OD-35 merge | One row: show, bake, export after missing or revoked build | Separate OD-18 and OD-35 | Warm and purged cache fixtures refuse Rasterize and export after revocation |
| OD-35 default | Badged view while missing, cleared on revocation | Clear in both (D47) | Whether a badged view is ever mistaken for current output by users |
| OD-37, OD-38 as owner rows | Yes, D47's defaults | Leave to leads | Destinations without atomic group publication on each platform |
| OD-8 and OD-24 absorb D48 | Yes; 7 ids + CC-BY-4.0, 4 GiB, no embedding | Separate rows; 1 GiB cap | Load memory of the three default models on the executor; 2 GB/s hashing |
| OD-32 uses D43 r2 | ProRes LT, mono WAV, PC raster; r2 caps | OD2's r1 text | Profile round-trips, ENOSPC and floor behaviour |
| OD-36 default | Local files only, window stays | Keep download path | — |
| Remove rather than add | OD-27 and OD-18 merged; no new mechanism | Keep 38 rows | — |
