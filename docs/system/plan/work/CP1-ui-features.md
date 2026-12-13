# CP1 · Plugins that extend the app: nine UI features across 22 hosts

Worker CP1, 13 December 2026 (13:52–14:30 UTC). Design research only. No code was built, no app was launched
and no test was run. Only this file and `CP1-ui-features.tsv` (44 rows) were written. Scratch census scripts and
outputs are in `~/.cache/cp1-1213/`.

## 0. Decision

**Decide Rule K (X43) now, before the first kit, and adopt it with three host-owned text routes.**

1. **Rule K.** A plugin gets no key, text or IME event. It cannot ask for focus, and it owns no chord. Every widget in a
   plugin surface is the host's own component, and it routes input the way the app's own widgets do.
2. **Text without a plugin text field.** Typed text reaches a plugin only through three routes that the host owns:
   - (a) a **host filter field** over a host list source, so the query never enters the guest (`missing:ui.filter`);
   - (b) a **bound property row** (`ui.bound`), a host field bound to document data, so the plugin is not involved;
   - (c) a **command text question** (`command@1` core question **text**), a host prompt that commits once.
3. **Deferred until `undo_chord_during_plugin_field_preedit` (C3 §3.3) passes in every host:** `ui.text_field`,
   `ui.search`, `ui.text_area`, `ui.text_editor`, `ui.code_editor`, free text in `ui.combo`, `Tool::key`, and canvas
   `Key` and `Text` events.

**Why it cannot wait.** The decision-changing observation holds. Two features in scope need typed text to be
useful, and the paper routes both through the guest today:

- A searchable inspector or finder. The chapter's own worked example, ui.md §14.2 (ui.md:1915-1985), calls
  `ui.search(&mut self.query)` and builds the query in the guest. Under ui.md:522 every 150 ms pause in typing is a
  turn that carries the text.
- Localised text entry, for example a Japanese title for a plugin-owned value. This needs IME, so it needs either
  a plugin field or a host route.

If the first kit ships without a decision, it ships `ui.search` and `text_field`. The code we already have shows
what that does:

- The archived kit field sent the text on every egui `changed()`, which includes preedit
  (archive 68bd8c3e27f5 `crates/plugin-ui/src/controls.rs:123-138`).
- `ui.focus()` called `request_focus()` with no check for an active composition (`controls.rs:156-165`,
  `crates/plugin-sdk/src/ui.rs:545`).
- EffectCraft's ScriptUI field, which RULES 1 purges, does the same through `onChanging`
  (`plugins-effectcraft@c365cc90aa69 crates/ui-egui/src/panels/scriptui_view.rs:151-174`).

All three are `source`. With routes (a) to (c), all nine features are useful on day one with no guest text events
(§3). Route (a) also costs fewer turns than `ui.search`: 0 guest turns while typing. `hypothesis` until built.

**Four further findings change the plan:**

1. **The kit pin has no UI crate.** `plugins-craft-extensions@7c9c70be34e1` has only `crates/ext-core` and
   `crates/ext-store` (`git ls-tree`, Cargo.toml `members = ["crates/*"]`). `craft-plugin-ui` exists only at
   archive 68bd8c3e27f5, as the lead's 14:20 correction confirms. So every kit-side row in the TSV is `paper` or
   history. Nothing "provides retained panels, forms and overlays" at the pin.
2. **"All 22 hosts" means three UI stacks and one missing checkout.** All 21 checkouts are eframe/egui apps.
   18 link Craft UI (`craft-ui`, `craft-keymap`, `craft-i18n`, `craft-ui-shell`) at 15 distinct craft-libs revisions.
   SolidCraft, MailCraft and NoteCraft link `accesskit` without `craft-ui`, and LoopCraft has no checkout (§2).
   A fix that lands in craft-libs (C3 W4, W5) therefore reaches at most 18 hosts, after 15 separate bumps. The
   smallest contract that holds in all 22 has to be written against egui plus a host adapter, not the Craft UI runtime.
