# H2 · Citation check for W05 and C1

No sample exceeds the 10% missing threshold: W05 has 0 of 25 missing, and C1 has 1 of 22 missing (4.5%).

Row-level verdicts are in `H2-citations.tsv` next to this file.

## Method

- Each ref was read at its pinned revision with `git --no-lazy-fetch -C <repo> show <rev>:<path>`, lines L-3 to L+3.
- **match**: the symbol appears within ±3 lines of the cited line.
- **drift**: the symbol is elsewhere in the file but not in that window.
- **missing**: the symbol is absent from the file, or the file is absent at the pin.
- The symbol test is a presence check. It does not prove that the cited line says what the prose claims. As a
  second signal, I also checked whether the matched line has a definition or call-site shape. All 25 W05 matches and
  17 of the 20 C1 matches do. The three exceptions are the `revision` field in EffectCraft `lib.rs:109`, the
  `revision` field in FilmCraft `lib.rs:589`, and the `project_instance` field in FilmCraft `lib.rs:587`. Those are
  field declarations, not fn-shaped lines.

## Counts per report

| Report | Pin | Checked | Match | Drift | Missing |
|---|---|---|---|---|---|
| W05-effectcraft-seams.tsv | plugins-effectcraft `c365cc90aa69` | 25 of 196 refs (every 8th, starting at ref 1) | 25 | 0 | 0 (0%) |
| C1-ui-journey.md | EC `c365cc90aa69` and FC `05825bc05f5a` | 22 of 22 refs that name a symbol | 20 | 1 | 1 (4.5%) |

For C1, five further EC/FC citations give only a line and no symbol, so they were not checked. They are
`dock_ui.rs:432,498`, `menus.rs:402` (FC), `app/keys.rs:11-34` (FC), `panels.rs:268-269` (EC) and `dock.rs:14` (EC).

## The two non-match C1 rows

1. **Missing:** `plugins-effectcraft` `crates/ui-egui/src/dock.rs:59`, cited in `adapter.md:1170` and in C1 G2 as the
   EC `PanelKind::Plugin` precedent. The symbol is absent. Line 59 is blank, and the enum closes at line 58.
2. **Drift:** `plugins-filmcraft` `crates/ui-egui/src/dock.rs:269`. The cited line holds the `continue` that C1 J7 names,
   which is inside `into_set`. The `into_set` header is at line 265, 4 lines above the ±3 window. The claim is
   right, but the anchor is loose.

## X35 verdict: not supported. `PanelKind::Plugin` does not exist at the pin

- `git --no-lazy-fetch -C plugins-effectcraft grep -n 'PanelKind::Plugin' c365cc90aa69` returns no hits. The exit code is 1.
- `grep -n 'PlaceId'` at the same pin also returns no hits. The exit code is 1.
- `dock.rs` at the pin contains no `Plugin` token at all.
- The `PanelKind` enum is at `crates/ui-egui/src/dock.rs:17-58`. Its last variant is `ScriptPanel(u32)` at line 45,
  and line 59 is blank.
- `adapter.md:1169-1170` (item 7 of §4.2) says EC's `PanelKind::Plugin` "already does" this, citing `dock.rs:59`.
  That is false at `c365cc90aa69`. The adapter estimate treats this as existing work, so `Plugin(PlaceId)` must be
  counted as new work in every app. C1 G2 and §8 already say this. The only correction needed here is the line
  reference, which should be 58, not 59, if it is kept at all.

## Scope limits

- Only EC and FC were checked. DC, WC and the egui fork were out of scope.
- C1 public-source rows (§5 and §8) and `paper` citations to `docs/system` were not checked.
- The W05 sample is every 8th ref, so it is not random. Symbols such as `session`, `find` and `show` are generic,
  so their presence test is weaker than for `PanelKind`-style names.
