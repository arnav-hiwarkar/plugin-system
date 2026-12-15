# PK-REL · Release plan revision 2

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-REL, file written 08:54 UTC, sha256 of the
> original `397cce503a66a399…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:11 THREAD PK-REL STOPPED after RV2 · owner, author and sequencing sections READY FOR VOTE;
> inventory residual (text): (1) split EC P0 rows, refusal halves to EC.G or later; (2) for plugin items only, refuse
> Skip Existing and storage overflow at queue time; sequences publish only into a new empty folder; (3) run a queued
> job only if the grant is unchanged since queuing. Unverified: FC/PC versions of the split. **Delivered, not
> accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

2026-12-15 · PK-REL · GPT-6.3 Astra Medium · Mac · design proposal
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb
source reading and arithmetic only; nothing built or run
Input SHA-256 in cur except D06 from w5/D06r3 and PACKETS from pk

```
b5cd78a9e84be6a9dbbe511cdb0d46257c37c7590c1fa8e010816fcd85029110  D11-release-plan.md
bcbf82a0d6d887902f5c77c48f8089871183d17c19dcf70f4af39097a27c353f  R11-release-review.md
a597d5d082a778992228acc46ad7a7dbbe66cf4a533a61d4656829305a41a080  D47-output-routes.md
d620a85654610ed55db652fe91963fda2052d5b5e863aedc9a628d0a64712ce8  R47-output-routes-review.md
17d3f4b42a5cd7e4af88d57ab48aba522c8381fdaaa4f214fe3c28887b6b407d  D07-filmcraft-r3.md
d5cf1d9bdda158334d12705b22eb39024b423a58d3eb0e49b03fdc4af8be1d1a  R07c-d07r3-recheck.md
6d5c00e90fc853542dfaefb6095253504b4d468d789524350ff3fcc1fb25c281  D08-photocraft-r3.md
6dc28da17f5e287cfc708d2bdac199853caaa1545132785852bb729ae652e3bc  R08c-d08r3-recheck.md
76855fdef7616c846e41e4afc321a3e70229b92ddd96a35461c0b83288f35dad  D06-effectcraft-r3.md
6299db0cd61a86f7e6c6721cfbfc8c574c143b3b8d36d47fae2e254d9248b147  R06b-d06r2-recheck.md
43899f985c5812d5fcc720ff82eb8ab9c47c1a8ea6cc53790dd5cc1f7e39f743  OD1-owner-decisions.md
27fe25958d8d7dacc42e79226fc29427a2d4d4ab15d2a28497634abfcecfc892  OD2-decision-sheet-check.md
bd883946e8d31ec9b2afdc0a3893ce966da1d2c65feb3e1dfe09fd783ab6a761  R04c-contract-r3-review.md
2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23  cases.tsv
0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445  PACKETS.md
```

No acceptance or execution credit. Numbers in IDs, formats, versions and citations denote labels.
Table totals are counts. Sizes are scope estimates. Proposed test minima are counts.

## Inventory and ownership

Proposed replacement for D11:42–303. Prefix is accountable team. K owns kit, SL shared library,
EC EffectCraft, FC FilmCraft, PC PhotoCraft. S local, M several modules, L subsystem boundary.
Dependencies are immediate patch prerequisites plus all earlier phase exits. Wave counts restart each phase.
External evidence gates below apply as well. IDs are local to this table. A dash means no within-phase prerequisite.

Counts and arithmetic from D06 r3:302, D07 r3:281, D08 r3:290 and D11:92–149
- Editor source counts 19 + 24 + 14 = 57. Add FC.C and Cut, PC.C, G, Recovery, W and Cut for 64.
- Kit 20 with K19 split into 3 gives 22. Shared 6 with SL3 split gives 7. Total 93 proposed patches.
- P0 counts EC 8, FC 7, PC 6. EC has 7 plain fixes plus G. FC adds staging to its required 6.
  PC.Recovery takes disjoint roots and old-save isolation from D11:61–68 before PC.P enables any writer.

|ID and owner|Work|Size|Needs|Phase|Wave|
|---|---|---|---|---|---|
|EC.N1|layered fidelity|M|—|P0|1|
|EC.N2|recovery|M|—|P0|1|
|EC.N3|solve ownership|M|—|P0|1|
|EC.N4|live replacement|M|—|P0|1|
|EC.N5|stage sets and disable skip|L|—|P0|1|
|EC.A|actual timestamps|M|—|P0|1|
|EC.B|fallible stack|L|—|P0|1|
|EC.G|route fences|L|EC.N1 EC.N2 EC.N3 EC.N4 EC.N5 EC.A EC.B|P0|2|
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
|K.05|Wasmtime interpreter|L|K.03|P1|3|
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
|PC.P|manifest reader and dormant writer|L|PC.I K.19c|P3|3|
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
|K.12|optional signed runner|L|—|P7|1|
|K.16|observation trace|L|K.11|P7|1|
|EC.P6|accelerator|L|EC.P5 K.13|P7|1|
|FC.N5b|ramp activation|L|FC.N5a FC.P4 FC.P7|P7|1|
|FC.P3|transitions|L|FC.N5b FC.P2a|P7|2|
|FC.P5|titles|L|FC.P3 FC.P7|P7|3|
|FC.P6a|offline sound|L|FC.P3 FC.P8|P7|3|
|PC.R|durable results|L|PC.L|P7|1|
|FC.FR|positive sibling reader|M|FC.G SL.4 PC.R|P7|2|
|PC.T|protected footage|L|PC.R FC.FR|P7|3|
|SL.6|transactions|L|SL.1|P8|1|
|K.14|sessions|L|K.06 K.08 SL.6|P8|2|
|K.15|records|L|K.09 K.14|P8|3|
|EC.U2|tool host|L|EC.P3 K.14|P8|3|
|EC.P7|proposals|L|EC.P2w EC.U2 K.15|P8|4|
|FC.U2|monitor|M|FC.U1 FC.P1g K.14|P8|3|
|SL.5|media registry|L|SL.1|P9|1|
|FC.P6b|live worker|L|FC.P6a|P9|1|
|FC.J1|job adoption|L|FC.N1 FC.P7 FC.P8 FC.P6a K.14|P9|1|

D47:337–359 a/b/c/d/e joins in order, already priced as scope in the rows
- EC A / B / N5 / P3 / P5. G closes all other exits first. D11 EC-N1 is D, not layered fidelity.
- FC N7 / P1n / C / P2a / G then P8. N7 covers hardware callback time. P1n includes skipped DSP.
- PC H2 / H2 then B / C / V / E then W. V carries refusing readers at all E sites until E qualifies them.
  A supplies a private placed-filter stand-in for A/B/E checks. Replay with F before L (R08c:178–201).

Each K row includes an EC consumer and an exact pin check in the same unit. For K10/j use EC private
queue crash fixtures before delivery. K13 uses EC admission refusal. K16 uses EC changed-read replay.
SL changes land before repins. SL3a checks UI and media type identity across locks including EC's filmcraft-media.
If convergence fails keep native types local and replan before K08 (R11:254–290). Serialize shared file edits.
No public feature follows from an isolated kit patch. Require independent correctness and cost review per unit.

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
- FC adopt all 27 sampled corrections in R07c:44–82. W15 guard first capture at
  plugins-filmcraft/crates/ui-egui/src/app/control.rs:205. W42/43 disable per job before
  plugins-filmcraft/crates/export/src/pipeline.rs:234. W50/76 stop before sidecars, stepped jobs and both web
  writes. W16 block CLI, MCP, direct bridge and pending batches at destination. W60 split library return
  from plugins-filmcraft/crates/engine/src/interchange.rs:209. Include all 11 write_file_new callers,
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
X2a installed native demand through display and verified export at 24/30/60 fps, count ≥400 samples per
batch × 3 batches = ≥1200 per cell. X3 count 3 A/A batches per cell. Record spread, misses, p50/p95/p99,
peak bytes and total time. No ratio claim. Rollback retains fenced recovery and old native format.
D11:309–331,499–528 and R11:291–329. No run evidence yet.

## Sequence and critical path

Strict phase exits, all gates currently open. Arithmetic lower bound for code dependencies only.
One wave per patch assuming unlimited independent teams, no waiting for approvals, rollout, tests or reviews.
Within phase wave = 1 + maximum predecessor wave, empty maximum zero. Prior phases contribute their full depth.
Same-file merges serialize in practice. One longest chain per phase is enough to reproduce each bound.

|Phase|Patches count|Depth|Cumulative waves|Example|
|---|---|---|---|---|
|P0|21|3|3|FC.N1 → FC.N4 → FC.G|
|P1|16|5|8|K.01 → K.03 → K.05 → K.06 → K.17|
|P2|7|3|11|FC.P0 → FC.U1 → FC.P1g|
|P3|7|3|14|K.09 → K.19c → EC.P2w|
|P4|9|7|21|PC.A → PC.V → PC.B → PC.E → PC.Q → PC.F → PC.L|
|P5|10|3|24|K.11 → EC.P4 → EC.P5|
|P6|4|2|26|K.19q → EC.P8|
|P7|10|3|29|FC.N5b → FC.P3 → FC.P5|
|P8|6|4|33|SL.6 → K.14 → EC.U2 → EC.P7|
|P9|3|1|34|SL.5|

Arithmetic to EC private exit 3+5=8 waves, FC 11, all desktop private 21, delivery 24, supported 26.
EC.P3 itself can integrate in P1 wave 5 after K06. No schedule in weeks inferred from sizes.
R11:53–78 corrected old 27 to 29 estimated engineer-weeks on its soft-edge graph. Its strict repair
estimated 56–58 before waits. Neither prices the replacement. Re-estimate after first red records.
Rank by phase then wave strictly increases for each patch edge. Equal wave ties can serialize.
Phase gate witnesses below follow the patch that supplies them, before the next phase starts.

**P1** Both leads choose wire and permission subset before K01. Freeze only disposable current input.
Signed unchanged hardened EC X1a needs a real interpreter guest, identity, loop, missing tile and trap.
Glow alone executes zero guest calls. Use F1/4/5/7/12 including different extents, two animated placements,
same-ID reinstall, independent preview and queued refusal, growth and revoke before submit. Run guest X7.
X2b paired identity, X4a physical peak and degraded response. Record cold, warm, cancelled, misses,
quality and paired tails against native. At 60 fps arithmetic 1000/60 ≈ 16.67 ms for the entire frame.
Measure remaining time on paired frames. No summing percentile estimates. No signed result means hold P1.
K07 reject wrong operation/parameters, unapproved development loads and unbound paths. No dev digest carry.
K06 requires R47:96–132 safeguards before entry. Synchronous invariant branded closure, static return,
no slice, clone, send or share, forbid unsafe where named. Negative compilation tests for leakage and
brand mixing. Restrict kit access to reviewed editor output crates and check dependency graph.
Reissue on dequeue. Serialize epoch recheck with first irreversible use including async continuation.
Reject revoke between staging and rename, device submit or reply. Forbid presentation texture readback.
If isolation fails keep route closed. D06:26–52,382–430 and R06b:440–447 require no bypass even privately.

**P2** K19w archive and incompatible bind proof before wire freeze. X14 identical digest and input,
catalogue reference for operation semantics, native controls for costs. Check alpha and extra plane,
backend trace, extent and GPU refusal. FC clip, nest, adjustment, scopes and guest X7. F4 and X5 red record.
Before freezing run an unlike-host bind/refusal exercise and synthetic PC layout and carrier challenge.
No production PC runtime needed. P1/P2 rollback isolate dev profile including clipboard, settings and queue.
Prove old documents never contain temporary placements. No automatic consent on reopen.

**P3** First irreversible boundary. SL4 refusing readers deployed before producers. K19c uses synthetic
vectors before writer landing. X8 T1–T3 and T7 with archived readers before live writes. Test EC JSON/XML,
FC flat/folder and checkpoint with older history, PC ZIP/directory and old open sweep. Freeze native lanes,
stub IDs, ownership, grants and operation versions. F5 relaunch, F10 duplicate/undo/duplicate, unknown
preservation, revoked reopen and clean plugin-free old reads. Old processes can ignore locks. Use separate
protected copy, refuse contested originals. Restore older binary with protected original only. Never downsave.
PC.P stays dormant. R11:291–329,357–385.

**P4** PC.A depends on FC.G sibling denial including warm derivatives and EC refusal. Positive FC.FR waits.
Before enabling PC writes pass T4–T6 remap/subset, nested links, sidecarless sweep and T1–T3 again.
PC.A retire legacy in isolated profile. Test folder collision and smart dialog pin through recorded params
at plugins-photocraft/crates/ui-egui/src/dialogs/smart_filter_dialog.rs:116–121.
Today only ID and fields reach recorded_params. Require the captured pin as a separate argument.
Replace A by B with same ID. Edit must refuse. Revoke during flatten and batch. Replay all E sites with F.
F4/F9 soft edges, feathered selection, default RGB8, RGB16, F32, Lab and CMYK refusal where unsupported.
Q before F requires approved visible per-placement finish, preserve unchanged words and mix in recipe domain.
Without approval hold default support and explicitly offer a 32-bit managed copy for eligible Exact cases.
K10j reader installed before P5. PC destructive edits can survive rollback as native pixels. Preserve original.
R08c:122–201,215–246. Cost includes cold recompute after reopen.

**P5** X13 independent ramp integral before inert N5a. Advance K11 and K13 prerequisites with OD-10
and media repin, no temporal or GPU offer. N7 validates callback against emitted picture. X5 and X6 disposable
tests on private writer hooks before delivery. Inject stale EC frame, FC equal-size planes, PC valid wrong PNG.
X6 capture around frame 900, unchanged twice then changed dependency must refuse. No reuse entitlement.
F5/6/7 every writer. Compare lease or paired digest at actual use. Stage privately with preflight space,
resume only verified members. Commit set by single visible switch or refuse. Crash between every member move,
fence old readers and reconcile journal before retry. Rollback blocks unresolved sets. L-001/035 per route.
R07c:164–214, D11:402–416. K19q follows all writers. No K19q dependency on earlier vectors in reverse.

**P6** Require supported install, disable, uninstall, upgrade and rollback in all three, unseen author,
coverage review including partial cases and public loss decisions. Remove old loaders and helpers, scan
CLI, bridge, startup, settings and private flags. Old records inert with named repair. No migration or
legacy execution. Revert only to carrier-aware build with loaders disabled. Preserve grants off and files.
No default enablement. L-021/023/024 remain until proved.

**P7–P9** Optional proposals. P7 X1 signed arms and X4 runner before custom K12 integration with EC.P6.
D24 ramp and D46 cut before activation. F8 time, F11 global chain, F12 growth and F2 bounce.
K16 uses disposable X6 then full replay before any saved delivery. PC.R requires storage proof, FC.FR
cold and warm reader rollout before PC.T. Roll back by required-feature refusal. P8 F3 unrelated edit,
one undo per drag, cancel on lost focus and no stale adoption. Preserve committed objects. P9 F2 late block
silence, J1 separate asset and job adoption, codec round trip. Preserve produced media and opaque records.
Models, further hosts and PC extensions beyond D08 remain unpriced and withheld. R04c:234–272.

## Author capabilities by exit

Proposed offers conditional on evidence. Current count of qualified editors is zero.
D11:333–455 narrowed by R04c:234–272, D06:26–52, D07:320–345, R07c:121–163 and D08:10–26.

|Exit|Author can now|Boundary and repair|
|---|---|---|
|P0|Read native failure reasons only|No guest or SDK access|
|P1|In private EC, declare current input, parameters and output, inspect, pack locally, enable exact digest and scrub two instances. Use a host operation or an interpreted bounded CPU function|No document writes or delivery. Fix missing tiles and request fresh consent for changed bytes|
|P2|Use identical package in private FC on clip, adjustment and nest. Compare catalogue reference and bind diagnostics|Current picture only. Temporal and linked sound fail at bind. GPU picture export off. UI, CLI and MCP name the unavailable mode|
|P3|Save EC/FC placements, recover, duplicate and explicitly upgrade with undo|Preserve missing entries inert. Restore exact build and reapprove. No grant travels on clipboard or in document|
|P4|Apply or place in private desktop PC on supported RGB, mask and reopen. Inspect finish and pin. Undo Apply once|No hidden conversion. Choose approved return recipe or managed F32 copy. Refuse unsupported signal before copying. No saved-look bake|
|P5|Test fresh CPU delivery on individually qualified EC sequences/movie, FC H.264 and PC flat PNG/TIFF/JPEG routes|No automatic substitute. Stop on unavailable build, stale lease, unsupported layered output or device. Fix and rerun|
|P6|Outside author follows guide for one portable unary raster package, local install, diagnosis, upgrade and removal|No promise of full product parity, legacy compatibility, unattended execution, guest scripts or structured edits|
|P7|Opt into separately proved temporal, transition, offline sound or accelerated profiles|Check capability before bind. No live guest DSP. Saved reuse requires separate policy and proof|
|P8|Offer qualified tools and scoped proposals in EC or monitor gestures in FC|No ambient session. Fresh review after conflict. No implicit partial batch|
|P9|Use individually approved FC job or live audio entry and qualified formats|Withhold unsupported model, device and codec paths. No automatic fourth-host support|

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
|P0 exits|OD-17, OD-20|Name failures and require explicit native bypass. No unattended consent. Public S1 held|
|P1|OD-1, OD-4, OD-5|Replace old proof milestones, name shared destination, approve interpreter profile. Hold wire, shared changes and signed guest otherwise|
|P1 signal|OD-31|Exact by default. Permit declared opt-in return only with approval. Blocks ordinary PC integer support at P4|
|Before P2|OD-34|Agree purge boundaries, gated automation and removal audit before cross-host rollout|
|P3 reader design|OD-2, OD-25|PC separately qualified, conditional manifest change with original retained. Hold PC carrier rollout|
|P4|OD-35|Bake only checked fresh pixels with exact build. Keep unavailable and historical looks out of edits|
|P5|OD-10, OD-18|Count repeated visits before K13. Refuse missing-build delivery. Exception waits for K16 and production X6|
|P6|OD-7, OD-12, OD-19|PC browser evidence or explicit loss approval, subset promise and blocking legacy behavior. Hold public cutover|
|P7|OD-13, OD-22|Exclude external audio formats, EC native uncoupled sound pending choice|
|P8|OD-33, OD-15, OD-16, OD-23|Refuse conflicting whole edit, devices and script bridges. Retain content caps pending approval|
|P9|OD-8, OD-24, OD-26 including former OD-27|Withhold unlicensed models, expanded pools, unqualified codecs and vendor native exceptions|
|P9|OD-30, OD-32|Live sound location and generated asset formats, storage, cleanup and quotas before activation|
|Standing|OD-6, OD-14|Network stays off. No online licence checks. Offline commercial terms remain separate|

OD-5 moves ahead of P1 evidence. OD-10 moves ahead of P5 because FC.P4 requires K13.
OD-33 must be settled earlier if any earlier operation offers partial replay. No such offer here.
OD-7 refusal alone cannot grant permission to lose existing functionality. Without approval retain the hold.
## Vote sheet

Recommendation to both leads. Accept sequencing for design review only. Hold implementation and release.
No chapter vote inferred. Each row needs both votes.

|Decision|Choose|Alternative|Installed editor evidence still needed|
|---|---|---|---|
|First exit|Native P0 first|Start EC guest immediately|X7 real bypasses and uncontested recovery|
|Runtime|Signed Wasmtime interpreter in EC|Move guest into runner first|X1a trap containment, latency and peak footprint|
|Authority|Per-use check at terminal and per occurrence|Trust successful producer|Revoke after enqueue before actual submission|
|Compatibility|Split K19 and deploy refusing readers first|Single late compatibility suite|Old open Save, pruning and recovery after downgrade|
|FC delivery|Advance K11/K13, keep GPU picture off|Defer delivery and cutover|Correct decoded centre and plane after abandoned batch|
|PC default|Move Q before F with explicit approved finish|F32 only with repair|Default blur, soft alpha and unchanged stored words|
|Saved result|Fresh delivery only through P6|Early saved output exception|Changed dependency and missing-build replay|
|Public scope|Three desktop unary routes after P5 and owner decisions|Separate early EC release|Unseen author, legacy refusal, browser loss and rollback|
