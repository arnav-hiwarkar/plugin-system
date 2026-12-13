# LEAD · Code, chains and graphs: the P4 decision

13 December 2026 · Lead synthesis (Claude Opus 5.5 High) of C2, G1, G2, G3, Q17P, S4 and C4. Paper and public
evidence plus pinned source reads by those packages; nothing here was run. Tags follow the
[ledger](../LEDGER.md#evidence-tags).

## Decision

**There is no shared author IR.** Each way of making a plugin keeps the stored form its host already owns, and only
the evaluation the host requests is lowered to the compute `Plan` (X9, C2 §0). Three of the six ways (node editor,
native-graph template, builder canvas) edit the same native graph definition. The other three (Rust code, line
scripts and expressions, recorded macros) keep their own source and are referenced, not translated (G1). A second
model held this against the strongest counterexample found, Mosaic's linked TextureCraft fill: its gaps close with a
retained MaterialCraft worker, typed port bindings and fill by output id, inside X9 (S4, X55).

## Which way, which gate

| Way | Stored form | Evidence of use (public) | Gate | Why there |
|---|---|---|---|---|
| Rust SDK code (`raster.effect`) | Rust project, pinned package | Every host's compiled plugin share (W01, products/) | Kit, then E0–E4 | The first proof's writer path (N2) needs it; D1 |
| Value recipes (`asset.preset`) | Preset values in the host document | Photoshop presets and looks; Resolve LUT packs (CP2, AP4) | E1 | Code-free, inert; already in D1 and E1's "code-free preset" |
| Native graph assets (`asset.template` of a host graph) | Native nodes, ports, edges, bindings | Nuke gizmos 1,373 of 2,604 deduplicated listings (52.7%); Designer sample 73 of 100 graphs (G2) | MaterialCraft `material.node@1` (C4, X58) | EffectCraft is a layer compositor with no saved editable graph; its compute `Graph` is a render plan (C4) |
| Recorded macros (`asset.macro`) | Ordered typed steps with resolved answers | Photoshop: 12,639 of 23,201 listings ship an ATN (54.5%) (G2) | Before the first PhotoCraft and GridCraft cutovers (G2) | A macro targets layers and cells without a placement, so it needs exact saved links (X47, carried as tests) |
| Line scripts and expressions | Tagged text; an expression stays a host field | Blender, Obsidian and ReaTeam script indexes (G2) | Author loop in the Kit (G3); `scripts@1` later | Fast edit-reload-rerun matters before any script host; network-using scripts stay blocked (X36) |
| Visual builder | Native graph canvas plus panel and action source | No independent public count (G1, hypothesis) | After graph assets | Only the canvas part round-trips; panel layout needs its own source |

## What would change this

- **Reopen a shared format** only if Q17's runtime comparison (S4's Rust acceptance test: one source graph, two
  instances, a diamond, six outputs) shows the native route duplicating graph evaluation in a second host, or more
  than 500 lines of duplicated graph code (S4, Q17P).
- **Move graph assets into the first kit** only if EffectCraft gains a saved, editable node graph (C4).
- **Move macros earlier** if a first-proof host cutover is shown to depend on recorded steps.

## Rejection criteria for any proposed author IR

1. It cannot store topology, stable node and port keys, bindings and instance overrides without the original
   author project (G1 round-trip definition).
2. It stores already-chosen quality branches or resolved pixel lengths (C2 §0: that is `Plan`, a lowered instance).
3. It needs a second evaluator for a graph a host already evaluates (S4).

## Not verified

No author path ran. The adoption counts are listing counts with publisher concentration noted in G2; Designer's
sample was chosen to be graph-rich. Expression prevalence and the builder's share are unmeasured.
