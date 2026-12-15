# NET1 · The cost of no network access

> **Integrator note (Fable, 15 December 2026).** Task NET1, returned by 08:12 UTC. The cost of the standing no-network
> rule, row by row: [NET1.tsv](NET1.tsv). 46 of 600 rows need the network (37 blocked, 9 degraded). It lists options;
> the rule is the owner's and is unchanged. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task NET1 · Sol Medium, not reviewed; reading and counting only. Nothing has run.

## Cost by list and tier

Block means the defining operation in that row has no local mode. Degraded means some useful local mode
remains with any prerequisites present. Unaffected means the described behavior establishes no dependency.
External store and supply steps can affect a row even when the guest runs offline. These are counts of
described workflows. Other policy and host gaps are outside the count.

The ranked lists contain 300 targets (count). The committed case set contains 300 cases (count), with
nonconsecutive IDs. Shared IDs are distinct by list. Long tails corroborate matching rows and add no rows.
Case tasks can be narrower than the ranked product behaviors. Cases have no tier in the committed case list.

| List | Tier | Blocked count | Degraded count | Unaffected count |
|---|---|---:|---:|---:|
| After Effects targets | All | 0 | 2 | 98 |
| After Effects targets | T1 | 0 | 1 | 53 |
| After Effects targets | T2 | 0 | 1 | 28 |
| After Effects targets | T3 | 0 | 0 | 17 |
| After Effects cases | All | 2 | 3 | 95 |
| Premiere Pro targets | All | 14 | 2 | 84 |
| Premiere Pro targets | T1 | 0 | 0 | 8 |
| Premiere Pro targets | T2 | 0 | 0 | 3 |
| Premiere Pro targets | T3 | 5 | 2 | 45 |
| Premiere Pro targets | T4 | 9 | 0 | 28 |
| Premiere Pro cases | All | 11 | 0 | 89 |
| Photoshop targets | All | 4 | 2 | 94 |
| Photoshop targets | T1 | 0 | 0 | 6 |
| Photoshop targets | T2 | 0 | 1 | 3 |
| Photoshop targets | T3 | 2 | 1 | 39 |
| Photoshop targets | T4 | 2 | 0 | 46 |
| Photoshop cases | All | 6 | 0 | 94 |
| Total | All | 37 | 9 | 554 |

| Primary dependency · counts | AE targets | AE cases | PR targets | PR cases | PS targets | PS cases | Total |
|---|---:|---:|---:|---:|---:|---:|---:|
| Licence activation or account sign-in | 0 | 0 | 1 | 0 | 0 | 0 | 1 |
| Cloud inference or processing | 0 | 0 | 4 | 3 | 0 | 1 | 8 |
| Asset or stock libraries | 1 | 4 | 5 | 6 | 2 | 3 | 21 |
| Review, approval or publishing services | 1 | 0 | 3 | 0 | 0 | 0 | 4 |
| Collaboration and sync | 0 | 0 | 3 | 2 | 0 | 0 | 5 |
| Update checks and telemetry | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Render farms or remote render monitoring | 0 | 1 | 0 | 0 | 0 | 0 | 1 |
| Local-network or loopback companions | 0 | 0 | 0 | 0 | 2 | 2 | 4 |
| Fonts or model downloads | 0 | 0 | 0 | 0 | 2 | 0 | 2 |
| All dependencies | 2 | 5 | 16 | 11 | 6 | 6 | 46 |

Each row has one primary class. Sign-in can be part of a stock, review or collaboration service. TinyPNG is
cloud compression (count 1). The remaining cloud rows use inference (count 7). FxFactory cites store-side
updates alongside licensing. The reviewed behaviors establish no separate update-check or telemetry row.

Products centered on live stock search, licensed replacement, subscribed palette lookup, hosted
transcription and generation, cloud compression, remote review, project checkout, media pinning and live
local inference-server integration disappear. Already acquired files, swatches and packs stay useful.
BG Renderer MAX loses remote monitoring but retains background rendering. RenderGarden and Plainly illustrate
multi-machine or cloud rendering in the long tail, outside the counted rows.

