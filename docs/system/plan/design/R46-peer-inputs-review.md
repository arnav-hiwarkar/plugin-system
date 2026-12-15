# R46 · Review of peer inputs

> **Integrator note (Fable, 15 December 2026).** Task R46, file written 08:26 UTC. Review of
> [D46](D46-peer-inputs.md): accept 5 claims, revise 7. Answered by [revision 2](D46-peer-inputs-r2.md). **Delivered,
> not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R46 · review of D46 (GAP-4) · EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f ·
PhotoCraft f488dbacd4bb · craft-libs 51a9d4eea55d · cases.tsv at design ed2af48. Opus Medium independent review;
source reading and arithmetic only. Pins confirmed by command before reading. No build, guest, editor or fixture
ran. Every number below is a count unless marked as an estimate or a fixture value.

## 1. Native source traces

D46 cites 100 line-anchored traces (count, every backticked `path:line` in order). I opened the 50 even-numbered
ones (count) with surrounding lines.

| Result | Count | Notes |
|---|---:|---|
| Exact | 48 | The cited line is the function, struct or branch the sentence describes. |
| Moved (within 10 lines) | 2 | `plugins-photocraft/crates/engine-core/src/filters.rs:475` sits 8 lines above the Smart Filter embed branch it describes (`:483`); `plugins-filmcraft/crates/project/src/effect.rs:843` names the entry, the numbered choices are at `:846`. |
| Wrong | 0 | |

Claims I checked past the cited line, all confirmed:

- EC duplicate and paste relink only parent and native track matte
  (`plugins-effectcraft/crates/engine/src/cmd/edit.rs:91` to `:97`); effect layer values stay as copied.
- The legacy guest bridge adds a consumer delta to comp time:
  `host.layer_at(lid, ctx.env.comp_time + (layer_time - ctx.time), …)`
  (`plugins-effectcraft/crates/effects/src/plugin.rs:674`).
- EC self-read is refused only for the content stage; `layer_masks` has no self check
  (`plugins-effectcraft/crates/render/src/fx_host.rs:72`, `:89`).
- EC Clear nulls matching layer values and keys in the same edit
  (`plugins-effectcraft/crates/engine/src/cmd/edit.rs:267`).
- FC Track Matte Key indexes `env.track(idx - 1)` with no self-identity check
  (`plugins-filmcraft/crates/render/src/vfx/color.rs:268`).

### Reference parameters today

| Editor | What exists, and how it is saved | Duplicate and paste now |
|---|---|---|
| EC | `Value::Layer(Option<u64>)` (`plugins-effectcraft/crates/keyframe/src/value.rs:315`), a keyable effect property holding a project-wide layer ID, plus a companion `<id>Source` enum (`plugins-effectcraft/crates/effects/src/lib.rs:945`). Read through `layer_param` (`…/effects/src/lib.rs:661`). | Layer duplicate and paste: the copy still reads the original in the same comp. Pasted into another comp, the lookup is per comp (`plugins-effectcraft/crates/render/src/fx_host.rs:71`) and fails, so for example Set Matte uses the layer's own matte (`plugins-effectcraft/crates/effects/src/channel.rs:368`). Comp duplicate remaps (`plugins-effectcraft/crates/engine/src/cmd/project_items.rs:254`). Precompose and unprecompose use `remap_layer_values` (`plugins-effectcraft/crates/engine/src/cmd/layer/timing.rs:541`). |
| FC | A choice parameter `matte` with fixed labels None and Video 1 to 4 (`plugins-filmcraft/crates/project/src/effect.rs:846`), saved as an index in the clip's effect list (`plugins-filmcraft/crates/project/src/track.rs:87`). Tracks 5 and above cannot be named. | The index is copied unchanged and resolves against whatever sequence holds the copy. Track deletion shifts it (`plugins-filmcraft/crates/engine/src/sequence_tools.rs:968`). |
| PC | Displace `mapDocument` index, `mapPath` or map layer ID (`plugins-photocraft/crates/ui-egui/src/dialogs/filter_dialog.rs:1977`). A Smart Filter embeds the captured pixels (`plugins-photocraft/crates/engine-core/src/filters.rs:483`). | Duplicate deep-copies the embedded snapshot (`plugins-photocraft/crates/doc/src/lib.rs:893`). There is no live reference, so nothing can go stale or be remapped. |

The native section of D46 is accurate. It also omits one point that matters later: EC caps nested peer
evaluation at depth 8 (`plugins-effectcraft/crates/render/src/fx_host.rs:60`), and FC caps it at `MAX_NEST_DEPTH`
(`plugins-filmcraft/crates/render/src/lib.rs:250`). Beyond the cap both return nothing or an empty canvas.

## 2. Twelve sequences

Each sequence is judged only against what D46 states.