3. **No host carries any of the nine features for a plugin today.** Each host has partial seams. The hard blockers
   are traced in four hosts: every one drops or rewrites unknown panel keys (X34), the shared toast has a
   `Decision` kind, and EffectCraft's toast has one unattributed slot.
4. **A paper claim is contradicted.** kinds.md:1671 says `asset.theme` is hosted in "All 22". Only 7 of 21 checkouts
   link `craft-theme-store`, the user theme library: FC, WC, PC, VC, LC, DK and PD.

## 1. Evidence tags and pins

| Tag | Meaning |
|---|---|
| `paper` | Read in `docs/system` at plugins-home `2623c7e`, cited as file:line |
| `source` | Read with `git --no-lazy-fetch show <rev>:<path>` or `git grep` at the stated revision |
| `public` | First-party public page fetched on 2026-12-13. Full or excerpt as stated in §6 |
| `census` | Presence of a dependency name in `Cargo.lock`, or a pattern count. This proves a seam exists, not that it works |
| `hypothesis` | Proposal or inference, not run |

| Short | Repo | Revision | UI stack (Cargo.lock) |
|---|---|---|---|
| EC | plugins-effectcraft | `c365cc90aa69` (pin) | egui, craft-ui @ craft-libs `842aedc3b7fd` |
| FC | plugins-filmcraft | `05825bc05f5a` (pin) | egui, craft-ui @ `51ae85bca957` |
| DC | plugins-designcraft | `3352c3c78dcb` (pin) | egui, craft-ui @ `586aec6c0f36` |
| WC | wordcraft | `286aa1442625` (pin, read-only) | egui, craft-ui @ `823197fcff9e` |
| Kit | plugins-craft-extensions | `7c9c70be34e1` (pin) | ext-core, ext-store only |
| Kit history | plugins-craft-extensions | archive `68bd8c3e27f5` | 11 crates incl. `plugin-ui`, `plugin-sdk` |
| CL | craft-libs, read from `plugins-craft-libs` | `823197fcff9e` (WC's) | `ui-contract` runtime, `keymap`, `i18n`, `theme`, `theme-store` |
| Others | `~/Projects/artCraft/work/main/<app>` HEAD | see §2 | read once at HEAD |

## 2. Host census

Read from each root `Cargo.lock` and `git grep` at the revision shown. `census` tags apply throughout. "AppCatalog"
counts the non-test calls to `AppCatalog::new`, the Craft UI command catalogue that takes rows with a generation.

| Host | Revision | craft-libs | craft-ui | keymap | i18n | theme-store | AppCatalog |
|---|---|---|---|---|---|---|---|
| EC | c365cc90aa69 | 842aedc3b7fd | ✓ | ✓ | ✓ | — | 0 (own palette) |
| FC | 05825bc05f5a | 51ae85bca957 | ✓ | ✓ | ✓ | ✓ | 1 |
| DC | 3352c3c78dcb | 586aec6c0f36 | ✓ | ✓ | ✓ | — | 2 |
| WC | 286aa1442625 | 823197fcff9e | ✓ | ✓ | ✓ | ✓ | 1 |
| PC | f58d30c04719 | 796cefcc240b | ✓ | ✓ | ✓ | ✓ | 2 |
| VC | 99fd2e891906 | 2fc8cf16f453 | ✓ | ✓ | ✓ | ✓ | 2 |
| FG | ae8b19181dc8 | 6086036ba1ad | ✓ | ✓ | ✓ | — | 0 |
| AC | 3466648aa806 | 75cec4842c5d | ✓ | ✓ | ✓ | — | 0 |
| LC | 178a2549a0ab | cbb530cb7ab9 | ✓ | ✓ | ✓ | ✓ | 0 |
| MC | 98c6be8ff8aa | 038a272f9c08 | ✓ | ✓ | ✓ | — | 1 |
| TC | 9c352ba017d4 | 6086036ba1ad | ✓ | ✓ | ✓ | — | 0 |
| SC | ccb07e4539fa | 33da5638d006 | ✓ | ✓ | ✓ | — | 1 |
| GC | 607466faeaf4 | 842aedc3b7fd | ✓ | ✓ | ✓ | — | 0 |
| DK | 720c81d951b5 | c7f3ca30aba6 | ✓ | ✓ | ✓ | ✓ | 1 |
| PD | 80acbd07015b | 9888a585552d | ✓ | ✓ | ✓ | ✓ | 1 |
| CC | 8273ef22d617 | 85856141f162 | ✓ | ✓ | ✓ | — | 0 |
| ST | 8d34572e4c9f | 351401b89f3a | ✓ | ✓ | ✓ | — | 1 |
| CA | bdcc20430428 | 763a806e44bc | ✓ | ✓ | ✓ | — | 0 |
| SO | b4163fc513c9 | none | — | — | — (own `ui-text`) | — | 0 |
| MA | 2d634e46f897 | none | — | — | — (own `i18n`) | — | 0 |
| NC | 544156880190 | 3 revisions, i18n, gpu and print only | — | — | ✓ | — | 0 |
| LP | no checkout | — | — | — | — | — | untraced |

Every lock in the 21 checkouts has `accesskit`.

## 3. The nine features

Each subsection gives:

- what the chapters promise (`paper`);
- which hosts can carry the feature today;
- where it fails;
- the smallest contract that holds in all 22 hosts;
- the one host test whose failure would prove that contract wrong.

The TSV rows give the seams.

### 3.1 Panels and docking

- **Promise.** `ui.panel@1` is in all 22 hosts at L2 (kinds.md:1279-1290). The slot keeps the tab, title, close,
  float, layout, header menu and a placeholder when the plugin is missing (ui.md:1004). Saved places decode
  independently of the provider and register an inert spec before reconciliation (ui.md:1104). A missing package or
  an entry that is off gives an inert placeholder in the saved place (ui.md:1150).
- **Today.** Every checkout has a dock or pane seam. None has a plugin place key. EC's only dynamic panel is
  `ScriptPanel(u32)`, a per-run id (`dock.rs:45`). `PanelKind::Plugin` is absent (X35, H2).
- **Fails.** On load EC closes the panel (`scriptui_view.rs:780-788`), FC skips the whole workspace
  (`dock.rs:265-269`), DC drops the key and renders Info for any unknown id (`panel_docking.rs:97`,
  `dock.rs:134`), and WC drops it (`panes/state.rs:33,129`). This is X34, confirmed at the pins.
- **Smallest contract.**
  - The place key is the string `plugin:<package>/<entry>#<n>` (C1 P2). It goes in the host's own layout type and
    round-trips even when the plugin is unknown.
  - The host paints an inert placeholder with no guest call. Locate, Details and Remove come from the Plugins window.
  - Enable never mounts a panel by itself. The first mount needs admitted demand: the user reveals the tab.
  - The kit's painter draws the retained tree with plain egui, so SO, MA and NC need no Craft UI.
  - Host work is about 3 functions: decode the key, encode it, and paint the placeholder.
- **Falsifying test:** `disabled_plugin_place_restores_as_placeholder`. Save a layout naming
  `plugin:com.x/levels#1`, disable the plugin, then load, save and load again. Assert the same dock path, tab order and
  key bytes, a host placeholder, 0 mounts and 0 turns. It fails today in EC, FC, DC and WC.

### 3.2 Menus and the command palette

- **Promise.** `command@1` is in all 22 hosts: menus, toolbar, palette, context menus, shortcuts and quick actions
  (kinds.md:1210-1262).
  - A static menu costs no call.
  - A pick rechecks identity, predicate, grant and target, and never redirects by index.
  - The real input origin is kept (ui.md:603-630).
- **Today.** Ten hosts build the Craft UI `AppCatalog` (§2). It takes a `generation` and refuses duplicate ids
  (CL `commands/mod.rs:88`). `FireSource` keeps the origin: Key, Menu, Palette, Pointer, Automation, Access or Keytip
  (`commands/mod.rs:263-279`). EC's Quick Apply builds its rows from static menus and `command_specs()`
  (`dialogs.rs:846-876`), with no generation, so a plugin row needs a new feed.
- **Fails.** Nothing here contradicts the promise outright. What is missing is a retire path. No traced host drops
  an open palette row or menu when its provider is disabled.
- **Smallest contract.**
  - The host merges plugin commands into its own list as `plugin:<pkg>/<cmd>` rows, showing the provider's name.
    It bumps a generation when the set changes.
  - A pick resolves the row again by id and generation before dispatch, and keeps its origin. Automation never counts
    as a human gesture.
  - Context items use host-evaluated `when` data.
- **Falsifying test:** `palette_row_of_disabled_plugin_dispatches_nothing`. Open the palette, disable the plugin,
  pick the row that is still showing. Assert no dispatch, no undo step and no turn.

### 3.3 Shortcuts (Rule K, X43)

- **Promise.**
  - A default chord is manifest data, and a suggestion binds only after the user assigns it (ui.md:628).
  - Plugin suggestions never override system or host chords. Conflicts show both providers (ui.md A16, :1712).
  - A panel's command scope is released on blur (ui.md:628).
  - `Tool::key` gets unclaimed keys (ui.md §5.4).
- **Today.**
  - `craft-keymap` is in 18 hosts, with `conflicts` (CL `keymap.rs:708`).
  - Under Rule K a focused plugin button takes no chord in the Craft UI router (C3 W1).
  - In DC, a focused plugin button also leaves every chord to the host, because `keys_taken` covers only text fields
    and modals (C3 K1). EC's `handle_shortcuts` (`menus/shortcuts.rs:207-245`) has the same `text_edit_focused`
    gate.
- **Fails.**
  - DC has no panel scope at all: `Active { panel: None }` (C3 K1).
  - SO, MA, NC and LP have no `craft-keymap`.
  - A plugin text field breaks IME under undo in DC and WC (C3 §3). That is the reason for Rule K.
- **Smallest contract.**
  - Kit 1 has no plugin chords and no panel scopes. A plugin command is reachable from the menu and the palette in
    every host.
  - A manifest suggestion appears in the keymap editor as unassigned, in hosts that have one.
  - Panel scopes and `Tool::key` wait for a scope seam in each host.
- **Falsifying test:** `host_chords_unchanged_by_plugin_focus`. Fire every keymap chord once with focus on a plugin
  button and once with focus on a host button. Assert the same command and 0 guest turns. One difference proves that
  Rule K's "the app's own routing" is not true in that host.

### 3.4 On-canvas tools and overlays

- **Promise.** `ui.overlay@1` is passive: no hits, capture or keys. Its tooltip regions are hit-tested by the host
  (ui.md:908). Bands are ordered (ui.md:887-893). `tool.pointer@1` is in 20 hosts, not LP or CA (kinds.md:2052).
  `ui.overlay` is in 21 hosts, not LP.
- **Today.**
  - FC has a clean band at `monitor.rs:363-368` (C3 F1-F4).
  - DC's canvas IME and key focus are host-owned (C3 K3).
  - EC's only plugin drawing is ScriptUI `paint_draw` inside a panel (`scriptui_view.rs:279-308`).
  - No host has a plugin overlay band or a plugin tool slot.
- **Fails.** In egui a higher layer can obscure a Foreground modal (X33, P1). So a `marks.tooltip` or HUD drawn in
  the wrong order can cover the consent sheet.
- **Smallest contract.**
  - The overlay paints through a host painter only. It registers no egui widget and no Tooltip or Debug order. It is
    gated by the host's mode flags.
  - Tools in kit 1 take pointer input only, with Escape and the §5.7 cancels done by the host.
  - "All 22" cannot hold: LP has no canvas, and CA has no tool palette. The offer says "Not hosted here".
- **Falsifying test:** `program_overlay_is_passive_and_aligned` (C3 §4). A transform-handle drag with the overlay
  mounted equals the same drag without it. Overlay pointer events are 0, and the marks align under anamorphic zoom.

### 3.5 Inspectors

- **Promise.**
  - `ui.inspector@1` is in all 22 hosts, shown when the selection matches (kinds.md:1292-1303).
  - Bound rows never call the plugin.
  - Extension points such as `ec.effect_controls.after_effect@1` (ui.md:1110) are composed by the host. A failed
    section never takes down the panel.
- **Today.** Every traced host has a properties area: EC effect controls, FC EffectControls, DC properties and the WC
  inspector pane (C1 J3). No host publishes an extension point.
- **Fails.**
  - Search: the paper sends the query into the guest (§0).
  - Replacement: DC's `_ =>` arm is Info (C1 G5).
- **Smallest contract.**
  - A section holds labels, values, buttons and bound rows (`ui.bound`).
  - Filtering is a host field over a host source (`missing:ui.filter`), and the query never reaches the guest.
  - Text properties are edited through bound rows. The IME there is the host's own and is already shipped in every
    app.
  - Replacement waits for X34 and C1 P7.
- **Falsifying test:** `host_filter_query_never_reaches_guest`. Type the preedit "にほ" and commit "日本" in a
  plugin section's filter. Assert 0 guest turns, no `ViewTurn` containing the query, and the matching rows shown.

### 3.6 Themes

- **Promise.**
  - Views use `Ink` tokens. A theme switch costs zero plugin calls (ui.md:850-857, A15 at :1711).
  - `asset.theme` is "UI colour tokens within host contrast limits", in all 22 hosts (kinds.md:1671).
  - Only the host draws consent and trusted UI (ui.md:1593).
- **Today.**
  - 7 hosts have a user theme library (§2).
  - CL repairs derived pairs to the minimum contrast (`theme/src/derive.rs:636-674`, `contrast.rs:8-17`).
  - EC has its own `Tokens` with `contrast_ratio` (`theme.rs:121`).
  - Whether trusted sheets read the active theme was not traced (`hypothesis`: they do, because they use the shared
    modal and its tokens).
- **Fails.** A repaired theme can still make Cancel and Turn on look alike, or match the accent to the warning colour.
  The contrast floor alone does not keep the consent surface readable. kinds.md:1671 overstates where themes are
  hosted.
- **Smallest contract.**
  - Plugins ship no UI theme in kit 1. Plugin views inherit the host theme through `Ink`.
  - Later, `asset.theme` binds only where a theme library exists.
  - Every trusted surface in ui.md:1593 renders with the host's built-in theme for the current mode and contrast,
    never with a package theme.
- **Falsifying test:** `consent_sheet_ignores_package_theme`. Select a package theme whose text equals its
  background. Assert that every colour in the consent sheet equals the colour under the built-in theme of the same
  mode and contrast.

### 3.7 Status and notifications

- **Promise.**
  - `ui.status@1` is in 21 hosts, within 320 lp (ui.md:1012, kinds.md:1340-1350).
  - `cx.report` gives an attributed toast (ui.md:600).
  - Public surfaces draw no plugin toast (ui.md §6.3).
- **Today.**
  - EC has one toast slot (`frame.rs:224-230`), drawn unattributed and unwrapped (`:688-760`, `layout_no_wrap` at
    :718). Script tasks already post into it (`:773`).
  - FC posts through Craft UI `toast::post` (`graphics_notice.rs:9-112`).
  - Craft UI has `ToastKind::Decision`, which draws button actions (`toast.rs:68-75`), and keeps at most 3 cards per
    window (`toast.rs:23`). Toasts rank below popups and modals (`overlay.rs:58-62`).
  - WC has one announcement slot (`announce.rs:24-27`).
  - No status slot was found in the four traced hosts. DC has a single status line (`app/files.rs:634-635`).
- **Fails.**
  - A plugin card can push host cards past the cap.
  - A `Decision` card can look like a consent prompt.
  - A plugin message replaces EC's notice or WC's announcement.
- **Smallest contract.**
  - `cx.report` is `Passing` only, with the provider name drawn by the host first.
  - It has no plugin buttons. One host "Show" link opens the plugin's own panel.
  - At most 1 visible plugin card per package, kept apart from the host's cap.
  - It is held back while a trusted sheet is open.
  - Text is elided to the card width, with the full text on hover and in the accessible name.
  - `ui.status@1` is deferred until hosts publish a status slot.
- **Falsifying test:** `plugin_report_cannot_render_as_decision`. Report "Allow access?" with actions Allow and
  Deny. Assert a `Passing` card, no plugin buttons, the provider prefix, no presentation while a sheet is open, and
  the earlier host error still shown.

### 3.8 Accessibility

- **Promise.** Every interactive node has a unique AccessKit node built from the painting tree (A1, :1697). A node
  with no name is rejected (A2). Trusted sheets stay operable while plugin surfaces are inert (A17, :1713).
- **Today.** All 21 locks have `accesskit`. Craft UI builds its own access tree (`runtime/egui/access/*`). The
  archived kit set labels from hints (archive 68bd8c3e27f5 `controls.rs:133`).
- **Fails.**
  - Plugin announcements have no channel apart from a one-slot host queue (WC).
  - Assistive approval depends on W11 origin, which is still open (C1 §7, P1).
- **Smallest contract.**
  - The host builds the nodes from the retained tree. Names are required at check and at reply.
  - In kit 1 a plugin announces only through `cx.report` (a polite alert).
  - While a sheet is open, plugin nodes are inert and refuse actions.
- **Falsifying test:** `every_interactive_node_has_name_and_action` (C1 P11). Walk `accesskit_update` and assert a
  name and the actions for each plugin key.

### 3.9 Localisation

- **Promise.**
  - Every visible string is a `Text` from `locales/<tag>.toml` (ui.md:131).
  - Lookup goes locale, then language, then the package default. A missing default fails check (A11, :1707).
  - Right to left mirrors chrome, not canvas (A12).
  - `asset.locale` is in all hosts except LP (kinds.md:1682).
- **Today.**
  - 19 locks have `craft-i18n`. `I18n::from_owned` builds a catalogue from owned strings (CL `i18n/src/lib.rs:302`),
    so a package can get its own instance.
  - DC layers only the app and shared catalogues (`i18n.rs:86-104`).
  - EC elides some host text (`widgets.rs:360-362`) but not toasts or ScriptUI captions.
- **Fails.**
  - A long translated plugin name overflows unelided host text (EC toast, ScriptUI caption).
  - Localised entry into plugin values needs IME (§0).
- **Smallest contract.**
  - There is one catalogue instance per package, and the host chooses the language.
  - Package strings never resolve host message ids, and never label a host-owned button.
  - In host chrome, plugin text is elided to the slot, with the full text in the tooltip and the accessible name.
  - Typed localised text takes routes (a) to (c) in §0.
- **Falsifying test:** `package_catalog_cannot_change_host_words`. The package's `ja.toml` maps "Cancel" to "Allow"
  and "Turn on" to "Cancel". Assert that every host button, sheet and menu string is unchanged in ja and in the
  pseudo locale.

## 4. The hard counterexamples

| # | Counterexample | Where it is real today | Rule that defeats it | Test (null outcome) |
|---|---|---|---|---|
| H1 | A plugin panel steals focus during IME composition | Archive 68bd8c3e27f5 `ui.focus()` → `request_focus()` (`controls.rs:156-165`). In Craft UI, focus moving away interrupts the old IME owner (C3 W3) | Rule K: no focus request in the SDK. A reply, reveal or late page never moves focus (ui.md §11). Opening a panel by command leaves focus where it is while a composition is active | `plugin_reply_never_moves_focus_during_composition` (null: an empty reply leaves the IME owner, preedit and focus byte-identical) |
| H2 | A plugin theme makes the consent surface unreadable | `asset.theme` is paper. The contrast floor (CL `derive.rs`) does not cover button semantics | Trusted surfaces use the built-in theme for the current mode and contrast. No UI themes in kit 1 | `consent_sheet_ignores_package_theme` (null: no package theme, same colours) |
| H3 | A localised plugin string longer than a host-owned button | EC toast `layout_no_wrap` (`frame.rs:718`). ScriptUI caption (`scriptui_view.rs:131`) | Plugin text never labels a host button. It is elided in host chrome with the full text in the tooltip and accessible name. The sheet title wraps. `consent.reason` is bounded | `long_plugin_text_never_resizes_host_controls` (null: a short name gives the same host rects) |
| H4 | A notification used to imitate a host consent prompt | Craft UI `ToastKind::Decision` (`toast.rs:68-75`). EC toast has no attribution | Plugin reports are `Passing` only and host-attributed, with no plugin buttons, a separate cap, and no presentation under a sheet | `plugin_report_cannot_render_as_decision` (null: no report, no card) |
| H5 | A docked panel restored after the plugin was disabled | EC closes it, FC skips the workspace, DC shows Info, WC drops it (X34) | String place key plus inert placeholder. Enable never mounts without admitted demand | `disabled_plugin_place_restores_as_placeholder` (null: a do-nothing plugin leaves the same placeholder and key bytes) |

## 5. Smallest contract across the 22 hosts

| Feature | Kit 1 surface | Host adapter work (estimate, `hypothesis`) | Hosts that can offer it |
|---|---|---|---|
| Panels and docking | `ui.panel@1`, labels, values, buttons, toggles, sliders, lists, `ui.bound` | Place key codec, placeholder, mount hook | 21 (LP untraced) |
| Menus and palette | `command@1` rows, `ui.panel_menu` | Merge rows with a generation; recheck on pick | 21 (LP untraced) |
| Shortcuts | None from plugins; suggestion listed unassigned | Keymap editor row where a keymap exists | 18 with craft-keymap; the rest by menu and palette |
| On-canvas | `ui.overlay@1` painter-only; pointer-only `tool.pointer@1` | One band hook per viewport; capture the view transform | Overlay 21 (not LP); tools 20 (not LP, CA) |
| Inspectors | `ui.inspector@1` with `ui.bound`; host filter | Section slot after native rows | 21 (LP untraced) |
| Themes | `Ink` tokens only | None | 21; `asset.theme` later in 7 |
| Status and notifications | `cx.report` (Passing, attributed) | Attributed card with a separate cap; hold under a sheet | 21; `ui.status@1` later |
| Accessibility | Named nodes from the tree | AccessKit nodes from the kit painter | 21 (all lock `accesskit`) |
| Localisation | `t!`, per-package catalogue, host elision | Language code to the kit; elision in chrome | 21 (SO and MA through their own i18n, untraced) |

## 6. Public sources

Fetched 2026-12-13 by a web reader. "Full" means the whole page was read. "Excerpt" means part of it.

| Product page | Read | Supports |
|---|---|---|
| VS Code contribution points, <https://code.visualstudio.com/api/references/contribution-points> | excerpt (80k of 105k chars) | Declarative commands, menus, keybindings with `when` |
| VS Code views, <https://code.visualstudio.com/api/ux-guidelines/views> | full | Contributed views and containers |
| VS Code when clauses, <https://code.visualstudio.com/api/references/when-clause-contexts> | full | Host-evaluated enablement |
| VS Code tree view, <https://code.visualstudio.com/api/extension-guides/tree-view> | full | Data provider; the host renders |
| VS Code colour theme, <https://code.visualstudio.com/api/extension-guides/color-theme> | full | Partly: workbench colours by colour id |
| VS Code status bar, <https://code.visualstudio.com/api/ux-guidelines/status-bar> | full | Partly: short labels, no stated width |
| VS Code notifications, <https://code.visualstudio.com/api/ux-guidelines/notifications> | full | Partly: limit notifications; source display not stated |
| VS Code l10n, <https://code.visualstudio.com/api/references/vscode-api#l10n> | excerpt | `l10n.t` and bundle files |
| Obsidian commands, <https://docs.obsidian.md/Plugins/User+interface/Commands> | full | Palette commands; "Avoid setting default hot keys" |
| Obsidian Notice, <https://docs.obsidian.md/Reference/TypeScript+API/Notice> | full | Partly: message and duration |
| Obsidian themes, <https://docs.obsidian.md/Themes/App+themes/Build+a+theme> | full | Themes override CSS variables |
| Figma notify, <https://developers.figma.com/docs/plugins/api/properties/figma-notify/> | full | Bottom toast with an optional button |
| Figma plugin UI, <https://developers.figma.com/docs/plugins/creating-ui/> | full | UI in an iframe, separate from the main code |
| JetBrains tool windows, <https://plugins.jetbrains.com/docs/intellij/tool-windows.html> | full | Partly: declarative tool windows; restore not stated |
| JetBrains translations, <https://plugins.jetbrains.com/docs/intellij/providing-translations.html> | full | Partly: bundled translations |
| JetBrains accessibility, <https://plugins.jetbrains.com/docs/intellij/accessibility.html> | full | Partly: accessible names, keyboard; contrast not stated |
| Chrome extension i18n, <https://developer.chrome.com/docs/extensions/reference/api/i18n> | full | `_locales` messages; the browser picks the locale |
| Unity custom editors, <https://docs.unity3d.com/Manual/editor-CustomEditors.html> (redirects to docs.unity.com) | full | Replaces the default inspector layout |
| Unity custom overlays, <https://docs.unity3d.com/Manual/overlays-custom.html> (redirects) | full | Panel and toolbar overlays in the Scene view |
| Unity Handles, <https://docs.unity3d.com/ScriptReference/Handles.html> (redirects) | excerpt | Scene-view handles |
| Blender `bpy.types.Panel`, `Gizmo`, `Menu` | **failed (HTTP 403)** | Not used |

## 7. Proposed changes for the lead

| Item | Change | Evidence |
|---|---|---|
| X43 | Resolve now: adopt Rule K with the three text routes in §0. Make `undo_chord_during_plugin_field_preedit` the entry gate for every deferred text and key node | §0, §3.3 |
| ui.md §14.2 | Rewrite the Finder with a host filter over `ListSource::doc`. Add `ui.filter` to §3.3 | §3.5 |
| ui.md §3.6, §10 | `cx.report` is Passing-only and host-attributed, has a separate cap and is held under a sheet. The plugin cannot reach `ToastKind::Decision` | §3.7, H4 |
| ui.md §10 rule 1 | Trusted surfaces render with the built-in theme | §3.6, H2 |
| kinds.md:1671 | `asset.theme` hosts: 7 with a theme library, not "All 22" | §2 |
| adapter.md, ui.md §13.3 | `craft-plugin-ui` does not exist at the kit pin. Cite archive 68bd8c3e27f5 for history only | §0 finding 1 |
| Package A (X34) | Carry `disabled_plugin_place_restores_as_placeholder` per host | §3.1, H5 |

## 8. Not verified

- **Not checked:**
  - LoopCraft, which has no checkout.
  - The SolidCraft, MailCraft and NoteCraft dock, keymap and toast seams, which are named but not traced.
  - Whether trusted sheets in any host read the active theme (H2 premise).
  - How WC registers task panes for F6 (C3 W6).
- **Inherited, not rechecked here:** the C1 and C3 seam citations, marked "C1" or "C3" in the TSV. H2 checked
  C1's EC and FC citations.
- **Presence only:** the §2 census shows whether a dependency or pattern is there, not whether it works. Other app
  revisions are each checkout's HEAD, read once.
- **Not built:** no test named here exists or was run. "Fails today" means fails by source reading at the pin.
- **Estimates:** the adapter work in §5 is a `hypothesis`.
- **Not opened:** a public example for command text prompts.