XPR counts 24 network-first rows (14 ranked targets and 10 cases, counts). NET1 adds LucidLink, which XPR
labels service (count 2), and FxFactory's ranked external licensing behavior (count 1). FireCut's cloud edge
degrades its ranked row, while the narrower case stays local. Control surfaces and printers supply no LAN
transport evidence in these rows. D13b reserves device access separately. Local cross-app links, watched
folders, graph networks and export for web use are outside the network count.

Excluded where the source leaves the network requirement unresolved:

- T-AE-001 requires local weights. A first-run download is unverified. T-AE-028 may use cloud speech.
- AE084, AE085, AE087 and AE090 describe libraries without establishing remote supply for the counted task.
  AE094's case can use local files. Its ranked edge browses and uploads online.
- T-PR-021, T-PR-022 and T-PR-024 leave model or stock provenance open. PR100 is counted as a cloud panel.
  Evidence of an offline mode in that same panel would move its ranked row to degraded.
- T-PS-026 describes font activation without stating delivery. T-PS-016 names subscription lapse without
  activation transport or grace terms. PC001 and PC002 cases use installed weights. The ranked edges name downloads.

## Owner options

Each option stands alone. Estimates count rows gaining some of the stated workflow over the local baseline
without a dedicated handoff. The incidence table records the contributing rows. API access and full parity
are unverified.

| Option | AE targets | AE cases | PR targets | PR cases | PS targets | PS cases | Total estimate |
|---|---:|---:|---:|---:|---:|---:|---:|
| a | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| b | 2 | 4 | 9 | 7 | 5 | 4 | 31 |
| c | 2 | 4 | 14 | 10 | 4 | 4 | 38 |
| d | 2 | 4 | 15 | 11 | 6 | 6 | 44 |
| e | 0 | 0 | 1 | 0 | 2 | 2 | 5 |

### (a) Keep the rule

Count enabled 0. The user sees local modes and a refusal for unavailable services. Stale caches, expired
entitlements and missing weights can stop work. Design work is limited to local routes and readable refusals.
D13b already reserves and refuses network and local services. D38's smaller permission set suffices.

### (b) User-mediated transfer only

Estimate 31 rows gain a file handoff. The user fetches a licensed file or obtains a local tool's output and
picks it in Craft. Review gains exported notes or media if an interchange format exists. Live locks and
accounts stay outside. Stale or hostile files and licence mistakes are risks. Add clear picker-led import,
format and revision checks. D13b files and D13c model packs fit. D38 needs no additional family.

### (c) Host-brokered requests to declared, approved destinations

Estimate 38 rows gain a remote request route, conditional on service APIs. The user sees the destination,
data and relevant account or billing status. Services can retain content, track users, charge or return
stale results. Add host-owned consent, credential custody, visible transfers and result review. D13b has
the host gate and a reserved network family. Activating it expands D38's smaller set.

### (d) Separately installed companion

Estimate 44 rows gain a companion route, including local inference and daemon-managed media. The user
installs and trusts another app and chooses what it receives. The companion may have wider OS access and
independent updates and credentials. Add deliberate handoff or an approved bridge with result identity and
visible failure. D13b files cover manual exchange. A live bridge needs an active local-service or transfer
seam, expanding D38's set.

### (e) Local-network only, including loopback

Estimate 5 rows gain a route, including local inference and Kollaborate if deployed on the LAN. The user
sees which local endpoint receives data. Shared LANs can host untrusted peers and local services can forward
content externally. Add local endpoint identity and review of returns. D13b reserves local-service and
devices. Activating local-service expands D38's set. Device control is a separate decision.

## Limits and unsafe behavior

Every option still requires vendor rights, valid licences, supported formats, model admission and host
operations. Network access cannot restore a retired service, give a plugin a missing canvas extension,
authorize native foreign binaries, or provide headless grants on remote render nodes. Remote review still
needs cut identity. Shared check-in needs conflict handling and lock authority. D26's browser worker network
barrier remains part of the PhotoCraft web baseline and needs separate consideration for any host route.