| # | Sequence | Steps under D46 | Result |
|---:|---|---|---|
| 1 | A reads B, B reads A through a precomp or nested sequence | Natively, EC lookup is per comp and FC tracks are per sequence. A return path therefore needs a nest cycle, which both editors already refuse (`plugins-filmcraft/crates/project/src/lib.rs:383`). D46 allows boundary edges addressed by "full instance path" (§ One saved binding), so C inside precomp Y can bind X/A. The expanded-graph check then rejects A → P(Y) → C → A, and the refusal names the chain. | Defined and right for the cycle. But see #7: a binding saved on a placement inside a reused comp is addressed by one absolute instance path, so the semantics for the comp's other instances are undefined. |
| 2a | B below or above A | Stage reads come before placement or composite, so stack order does not matter. This matches native EC. | Defined and right |
| 2b | B hidden or soloed elsewhere | D46 never mentions visibility, solo or shy. Native EC renders a hidden peer (no visibility test at `plugins-effectcraft/crates/render/src/fx_host.rs:70`), and FC bypasses track enable. "Activation" appears only in the FC track-isolation digest. | Undefined |
| 2c | B locked | Lock gates editing only, and D46 is silent. Native behaviour has no effect. | Undefined (harmless) |
| 3 | Peer deleted, then undo | The deletion leaves a saved broken edge, a required port refuses output, and undo restores the exact target. D46's patch list must replace the native nulling at `plugins-effectcraft/crates/engine/src/cmd/edit.rs:267`, but it lists edit.rs only for remap. | Defined and right. Surprising for users: deleting a hidden matte now blocks export, where native code falls back. |
| 4 | Duplicate A only | B is outside the copied set but present in the same comp. The edge "may survive only when the destination explicitly retains that exact external occurrence". Nothing says whether a same-comp duplicate counts as "explicit". The copy is a new placement, so "Copy … checks destination authority before activation" applies, and per-binding approval covers "this entry, placement". | Undefined on retention. Surprising: a consent prompt on Ctrl-D. |
| 5 | Duplicate both | The internal edge follows the copy, so A′ reads B′. This fixes the native EC bug. | Defined and right |
| 6 | Copy both to another document | Internal edges remap. A tracker record owned outside the copied set becomes a boundary edge, and cross-document live reads are excluded, so the port stays unresolved and blocked. | Defined and right |
| 7 | Nest A without B | The edge crosses into the child scope. D46 says to "refuse the edit with a rebind action or offer an explicit copy with unresolved ports". If it is kept by instance path, the child comp definition holds an edge to one outer instance. | Defined and surprising: precompose is refused or produces blocked output. The kept-edge variant is undefined when the child is placed twice. |
| 8 | Peer has its own plugin effects, port asks "after effects" | The expanded stage graph includes the peer's guest effects. A missing, unapproved or denied peer effect refuses output. A.content ← B.content ← A.source is accepted correctly because the stages differ. | Defined and right |
| 9 | Peer at another frame rate and size | Time maps through the comp instant into the peer's own timing. A held picture frame is called "legitimate" only for records ("A forward lookup … may legitimately see a held sample"). A picture port declared `exact` on a 24 fps peer in a 30 fps comp (fixture values) is unresolved at 4 of 5 comp frames (count) unless a hold counts as exact. For size, the port declares a "space/grid" but no fit mode (centre, stretch, tile), which native Displace and Set Matte expose. | Defined for time but surprising for exact pictures. Undefined fit. |
| 10 | Tracker read during a retrack | Outside the affected support the read uses committed chunks; inside it reports Computing; the head commits atomically. "Inside" is not defined: by request instant or by consumed support (see §5). | Defined, with one hole |
| 11 | Tracker plugin uninstalled, record remains | D46 covers owner deletion and a "producer/schema change", not an absent producer package. A cross-package reader needs a "host registered and published" schema, and nothing says whether that registration survives uninstall. Nothing says whether committed chunks stay servable without the pinned producer. | Undefined |
| 12 | Reader exported while its record is Computing | "block adoption/final". D46 does not say whether export waits for the job, refuses at once, or exports other frames. | Defined (blocked) but surprising: wait versus fail is unstated |

Totals (count): 6 defined and right, 4 defined and surprising (3, 7, 9, 12), 4 undefined (2b, 2c, 4, 11).
Sequence 10 has a hole. Sequences 2 and 9 carry both outcomes in their sub-parts.

## 3. Cost: 100 layers, 30 readers of one tracker, chained

Setup: layers L1 to L30 each carry effect Ei. Ei reads tracker record T and reads L(i−1) at the "after effects"
stage. There are 70 other ordinary layers (count).

