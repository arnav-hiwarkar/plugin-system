# PK-REL-r2 · Release plan through desktop qualification

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-REL-r2, file written 09:05 UTC, sha256 of the
> original `d964ddd30fa76886…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:06 done PK-REL-r2 · w5/PK-REL-r2/PK-REL-r2-final.md · d964ddd30fa76886 · 3 changes closed in
> design; replay 6 refused, 2 same; 74 active patches, 115 dependencies, 0 cycles; PC qualified in parallel saves 5
> EC/FC delivery waves; writer revoke tests at publication boundaries; Wasmtime mode owner-gated (OD-5). Leads decide:
> parallel qualification, backlog removal (P7–P9), evidence gates. **Delivered, not accepted.** Votes are in the V
> records; findings in the [register](../../LIMITS.md).

2026-12-15 · PK-REL-r2 · GPT-6.3 Astra Medium · Mac · design proposal
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb
source reading and arithmetic only; nothing built or run
Input SHA-256 below. Bare names are in cur. Counts include proposed minima. Sizes are estimates.
Identifiers, versions, dates, lines and fixture values are labels or inputs. No acceptance or execution credit.

```
d62e37cf24359239d2127c07906d35018cbcf23e6c348e53e16ba8f4e715725c  D06-effectcraft-r2.md
76855fdef7616c846e41e4afc321a3e70229b92ddd96a35461c0b83288f35dad  D06-effectcraft-r3.md
17d3f4b42a5cd7e4af88d57ab48aba522c8381fdaaa4f214fe3c28887b6b407d  D07-filmcraft-r3.md
6d5c00e90fc853542dfaefb6095253504b4d468d789524350ff3fcc1fb25c281  D08-photocraft-r3.md
b5cd78a9e84be6a9dbbe511cdb0d46257c37c7590c1fa8e010816fcd85029110  D11-release-plan.md
a597d5d082a778992228acc46ad7a7dbbe66cf4a533a61d4656829305a41a080  D47-output-routes.md
43899f985c5812d5fcc720ff82eb8ab9c47c1a8ea6cc53790dd5cc1f7e39f743  OD1-owner-decisions.md
27fe25958d8d7dacc42e79226fc29427a2d4d4ab15d2a28497634abfcecfc892  OD2-decision-sheet-check.md
bd883946e8d31ec9b2afdc0a3893ce966da1d2c65feb3e1dfe09fd783ab6a761  R04c-contract-r3-review.md
6299db0cd61a86f7e6c6721cfbfc8c574c143b3b8d36d47fae2e254d9248b147  R06b-d06r2-recheck.md
d5cf1d9bdda158334d12705b22eb39024b423a58d3eb0e49b03fdc4af8be1d1a  R07c-d07r3-recheck.md
6dc28da17f5e287cfc708d2bdac199853caaa1545132785852bb729ae652e3bc  R08c-d08r3-recheck.md
bcbf82a0d6d887902f5c77c48f8089871183d17c19dcf70f4af39097a27c353f  R11-release-review.md
d620a85654610ed55db652fe91963fda2052d5b5e863aedc9a628d0a64712ce8  R47-output-routes-review.md
2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23  cases.tsv
0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445  pk/PACKETS.md
397cce503a66a399ca86d43f1ef708c26fc61d2b3f645213ed5d97e9e218b369  w5/PK-REL/PK-REL-final.md
a86d6345a40f951f51652417a23a00b87f2b50c126c489c115fafd57ecf5e328  w5/PK-REL/PK-REL-m1-Inventory.md
b60ef88cd3827e31b88461a3d56b49ca528a11e8c0eb4b988d7543be0c6d9ead  w5/PK-REL/PK-REL-m2-Hardening.md
92ed8ab2cf3d3edfa0b9fcd8ba5a8e134e7f89375d5d1065ea948aca60b44781  w5/PK-REL/PK-REL-m3-Sequence.md
2f719b3380ce176fc3da0a04243408e4bd967ffc6a7737ee5068dc0fe1c8676c  w5/PK-REL/PK-REL-m4-Author.md
bbe491bd8b70a6a9f8e08ba459115262cf326c97a5f396274571aea7cdbcb710  w5/PK-REL/PK-REL-m5-Owner.md
91fe6a215c334687437f1a14e6cf7fca6800eb2278d0d9c8d1008e987c520070  w5/RV-PK-REL/RV-PK-REL-final.md
bf6244645db9625ea19791bdae474a6d2211296387b4a841b26db64eb6c0e15e  w5/RV-PK-REL/RV-PK-REL-m1-Citations.md
43a0b3c7ad846fb4de7f47db09bfdad31c5a0e02e4cdc6e1d6c6b76ad4f5c3c3  w5/RV-PK-REL/RV-PK-REL-m2-Numbers.md
455a516b7ec4209ebb1392ffdbc545a777968de9797c51dd6b1547f930b5922c  w5/RV-PK-REL/RV-PK-REL-m3-Replay.md
3981f9b7355b440118d85afea53cd302cc12f322aacda1286703809de380846a  w5/RV-PK-REL/RV-PK-REL-m4-Breaks.md
5287312a9828baf85710bd2294687455a7020e31da1fdb8268a94764edfbe0cf  w5/RV-PK-REL/RV-PK-REL-m5-Simplicity.md
53821e381bd706f38ce290ae6ebf530b3f7099bd2ac19962bcd23821c3442dbd  w5/PK-EC-r2/PK-EC-r2-final.md
```

## Inventory and ownership

Proposed replacement for D11:42–303. Prefix is accountable team. K owns kit, SL shared library,
EC EffectCraft, FC FilmCraft, PC PhotoCraft. S local, M several modules, L subsystem boundary.
Dependencies are immediate patch prerequisites plus phase gates in the sequence. Wave counts restart each phase.
External evidence gates below apply as well. IDs are local to this table. A dash means no within-phase prerequisite.

Counts and arithmetic from D06 r3:304, D07 r3:281, D08 r3:292 and D11:92–149
- Editor source counts 19 + 24 + 14 = 57. Add FC.C and Cut, PC.C, G, Recovery, W and Cut for 64.
- Kit 20 with K19 split into 3 gives 22. Shared 6 with SL3 split gives 7. Original count 93.
- P0 counts EC 8, FC 7, PC 6. EC has 7 plain fixes plus G. FC adds staging to its required 6.
  PC.Recovery takes disjoint roots and old-save isolation from D11:61–68 before PC.P enables any writer.

- Remove P7–P9 to backlog. Arithmetic 93 − (10 + 6 + 3) = 74 active patches. No optional feature offered.
  P4 has a kit pair and a PC lane. P5 starts separately per host. Wave is local to that phase and lane.

D06 r3 supplies IDs. R06b reviews r2 only. No r3 acceptance inferred. Use the proposed D06 r4 delta
w5/PK-EC-r2/PK-EC-r2-final.md:23–96,124–130 for EC.N5 and EC.G pending independent acceptance.
R4 controls narrower EC exits wherever the older plan differs.

|ID and owner|Work|Size|Needs|Phase|Wave|
|---|---|---|---|---|---|
|EC.N1|layered fidelity|M|—|P0|1|
|EC.N2|recovery|M|—|P0|1|
|EC.N3|solve ownership|M|—|P0|1|
|EC.N4|live replacement|M|—|P0|1|
|EC.N5|private finish, atomic switch, no skip or resume|L|—|P0|1|
|EC.A|actual timestamps|M|—|P0|1|
|EC.B|fallible stack|L|—|P0|1|
|EC.G|route fences per proposed r4|L|EC.N1 EC.N2 EC.N3 EC.N4 EC.N5 EC.A EC.B|P0|2|
|FC.N1|admission|L|—|P0|1|
|FC.P1n|unknown insert and GPU fallback|L|—|P0|1|
|FC.N2|retention|S|—|P0|1|
|FC.N3|roots|M|—|P0|1|
|FC.N4|overwrite|M|FC.N1 FC.N3|P0|2|
|FC.C|stage all outputs|L|—|P0|1|
|FC.G|switches and sibling fence|L|FC.N1 FC.P1n FC.N2 FC.N3 FC.N4 FC.C|P0|3|
|PC.H1|label parity|S|—|P0|1|
|PC.H2|smart outcomes and Rasterize|L|—|P0|1|
|PC.H3|atomic refresh|M|PC.H2|P0|2|
|PC.C|scale set staging|L|—|P0|1|
|PC.Recovery|isolate recovery and original|M|—|P0|1|
|PC.G|native route fences and adapters off|L|PC.H3 PC.C|P0|3|
|SL.3a|lock preflight|S|—|P1|1|
|SL.2|UI contract|M|SL.3a|P1|2|
|SL.3b|UI repins|M|SL.2|P1|3|
|K.01|wire|M|—|P1|1|
|K.02|schema and ports|L|K.01|P1|2|
|K.03|local pack inspection|M|K.01|P1|2|
|K.04|disabled install|M|K.03|P1|3|
|K.05|Wasmtime engine, mode per OD-5|L|K.03|P1|3|
|K.06|capture through handoff and scoped checks|L|K.02 K.05|P1|4|
|K.07|exact grant|L|K.04|P1|4|
|K.08|inspector|L|K.02 SL.3b|P1|4|
|K.17|degraded limits|S|K.06|P1|5|
|K.18|developer driver|M|K.03|P1|3|
|EC.D|sealed edits|L|EC.G|P1|1|
|EC.U1|resolver|M|EC.D|P1|2|
|EC.P3|CPU preview|L|EC.U1 K.06 K.07 K.08 K.18|P1|5|
|SL.1|storage primitives and repin|L|SL.3b|P2|1|
|EC.P2r|inert reader|L|EC.G SL.1|P2|2|
|K.19w|wire vectors|M|K.01|P2|1|
|FC.P0|discovery|M|FC.G K.04 K.07|P2|1|
|FC.U1|lane ownership|M|FC.P0|P2|2|
|FC.P2a|checked consumers|L|FC.P0 K.06|P2|2|
|FC.P1g|private raster|L|FC.P1n FC.U1 FC.P2a K.08|P2|3|
|SL.4|reader rollout and repin|M|SL.1|P3|1|
|K.09|placement|L|K.02 SL.1|P3|1|
|K.19c|carrier vectors|M|K.09 SL.4|P3|2|
|EC.P2w|durable writes|L|EC.P2r EC.D K.19c|P3|3|
|FC.P7|durable writes|L|FC.P1g FC.N2 FC.N3 FC.N4 K.19c|P3|3|
|PC.I|transfer identity|L|PC.G PC.H1|P3|1|
|PC.P|manifest reader and dormant writer|L|PC.I K.19c PC.Recovery|P3|3|
|K.10|terminal lease|M|K.06|P4|1|
|K.10j|recovery journal|L|K.10 SL.1|P4|2|
|PC.A|pin registry and test harness|L|PC.P FC.G K.07|P4|1|
|PC.V|private cache and refusing view|L|PC.A|P4|2|
|PC.B|adoption and clipboard|L|PC.V|P4|3|
|PC.E|external exits and receipt integration|L|PC.B K.10j|P4|4|
|PC.Q|approved integer finish|M|PC.E|P4|5|
|PC.F|placed CPU and Apply|L|PC.Q K.06|P4|6|
|PC.L|inspector|M|PC.F K.08|P4|7|
|K.11|strict centre identity|L|K.06|P5|1|
|K.13|device budgets and validation|L|K.06|P5|1|
|FC.N5a|inert clock|L|FC.P1n|P5|1|
|FC.N6|disable unsafe plane reuse|M|FC.G|P5|1|
|FC.N7|GOP and callback timestamps|M|—|P5|1|
|EC.P4|media identity|L|EC.P3 EC.A K.11|P5|2|
|EC.P5|delivery|L|EC.P4 EC.P2w K.10j|P5|3|
|FC.P4|picture identity|L|FC.P1g FC.N5a FC.N7 K.11 K.13|P5|2|
|FC.P8|delivery|L|FC.P4 FC.P7 FC.N6 K.10j|P5|3|
|PC.W|final writer qualification|L|PC.L K.10j|P5|1|
|K.19q|release suite|M|EC.P5 FC.P8 PC.W|P6|1|
|EC.P8|retirement|L|EC.P5 K.19q|P6|2|
|FC.Cut|retirement audit and switches|L|FC.P8 K.19q|P6|2|
|PC.Cut|purge audit and web disposition|L|PC.W K.19q|P6|2|

D47:337–359 a/b/c/d/e joins in order, already priced as scope in the rows
- EC A / B / N5 / P3 / P5. G closes all other exits first. D11 EC-N1 is D, not layered fidelity.
- FC N7 / P1n / C / P2a / G then P8. N7 covers hardware callback time. P1n includes skipped DSP.
- PC H2 / H2 then B / C / V / E then W. V carries refusing readers at all E sites until E qualifies them.
  A supplies a private placed-filter stand-in for A/B/E checks. Replay with F before L (R08c:178–201).

Each K row includes an EC consumer and an exact pin check in the same unit. For K10/j use EC private
queue crash fixtures before delivery. K13 uses EC admission refusal.
SL changes land before repins. SL3a checks UI and media type identity across locks including EC's filmcraft-media.
If convergence fails keep native types local and replan before K08 (R11:254–290). Serialize shared file edits.
No public feature follows from an isolated kit patch. Require independent correctness and cost review per unit.

Proposed file handoffs (R11:44–57). Serialize overlapping edits in this order and rerun both controls.
EC.N5 hands export and queue changes to EC.G after N4. FC.C owns staging before FC.G fences export,
with FC.N3 then N4 owning autosave. PC.H2 then H3 own smart rendering. PC.C hands scale writes to PC.G.
PC.Recovery owns recovery roots before PC.P touches save paths. PC.V precedes PC.E on conversion.
SL.3a reads frozen locks before SL.2 changes interfaces and SL.3b repins. Recheck on any concurrent lock edit.

## Hardening without guest code

P0 entry needs implementation and installed-test authorization. No kit, loader, guest, new file format or
release promise. Use native synthetic outcomes and r2 reasons. Contract r3 need not win a vote for P0.
R04c:234–272, R11:79–253, R06b:350–381, D06:53–160, D07:53–168, D08:169–190.

**First red record** before fixes. Count 3 paired probes, each with a healthy control. Save actual output,
expected difference and first unintended handoff. Absence of a predicted failure demands a corrected trace.
- EC plugins-effectcraft/crates/effects/src/plugin.rs:706–728 returns input on empty slot or prior buffer
  on error. Inject both natively. Distinguish two equal-ID occurrences. Neither failure may seed cache.
- FC plugins-filmcraft/crates/export/src/encoders.rs:438–454 takes a prepared plane by index and lengths.
  X5 native, abandon A, rewind and submit B at same index. Change one chroma patch. Decode and compare to B.
  For UHD 3840×2160 8-bit 4:2:0, arithmetic 8294400 + 2×2073600 = 12441600 bytes in either set.
  Require the baseline result recorded at P0, affected reuse switched off at G and corrected B at N6 by P5.
- PC plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1076–1095 ignores failed refresh and
  adopts content when cache is empty. Force missing link then Rasterize. Require unchanged smart layer,
  history and descriptor, named failure. Restore link and retry successfully.

**Exit manifest** after fixes. Count 21 P0 patches. Track independent indexes without summing their overlaps.
R11 ordered branch families, expected healthy sentinel calls by reach class (one demanded occurrence)

|Host|Reached|Bypass|Unknown|Total|Local route keys|
|---|---|---|---|---|---|
|EC|18|23|3|44|S1–96|
|FC|14|24|3|41|W1–82|
|PC|9|22|4|35|S1–102|
|Arithmetic|41|69|10|120|280|

Per key store build, branch, input hash, stage and occurrence, expected calls, terminal owner, allowed outcome,
actual calls, decoded bytes or state hash and reason. Freeze expected rows before testing. Separately join
D47's 196 function rows to real exits (R47:10–95). Split each codec, sidecar, worker return and alternate
writer. Include all extra branches below. Counts are floors. No unmatched branch, implicit skip or unknown
open path allowed. For every switched branch remove the switch in a test build and require its negative to fail.

X7 count 5 arms per key × 2 histories (cold and primed stale with delayed completion). Native control,
healthy tagged occurrence, typed failure, missing before lookup, revoke native eligibility after capture.
Arithmetic minimum 1200 family assertions and 2800 local route assertions, reusable in the same runs.
Reached healthy must produce the tag, bypass must show zero sentinel calls and independent source proof,
checked prior identity or explicit stop. Unknown stays switched before work with zero unsafe calls.
A missing producer cannot publish a successful result (F6). No healthy always-refuse shortcut on open paths.
Check files and replies before first public byte, edits before adoption, device at submit, caches at read and put.
On failure preserve destination and edits, clear displays on lost rights, mute affected audio with status,
drop bad caches, retain editable autosaves without unsafe previews. Never sample labelled display history.
For each host deny direct read, deferred edit and batch with a forbidden child. Count 9 native negatives.
No change, job or success reply. Kit consent tests begin later.

**Additional mandatory joins** (R07c:44–136, R47:133–158, R08c:74–121)
- EC include poster write, audio callback, browser reply and download, sidecars, pre-render and proxy adoption.
  Reject content fill before plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:464.
- FC adopt all 27 sampled corrections in R07c:44–82. W15 gate before capture at
  plugins-filmcraft/crates/automation/src/server.rs:456. Check again before inline render at :471 or
  bridge capture at :637–646, including seek and no-seek. Check before both replies at :477 and :661.
  Denied input must yield zero captures. Revoke after capture must yield no image reply.
  plugins-filmcraft/crates/ui-egui/src/app/control.rs:205 guards PNG publication only.
  W42/43 disable per job before
  plugins-filmcraft/crates/export/src/pipeline.rs:234. W50/76 stop before sidecars, stepped jobs and both web
  writes. W16 block CLI, MCP, direct bridge and pending batches at destination. W60 split library return
  from plugins-filmcraft/crates/engine/src/interchange.rs:209. Cover 3 production calls and their tests
  for write_file_new and its folder variant at plugins-filmcraft/crates/engine/src/interchange.rs:46,
  plugins-filmcraft/crates/engine/src/transcript_export/mod.rs:163 and
  plugins-filmcraft/crates/engine/src/commands.rs:5892. Include
  both writer implementations, queued PCM drain, export preview, peak reuse and old detached sibling copies.
- PC include recent, Navigator, Channels, automation previews, render_png_with_warnings and pattern and brush
  adoption at plugins-photocraft/crates/engine-core/src/cmd/pattern_cmds.rs:199 and
  plugins-photocraft/crates/engine-paint/src/cmd/brush_cmds.rs:1773. S32 authored, S63 rendered.
  Classify remaining compositor callers before opening any. Refuse historical preset, conversion and
  Copy Merged with visible reason, no clipboard overwrite. Guard both channel and layer targets.

**No-plugin regression ledger** per patch, publish behavior changes in release notes (R47:186–204).
- EC N1 recompose evaluated Normal opacity on contrasting plate, refuse unsupported Multiply. N2 collide
  then lower retention. N3 complete re-solve before checking edited camera lanes. N4 change comp before
  both attachments and inspect next read. N5 rerender empty, newer and overflow frames, fail mid-set with
  old bytes intact. A refuse invented time. B valid stack unchanged. G clean project still renders.
- FC N1 allowed direct command preserved. P1n unknown insert and unsampleable GPU input must surface failure.
  N2–4 test rotation, cleanup and contested save separately. C fail after first sidecar, no partial MXF.
  G deny uncertain cold, warm and detached sibling look while proven native sources pass. Before P5 test
  N5a inert ramp, N6 reuse cost and N7 actual callback time versus requested GOP hit.
- PC H1 preserve label validation. H2 keep unknown native PSD passthrough distinct from failed plugin.
  H3 cancel second refresh after mask move with no partial edit. C fail second scale or precompose, no files.
  G allow clean PSD and refuse unproved look. Recovery preserve aged sidecarless bundles.

PS1 T1–T3 × 3 hosts = 9 synthetic scenarios minimum. Rotate names, launch old recovery, save from an
already-open old process after new exit. Compare independently restored hashes including prior originals.
Cover adjacent, custom and untitled roots. EC force slot collision and sentinel, FC dirty replacement and
journal, PC age 25 h. Use protected disjoint destinations if old writer ignores locks. Fail on deletion.
One X2a cell fixes host, rate, route, workload, build and hardware. Never pool display with export.
For one workload and configuration, arithmetic 3 hosts × 3 rates × 2 routes = 18 cells minimum,
18 × 1200 = 21600 samples minimum. Use timed native demand even for still frames.
X2a installed native demand through display and verified export at 24/30/60 fps, count ≥400 samples per
batch × 3 batches = ≥1200 per cell. X3 count 3 A/A batches per cell. Record spread, misses, p50/p95/p99,
peak bytes and total time. No ratio claim. Rollback retains fenced recovery and old native format.
D11:309–331,499–528 and R11:291–329. No run evidence yet.

EC.N5 and EC.G override for P0 (w5/PK-EC-r2/PK-EC-r2-final.md:23–96,128).
At plugins-effectcraft/crates/export/src/out.rs:19–60 create can truncate and finish can flush or call a sink.
Stage privately on target volume before target open. Verify all encoders, sidecars and mux after close.
Only one atomic file replacement or whole directory switch. Refuse unsupported layouts before render.
No member rename loop, skip or resume. Short write, failed flush or cancellation retains seeded bytes.
Successful rerender must replace them. Budget old plus staged bytes. Test crash cleanup separately.
G adopts every S1–96 exit and correction in that delta before private use. For each cold and warm tag,
separately vary missing placement, slot failure, changed pin, stale parents, cancellation and native revoke.
Include revoke then regrant. Check recipient, status, bytes, history and cache. Closed exits see zero calls.
These overlap X7. Arithmetic 96 × 2 × (1 healthy + 6 faults) = 1344 EC checks minimum, never add to X7.

## Sequence and critical path

Strict through P3, then parallel lanes, all gates currently open. Arithmetic lower bound for code dependencies only.
One wave per patch assuming unlimited independent teams, no waiting for approvals, rollout, tests or reviews.
Within phase wave = 1 + maximum predecessor wave, empty maximum zero. Add lane start offsets below.
Same-file merges serialize in practice. One longest chain per phase is enough to reproduce each bound.

|Phase|Patches count|Depth|Cumulative waves|Example|
|---|---|---|---|---|
|P0|21|3|3|FC.N1 → FC.N4 → FC.G|
|P1|16|5|8|K.01 → K.03 → K.05 → K.06 → K.17|
|P2|7|3|11|FC.P0 → FC.U1 → FC.P1g|
|P3|7|3|14|K.09 → K.19c → EC.P2w|
|P4 kit|2|2|16|K.10 → K.10j|
|P4 PC|7|7|21|PC.A → PC.V → PC.B → PC.E → PC.Q → PC.F → PC.L|
|P5 EC and FC|9|3|19|K.11 → EC.P4 → EC.P5|
|P5 PC|1|1|22|PC.W|
|P6|4|2|24|K.19q → EC.P8|

Arithmetic P0–P3 end at 3, 8, 11, 14. Start both P4 lanes at offset 14. PC.E waits on K.10j.
EC/FC start P5 after kit at 16, PC starts after PC.L and kit at 21. Join max(19,22) + 2 = 24.
Against strict gates EC/FC save 24 − 19 = 5 waves. P6 saves 26 − 24 = 2. No early public release.
Count 74 patches. All edges must increase absolute wave. Evidence can only delay these lower bounds.
EC.P3 itself can integrate in P1 wave 5 after K06. No schedule in weeks inferred from sizes.
R11:53–78 corrected old 27 to 29 estimated engineer-weeks on its soft-edge graph. Its strict repair
estimated 56–58 before waits. Neither prices the replacement. Re-estimate after first red records.
Equal wave ties can serialize. Record actual engineering time by owner before forecasting weeks.
Phase gate witnesses below follow the patch that supplies them, before its dependent lane starts.

**P1** Both leads choose wire and permission subset before K01. Freeze only disposable current input.
Signed unchanged hardened EC X1a needs a real OD-5 guest, identity, loop, missing tile and trap.
Glow alone executes zero guest calls. Use F1/4/5/7/12 including different extents, two animated placements,
same-ID reinstall, independent preview and queued refusal, growth and revoke before preview reply. Run guest X7.
X2b paired identity, X4a physical peak and degraded response. Record cold, warm, cancelled, misses,
quality and paired tails against native. At 60 fps arithmetic 1000/60 ≈ 16.67 ms for the entire frame.
Measure remaining time on paired frames. No summing percentile estimates. No signed result means hold P1.
K07 reject wrong operation/parameters, unapproved development loads and unbound paths. No dev digest carry.
K.06 entry requires PK-VAL checked-type closing set and revocation epoch agreed against R47:96–132.
Hold until supplied and reviewed. Synchronous invariant branded closure, static return,
no slice, clone, send or share, forbid unsafe where named. Negative compilation tests for leakage and
brand mixing. Restrict kit access to reviewed editor output crates and check dependency graph.
Reissue on dequeue. Serialize epoch recheck with first irreversible use including async continuation.
Reject revoke after preview preparation before reply. No writer credit here.
Forbid presentation texture readback.
If isolation fails keep route closed. D06:26–52,382–413 and R06b:440–447 require no bypass even privately.

**P2** K19w archive and incompatible bind proof before wire freeze. X14 identical digest and input,
catalogue reference for operation semantics, native controls for costs. Check alpha and extra plane,
backend trace, extent and GPU refusal. FC clip, nest, adjustment, scopes and guest X7. F4 and X5 red record.
P0 designs these fixtures on paper. P2 must pass both rows before K.19w wire freeze and K.19c carrier freeze.

|Gate and owner|Disposable input after P1|Pass and stop rule|
|---|---|---|
|K.19w with AniCraft adapter owner, R11:415–427|Bind unchanged EC raster package to two symbol instances sharing a local frame. Edit one, reopen isolated state, undo in a separate trial and reopen again. Remove export hook. Deny permission, cancel and exceed combined budget separately. Trace a non-raster transaction.|Only edited occurrence changes, undo restores both. Missing hook refuses export. Each negative leaves no result or edit. Refuse unsupported transaction by name. Any kit app-name branch, dummy raster demand or changed digest blocks freeze.|
|K.19w with PC.I owner|Same digest on synthetic RGB with alpha, extra plane and two placement IDs. Round-trip disposable carrier, swap one ID and request unsupported layout.|Preserve distinct IDs and untouched plane on control. Reject stale identity and unsupported layout before write. New wire field or lane reopens both freezes.|

Fourth host reuses K.01–08, K.17–18, codecs and journal. Repeat native admission, lifecycle, UI, occurrence,
time, binding, consumer, coverage and invalidation checks. Durable use separately needs fenced roots, readers,
writer receipts and retirement. No fourth-host release. R11:417–427 supplies AniCraft anchors.

No production PC runtime needed. P1/P2 rollback isolate dev profile including clipboard, settings and queue.
Prove old documents never contain temporary placements. No automatic consent on reopen.
K.07 enable A privately, close, replace same ID with B, reopen and replay queued A. Require zero calls
until fresh B approval. Restore old profile and check clipboard, settings, queue and consent unchanged.

**P3** First irreversible boundary. SL4 refusing readers deployed before producers. K19c uses synthetic
vectors before writer landing. X8 T1–T3 and T7 with archived readers before live writes. Test EC JSON/XML,
FC flat/folder and checkpoint with older history, PC ZIP/directory and old open sweep. Freeze native lanes,
stub IDs, ownership, grants and operation versions. F5 relaunch, F10 duplicate/undo/duplicate, unknown
preservation, revoked reopen and clean plugin-free old reads. Old processes can ignore locks. Use separate
protected copy, refuse contested originals. Restore older binary with protected original only. Never downsave.
EC.P2w and FC.P7 each stage a valid save, revoke after staging before rename, then restore grant.
Old epoch must still fail under the publication guard. Require unchanged original, no success or pruning,
and fresh authorized control succeeds. Repeat at PC.P activation in P4 before enabling writes.
PC.P stays dormant in P3. R11:291–329,357–385.

**P4** PC.A depends on FC.G sibling denial including warm derivatives and EC refusal. Positive FC.FR waits.
Before enabling PC writes pass T4–T6 remap/subset, nested links, sidecarless sweep and T1–T3 again.
PC.A retire legacy in isolated profile. Test folder collision and smart dialog pin through recorded params
at plugins-photocraft/crates/ui-egui/src/dialogs/smart_filter_dialog.rs:116–121.
Today only ID and fields reach recorded_params. Require the captured pin as a separate argument.
Replace A by B with same ID. Edit must refuse. Revoke during flatten and batch. Replay all E sites with F.
F4/F9 soft edges, feathered selection, default RGB8, RGB16, F32, Lab and CMYK refusal where unsupported.
Q before F requires approved visible per-placement finish, preserve unchanged words and mix in recipe domain.
Without approval hold default support and explicitly offer a 32-bit managed copy for eligible Exact cases.
K10j reader installed before each P5 lane. PC destructive edits can survive rollback as native pixels. Preserve
original.
R08c:122–201,215–246. Cost includes cold recompute after reopen.

**P5** X13 independent ramp integral before inert N5a. Advance K11 and K13 prerequisites with OD-10
and media repin, no temporal or GPU offer. N7 validates callback against emitted picture. X5 and X6 disposable
tests on private writer hooks before delivery. Inject stale EC frame, FC equal-size planes, PC valid wrong PNG.
X6 capture around frame 900, unchanged twice then changed dependency must refuse. No reuse entitlement.
F5/6/7 every writer. Compare lease or paired digest at actual use. Stage privately with preflight space,
never resume EC sets. Else resume only verified members. Commit by one visible switch or refuse.
Crash after each private member and on both sides of the switch,
fence old readers and reconcile journal before retry. Rollback blocks unresolved sets. L-001/035 per route.
At each EC.P5, FC.P8 and PC.W exit revoke between prepare and actual device submit and separately
before file publication and final reply. Regrant must not revive queued work. Require zero denied submits,
no denied replacement or success and a matching permitted control. A closed device route proves rejection
before enqueue with zero submits and earns no positive credit. Never revoke already delivered bytes retroactively.
R07c:164–214, D11:407–423. K19q follows all writers. No K19q dependency on earlier vectors in reverse.

**P6** Require supported install, disable, uninstall, upgrade and rollback in all three, unseen author,
coverage review including partial cases and public loss decisions. Remove old loaders and helpers, scan
CLI, bridge, startup, settings and private flags. Old records inert with named repair. No migration or
legacy execution. Revert only to carrier-aware build with loaders disabled. Preserve grants off and files.
No default enablement. L-021/023/024 remain until proved.


Gate handoffs and early stops (R11:430–442). P0 wrong terminal or lost original blocks X7 or PS1.
SL.3a duplicate types block SL.2. K.05 with EC.P3 supplies X1a before P1 exit. Missing signed booking
or unresolved web parity holds the affected offer. FC.P1g and EC.P3 supply X14 before K.19w freeze.
A new PC layout or coupled symbol reopens wire. SL.4 and K.19c supply X8 before writer activation.
FC clock owner supplies independent X13 vectors before FC.N5a. Owner holds below also bind early scheduling.

## Author capabilities by exit

P4 author access requires PC.L. P5 offers open per qualified host. Current count of qualified editors is zero.
D11:333–455 narrowed by R04c:234–272, D06:26–52, D07:320–345, R07c:121–163 and D08:10–26.

|Exit|Author can now|Boundary and repair|
|---|---|---|
|P0|Read native failure reasons only|No guest or SDK access|
|P1|In private EC, declare current input, parameters and output, inspect, pack locally, enable exact digest and scrub two instances. Use a host operation or a bounded CPU function in the approved mode|No document writes or delivery. Fix missing tiles and request fresh consent for changed bytes|
|P2|Use identical package in private FC on clip, adjustment and nest. Compare catalogue reference and bind diagnostics|Current picture only. Temporal and linked sound fail at bind. GPU picture export off. UI, CLI and MCP name the unavailable mode|
|P3|Save EC/FC placements, recover, duplicate and explicitly upgrade with undo|Preserve missing entries inert. Restore exact build and reapprove. No grant travels on clipboard or in document|
|P4|Apply or place in private desktop PC on supported RGB, mask and reopen. Inspect finish and pin. Undo Apply once|No hidden conversion. Choose approved return recipe or managed F32 copy. Refuse unsupported signal before copying. No saved-look bake|
|P5|Test fresh CPU delivery on individually qualified EC sequences/movie, FC H.264 and PC flat PNG/TIFF/JPEG routes|No automatic substitute. Stop on unavailable build, stale lease, unsupported layered output or device. Fix and rerun|
|P6|Outside author follows guide for one portable unary raster package, local install, diagnosis, upgrade and removal|No promise of full product parity, legacy compatibility, unattended execution, guest scripts or structured edits|

Author work stays in declarations and algorithm. Hosts own signal conversion, receipts, clocks, native
undo and terminal checks. No new plugin permissions for internal hardening. Keep grants scoped by entry
and purpose. A native bypass must be an explicit edit. No network, distribution or silent replacement.
Case IDs loaded as a set from cases.tsv:2–301, count 300 distinct. No case upgraded by these milestones.

## Owner decisions and holds

OD1:18–53,393–423 and OD2:169–233. Proposed holds, no assumed consent. Count 35 distinct decisions
after folding OD-27 vendor exception into OD-26. First dependency wins over older urgency labels.
Owner decides product and authority. Both leads own LD1 before K02, LD2 before K09, r3 disposition,
evidence and precise refusal semantics. D04 r2 remains baseline until voted. Reopen affected proofs on change.

|When|Owner IDs|Decision and consequence if unresolved|
|---|---|---|
|Before evidence|OD-9, OD-11|Explicit build, installed-run and signing scope plus native-fix destination. Remain design-only without authority. Renew beyond authorized phases|
|Scope now|OD-36, OD-28, OD-29|Local files only, named browser refusal, approve sample corrections before coverage claims. No manager or download project|
|P0 recovery|OD-3, OD-21|Old-reader refusal, operation retention, version windows and disjoint recovery. Hold locks and durable writes|
|Now before P0 exits|OD-17, OD-20|Name failures and require explicit native bypass. No unattended consent. Public S1 held|
|Now|OD-5|Owner chooses Wasmtime mode before X1a booking or K.05. Reprice any runner requirement before proceeding|
|P1|OD-1, OD-4|Replace old proof milestones and name shared destination. Hold wire and shared changes otherwise|
|P1 signal|OD-31|Exact by default. Permit declared opt-in return only with approval. Blocks ordinary PC integer support at P4|
|Before P2|OD-34|Agree purge boundaries, gated automation and removal audit before cross-host rollout|
|P3 reader design|OD-2, OD-25|PC separately qualified, conditional manifest change with original retained. Hold PC carrier rollout|
|P4|OD-35|Bake only checked fresh pixels with exact build. Keep unavailable and historical looks out of edits|
|P5|OD-10, OD-18|Count repeated visits before K13. Refuse missing-build delivery. Exception waits for K16 and production X6|
|P6|OD-7, OD-12, OD-19|PC browser evidence or explicit loss approval, subset promise and blocking legacy behavior. Hold public cutover|
|Backlog P7|OD-13, OD-22|Exclude external audio formats, EC native uncoupled sound pending choice|
|Backlog P8|OD-33, OD-15, OD-16, OD-23|Refuse conflicting whole edit, devices and script bridges. Retain content caps pending approval|
|Backlog P9|OD-8, OD-24, OD-26 including former OD-27|Withhold unlicensed models, expanded pools, unqualified codecs and vendor native exceptions|
|Backlog P9|OD-30, OD-32|Live sound location and generated asset formats, storage, cleanup and quotas before activation|
|Standing|OD-6, OD-14|Network stays off. No online licence checks. Offline commercial terms remain separate|

OD2:10 governs OD-5 timing. OD-10 moves ahead of P5 because FC.P4 requires K13.
OD-33 must be settled earlier if any earlier operation offers partial replay. No such offer here.
OD-7 refusal alone cannot grant permission to lose existing functionality. Without approval retain the hold.
Backlog labels preserve decision routing only. No K.16 exception, FC.FR positive reader, live sound,
tool session, accelerated guest or codec expansion in this release. Replan separately before adoption.

## Review disposition and replay

RV-PK-REL-final.md required changes, design only. All three closed in text. None refused.
1. Closed. PC.P needs PC.Recovery even without barriers. W15 blocks before capture and rechecks reply.
   P1 tests preview reply, P3 tests each durable rename, P5 tests each delivery submit and publication.
2. Closed. Owner decides OD-5, OD-31 and OD-7/12/19. Leads vote only on evidence and sequencing.
   Parallel PC lane and backlog removal have separate votes.
3. Closed. P2 K.19w names AniCraft, the shared-frame fixture and all three structural failures before freeze.

Recomputed from the inventory. Count 115 explicit patch dependencies, 74 unique patches, zero unknown
predecessors or cycles. Every predecessor ends earlier. Phase gates are additional constraints.
Each replay below uses w5/RV-PK-REL/RV-PK-REL-m4-Breaks.md B1–B8. Same means the intended result survives.
Refused means the bad attempt stops. Counts 8 attempts, 2 same, 6 refused, zero wrong on paper.

|Attempt|Steps and decisive observation|Result|
|---|---|---|
|B1|Drop barriers, complete PC.I and K.19c, omit PC.Recovery. PC.P cannot land while aged recovery can be swept.|Refused|
|B2|Pass preview only. Stage EC and FC saves then revoke before rename. Repeat at each P5 submit. Preview-only implementation would publish and fails those exits.|Refused|
|B3|Both leads accept X1a criteria, leave OD-5 unanswered. No runtime choice, booking or K.05 proceeds. Analogous hold for integer finish and public scope.|Refused|
|B4|Abandon FC batch A, rewind, change chroma in equal-size B. G disables affected reuse. N6 must decode B before P8. An index-only hit fails.|Refused|
|B5|Remove PC link, empty cache, Rasterize. H2 must leave descriptor, layer and history intact. Restore link for positive control.|Refused|
|B6|Request affected screenshot and inline render. File-only guard fails zero-capture test. Start allowed capture then revoke. Both replies must suppress image bytes.|Refused|
|B7|Keep old build open, save new protected copy, issue old save. Compare restored originals under PS1. No overwrite permitted. Old build may misread a separately supplied new copy.|Same|
|B8|Hold PC.L, complete K.10j at 16. EC and FC can finish at 19. K.19q waits for PC.W even if it slips beyond 22.|Same|

Open evidence includes installed editor behavior, independent review of the r4 delta, PK-VAL handoff,
and engineer-week estimates after P0. No proposed fixture supplies execution credit.

## Vote sheet

Recommendation to both leads. Accept sequencing for design review only. Hold implementation and release.
No chapter vote inferred. Each row needs both votes.

|Decision|Choose|Alternative|Installed editor evidence still needed|
|---|---|---|---|
|First exit|Native P0 first|Start EC guest immediately|X7 real bypasses and uncontested recovery|
|Runtime|Owner OD-5. Leads require signed X1a in selected mode|Accept unsigned evidence|X1a trap containment, latency and peak footprint|
|Authority|Per-use check at terminal and per occurrence|Trust successful producer|Revoke after enqueue before actual submission|
|Compatibility|Split K19 and deploy refusing readers first|Single late compatibility suite|Old open Save, pruning and recovery after downgrade|
|FC delivery|Advance K11/K13, keep GPU picture off|Defer delivery and cutover|Correct decoded centre and plane after abandoned batch|
|PC default|Owner OD-31. Leads require approved Q before integer F|Withhold integer tests until later|Default blur, soft alpha and unchanged stored words|
|Saved result|Fresh delivery only through P6|Early saved output exception|Changed dependency and missing-build replay|
|Public scope|Owner OD-7/12/19. Leads require three desktop proofs plus loss approval|Separate evidence by host|Unseen author, legacy refusal, browser loss and rollback|
|P4 lane|Parallel PC after P3, P6 joins all writers|Strict P4 barrier|Actual PC qualification effort and contention|
|P7–P9|Remove 19 patches to backlog|Keep optional phases|None for scope, future routes need separate qualification|
|Unlike host|Require both disposable challenges before wire freeze|Freeze on EC and FC alone|AniCraft occurrence isolation and PC layout fidelity|
|Estimate|Reprice after native red records|Estimate from sizes now|Measured native repair effort|