Sending user pictures, audio, projects or credentials out without informed authorization is unsafe under
every option. Hidden tracking through requests, licence identifiers or updates is unsafe. Executing remote
code or letting a companion issue unreviewed editor commands is unsafe. Manual imports and service replies
can carry hostile content. A local endpoint can relay data to another destination.

## Decision for the owner

Should Craft keep plugin workflows offline, make user-mediated file handoffs easier, or support a narrowly
approved service path? Which workflows justify a new trust boundary, does same-machine access count, and
what data may leave the editor? The standing rule applies while these decisions are open.

- (a) Keep the rule and local routes.
- (b) Make manual file handoffs easier.
- (c) Consider host-brokered requests to approved destinations.
- (d) Consider a separately installed companion and explicit exchange.
- (e) Consider local endpoints only.

D11 OD6 places no dependency on the decision before P9. P0 through P7 can follow their existing exits.
P8 panels and edits can advance locally, with their remote portions outside release coverage. P9 can
qualify local model jobs. Policy-held cloud and loopback integrations remain unscheduled. These ranked
rows wait for full coverage, and each core yes case waits for its defining operation.

- After Effects targets · count 2 · AE094, AE086.
- Premiere Pro targets · count 16 · PR092, PR016, PR059, PR095, PR096, PR097, PR089, T-PR-016, T-PR-017, T-PR-019,
  T-PR-008, PR090, PR099, T-PR-020, PR091, PR100.
- Photoshop targets · count 6 · PC001, PC002, PC066, PC098, PC097, PC122.

The decision would benefit from observed artist demand, supported endpoints and exchange formats, exactly
what gets sent and retained, offline entitlement behavior and measured quality of local substitutes.
For any service route, evidence should cover stale results, revoked access, denied or misdirected transfers,
duplicate charges and companion forwarding. Test desktop and PhotoCraft web separately.

## Option incidence by row

Letters identify estimated scope. A dash means no credited step under any option.

| List | ID | Option |
|---|---|---|
| AE | AE094 | b, c, d |
| AE | AE086 | b, c, d |
| AE case | AE075 | b, c, d |
| AE case | AE086 | b, c, d |
| AE case | AE089 | b, c, d |
| AE case | AE091 | b, c, d |
| AE case | AE098 | — |
| PR | PR092 | b, c, d |
| PR | PR016 | c, d |
| PR | PR059 | — |
| PR | PR095 | b, c, d |
| PR | PR096 | b, c, d |
| PR | PR097 | d |
| PR | PR089 | b, c, d |
| PR | T-PR-016 | c, d |
| PR | T-PR-017 | c, d |
| PR | T-PR-019 | b, c, d |
| PR | T-PR-008 | b, c, d |
| PR | PR090 | b, c, d |
| PR | PR099 | c, d |
| PR | T-PR-020 | b, c, d, e |
| PR | PR091 | b, c, d |
| PR | PR100 | c, d |
| PR case | PR089 | b, c, d |
| PR case | PR090 | b, c, d |
| PR case | PR091 | b, c, d |
| PR case | PR092 | b, c, d |
| PR case | PR093 | b, c, d |
| PR case | PR095 | b, c, d |
| PR case | PR096 | b, c, d |
| PR case | PR097 | d |
| PR case | PR098 | c, d |
| PR case | PR099 | c, d |
| PR case | PR100 | c, d |
| PS | PC001 | b, c, d |
| PS | PC002 | b, c, d |
| PS | PC066 | c, d |
| PS | PC098 | b, d, e |
| PS | PC097 | b, d, e |
| PS | PC122 | b, c, d |
| PS case | PC066 | c, d |
| PS case | PC082 | c, d |
| PS case | PC097 | b, d, e |
| PS case | PC098 | b, d, e |
| PS case | PC105 | b, c, d |
| PS case | PC122 | b, c, d |