| Quantity per frame, by D46 and D40 rules | Count |
|---|---:|
| Guest effect evaluations with snapshot memoization (D40 "memoize within the immutable snapshot") | 30 |
| Same, if a peer lease is a separate demand (D46 grid/region in the digest) and the peer's composite demand differs | up to 59 (30 + 29) |
| Record projections (one per reader, each into its own grid; tracker solve not rerun) | 30 |
| Cache entries: 30 results + 29 peer leases + 30 record projections | 89 |
| Receipt items if digests list "transitive upstream dependency receipts" instead of folding parent D | 435 (sum 1..29) |
| Readers invalidated by one edit to L1, or Computing during a retrack of T | 30 |
| Native EC depth reached by E30's chain | 29, against a cap of 8 |

The chain is 29 deep (count). At the pins EC returns `None` past depth 8 (`fx_host.rs:72`), so E10 to E30
would receive nothing. D46 replaces the depth guard with a bind-time graph check and never says what an acyclic
but deep chain does. It names no depth bound, no charge per depth, and no refusal text.

**Unrequested work: yes.** D46's cost table assumes "source and peer already evaluated", which is false for
a hidden matte layer, the most common matte idiom. Nothing in the port declares a demand bound: no rule
evaluates the peer at the reader's preview scale or only over the reader's region. A stretch-to-fit read of a
hidden 8K precomp (fixture) evaluates the whole stack at full size. "Admission meters … ancestor work, before
lending" charges the work but does not bound it. The section needs the cold-peer row it currently excludes.

## 4. Permissions

The six families are R document read, P propose, E edit, M media read, F files and C clipboard. Slot inputs
need no grant (R13e §2). D38's `inspect` example prints "access none beyond its own input". R13e asks for "a
declared peer-layer port in the 'No grant' row".

D46 does neither. It adds two grant kinds that fit none of the six families:

1. A per-activation and per-rebind approval scoped to "entry, placement, chosen occurrences, stages/planes,
   time reach and purpose", with "renewed consent" when an isolated FC track gains a contributor.
2. A "bound reader grant" for any cross-placement record, even within one package.

**What the user sees:** an install approval. Then a picker choice, then a consent sheet for the same choice.
Then another sheet on duplicate (sequence 4) and on paste. Then a mid-session prompt, which blocks render, when
anyone adds a clip to the matte track.

The user's pick in the editor's own picker is the consent. It names one occurrence that the editor resolves.
The guest cannot enumerate ("Directory enumeration … outside this initial offer"). A peer picture read is
therefore a slot input with no grant. A record read from another placement is the only case that crosses a
trust line, and it maps to R narrowed to one record.

**Verdict:** D46 disagrees with the six-family model. It should state the mapping above and drop the extra
consent kinds.

## 5. Validity

When a peer changes, D46's peer-picture row refuses reader results whose digest folds the changed stage. A mask
edit refuses Masked and Content results but not Source results. A motion edit refuses only "placed" reads.
Rebind, delete and same-ID relink refuse everything. These follow D40 rules 2, 4 and 7: actual inputs only,
parents folded, live checks separate. Revocation is a live refusal even on a hit, which matches D40 rule 5.

**Stale accept found (record bracket at the edge of the affected span).** D46 says: "Readers outside the
affected support can use committed valid chunks. Inside it report Computing." Interpolation order is
"part of the registered schema". Example (fixture values):

1. A retrack stages frames 40–60 after an occluder mask edit.
2. A reader asks for instant 38.5 with cubic interpolation, consuming chunks 37–40.
3. The instant is outside the span, so the reader is served. Chunk 40 is still in the committed head, its
   payload digest is unchanged, and the head is the pinned one.
4. Chunk 40's inputs are already known stale.

D46 places "Recheck old chunks against current inputs before serving them again" after commit or cancel, not
during Computing. The same applies to a forward hold that reaches into the span. D40 refuses this case only if
every consumed support receipt is checked for eligibility at lookup (rule 4, "independently valid parents").
D46 must say that Computing is decided per consumed chunk, not per request instant.

No other stale accept was found. The peer-picture digest covers stage, time map, grid, contributors and
transitive receipts.

## 6. Row recount

I filtered XAE, XPR and XPS (200 rows each, count). I kept status `gap` and `routed-native-change`, assigned rows
by the GAP1 "Recount rules" (first needs token for EC and FC, first match down the PC table) and checked case IDs
against the 300 IDs in cases.tsv.

| Package | EC | FC | PC | Total | Matches D46 |
|---|---:|---:|---:|---:|---|
| Peer (EC mattes/backdrop/endpoint-pair, FC peers, PC rank 3) | 17 | 9 | 6 | 32 | yes |
| Combined (FC placement/handles, PC asset) | 0 | 17 | 2 | 19 | yes |
| Analysis (EC tracking-data, FC analysis) | 8 | 17 | 0 | 25 | yes |

All 76 assigned rows (count) were rechecked, and every case-block ID is in cases.tsv. Membership is right.

"Addressed" is a different claim. I recounted all 32 peer rows (at least the 30 asked for) with this rule: a row
counts only if its first needs token is satisfied by the peer binding D46 specifies plus the native work D46
itself proposes. A row needing unnamed algorithms, U6 or Smart Contents replacement does not count.

| Class | Count | Rows |
|---|---:|---|
| Addressed by D46 plus its EC staged reader | 10 | AE029, T-AE-009, T-AE-015, AE031 (both blocks), T-AE-090, T-AE-094, T-AE-102, case AE004, PC114 |
| Conditional on U5 endpoint stacks | 5 | AE001 (both), AE085 (both), AE003 |
| Conditional on the FC cut slot | 6 | PR034, PR063, PR065 (both blocks each) |
| Not addressed (U6 backdrop) | 3 | T-AE-089, AE010, AE068 |
| Not addressed (own algorithm or profile) | 2 | PR049, PR057 |
| Not addressed and not mentioned | 1 | PR072 (gesture reference grade, first native need panels) |
| Not addressed (Smart Contents replacement or batch) | 5 | T-PS-019, T-PS-022, PC101 (both), T-PS-023 |

Defensible ceiling: 21 peer rows (count; 10 + 5 + 6), against D46's "up to 32". The analysis headline has the
same issue. At least 7 FC rows (count: PR042, PR044, PR045, PR056, PR060, PR032, T-PR-007) first need their own
algorithm, and the record table only lets other readers share the result. D46 states this caveat, but its
headline column does not.

## 7. Simplicity: "use that other layer as a matte"

What D46 requires an author to declare for this one read: port name, payload, stage, clock basis, space/grid,
requiredness. Edge and sampling policy are added "when applicable", and D46 gives no default for any field.
That is 6 author-facing concepts (count), or 8 for a temporal peer.

The user faces 6 more (count): binding, occurrence address, consent sheet, broken edge, refusal chain and
Computing. Total: 12. D38 merged the same need into one concept, "an input bound by a reference", with
stage on the port (D38 merge 10, A21).

It can be an ordinary input with one extra word:

```rust
#[input(peer)] matte: Option<Image<LinearRgba>>,
```

Defaults: stage Content, the requesting instant, resampled into this placement's own grid with centre fit,
optional (`None` = deliberately unbound). Override only by adding `stage = Source` or `fit = Stretch`. The
author writes 1 line and 1 new word (count). Graph checks, remap, digest and refusal stay host-side and add no
author concepts.

## 8. Verdicts

| Section | Verdict | Exact change |
|---|---|---|
| Native behavior | Accept | Add the EC depth cap 8 and the FC nest cap as current behaviour. |
| One saved binding | Revise | Address = sibling native ID plus stop, relative to the placement's own comp or sequence definition. Use an instance path only for an explicit cross-scope binding, and refuse it in a comp placed more than once. State the hidden, solo and shy rule: the peer is read regardless of its visibility. State whether same-scope duplicate retains an external edge (it should). Give defaults for every port field. |
| AE003 and PR063 table | Accept | |
| Combined placement and multicam | Accept | |
| Shared analysis | Revise | Uninstalled producer: committed chunks stay readable under their pin, or refuse with a named cause. Say which. Export while Computing: wait under a stated limit, then refuse. |
| Native key update | Accept | |
| `track.at` by construction | Accept | |
| Validity and authority | Revise | Computing per consumed support receipt (the §5 stale accept). Map peer reads to slot input (no grant) and cross-placement records to R. Remove per-binding consent and renewed consent. |
| Cost at UHD | Revise | Add a cold or hidden peer row. Bound peer demand to the reader's scale and region. State the chain depth limit and its refusal. |
| Reach by row | Revise | Peer ceiling 21 (count). Name PR072. Show the analysis rows that need their own algorithm separately. |
| Fixtures | Revise | Add: hidden peer at preview scale; 30-deep chain; cubic bracket at span edge; uninstalled producer; same-comp duplicate. |
| Exact amendments | Revise | Carry the changes above into the D04 §1 and D22 texts. D06 and D07 texts can stand. |

**Three required changes**

1. **Scope-relative addresses with defaults.** Save a peer binding relative to its own comp or sequence
   definition, not by full instance path. Define reused-precomp, hidden, solo and duplicate behaviour. Make the
   author form `#[input(peer)]` with stated defaults.
2. **Permissions inside the six families.** A user-picked peer picture is a slot input with no grant. A
   cross-placement record read is R scoped to one record. Delete the per-binding and renewed consent kinds.
3. **Support-level validity and charged demand.** Decide Computing and staleness by every consumed chunk
   (bracket and hold included). Charge and bound cold peer evaluation by the reader's scale and region, with a
   stated depth limit. Restate the peer headline as 21 conditional rows (count).
