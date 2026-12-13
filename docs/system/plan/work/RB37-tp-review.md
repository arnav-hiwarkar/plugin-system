# RB37 · Blind review of WC002 round 5 and DC063 round 4 (editing and layout side)

Reviewer: Claude Opus 5.5, high effort. Started 2026-12-13 18:46 UTC, written 18:53 UTC (`date -u`).
Rows read first, then the reports. Pins: WordCraft `286aa1442625`, DesignCraft `3352c3c78dcb`.

**Result: reject both rows.** Each one passes a wrong projection that ignores style-supplied
character properties. WC002 never puts a target in a non-default paragraph style. DC063 never
gives any target a language or condition through a style. Each fix is one fixed control plus one
O sentence. Every other wrong implementation the brief names is caught or plainly declared open.

## Hashes and probe

- `xtask joins docs --hash` prints `9c7ac70b4130b576` for WC002 and `dd7976186d0733fb` for DC063.
  Both match the brief (measured).
- Scratch probe: `~/.cache/rb37-1213/probe`, no dependencies, `-j 3 --offline`. `char::UNICODE_VERSION` is
  (17, 0, 0). It uses Rust's `char::is_whitespace` and `char::is_alphanumeric` and the row's O. All
  results below are measured and match both rows:
  - C1 gives the following.
    - `α`+U+0345 doubled: (0,4,9). U+0345 is alphanumeric.
    - Precomposed `가나` doubled: (0,6,13). Conjoining-jamo `가나` doubled: (0,12,25). The mixed pair: [].
    - `a-b a-b`, `Été été`, decomposed versus precomposed `café`, and `aς aσ`: [].
    - `the THE the`: [(0,3,7),(4,7,11)]. `red red CAFé café`: [(0,3,7),(8,13,19)].
  - C3 one-sided and padded flags. C5 gives [(7,10,14)] and [(4,6,9)].
  - The four Xw separator pairs each give [(5+w,8+w,12+w)]. The 18-byte pair goes (7,10,14) → (8,11,15).
  - C4 pages four to six give 128, 129 and 130 tuples, with page four ending at (768,770,773). The
    `x `-prefixed 129-copy page is 775 bytes, with 128 tuples ending at (764,769,775).
  - WC002 H tracking-on IME: the visible preedit [4,7) is disjoint from the stored window
    [d+3,d+12) for every d in 4–12.
- The recorded seeds meet every held constraint in both reports. I checked these by hand:
  - p+5≠q+4.
  - Canary lengths are distinct and within 4–12.
  - Words are distinct after folding.
  - Each last class has a third value.
  - DC063 tail and prefix words are distinct.
  - F1 = 6(s+4)+3 pt gives 51 pt or 75 pt.

## Decision-changing findings

### F1 · WC002: the paragraph-style chain is never exercised (reject WC002)

**The wrong implementation.** The host projection resolves each run's proofing properties with
`styles.resolve_char_in(None, table, run_props)`, or `resolve_char(None, …)`. In other words, it
treats every paragraph as `Normal` and drops `p.props.style`. The correct native call is
`proof_runs(doc, p, table)`. It passes the paragraph's own style, at
`crates/layout/src/para/proof.rs:21–23`. `resolve_char_in` overlays several layers in order:
- document defaults,
- the table style,
- the paragraph style chain's `chr` (`crates/doc/src/resolve.rs:438–444`, with the chain overlay at 345–355),
- the character style chain,
- direct formatting.

**Why it passes every clause.** All WC002 targets are plain body paragraphs. No case or held
fixture gives a target paragraph a style other than the default.
- N, Hh, K and Y use direct run properties (`review.language`, hidden, protection, hyperlink).
- G uses direct language.
- St uses a character style chain (ProbeChild → ProbeBase) inside a default-styled paragraph.
- A projection that falls back to `Normal` gets every one of these right, because document defaults
  and the character style chain still apply.

**Where it is wrong.** Take a whole paragraph “the the” in paragraph style ProbePara, whose `chr` has
`noProof: true`.
- Natively, `proof_runs` skips the whole paragraph, so the correct O dispatches nothing and gives [].
- The wrong adapter dispatches “the the” and offers a deletion at (0,3,7). That deletion lands on text
  the user marked “do not check”.

The same happens with ProbePara `chr.lang = fr-FR`. The correct role is fr-FR over [0,7), and the
wrong adapter sends en-US.

**Clause it slips past.** O says “Apply document defaults, paragraph and character style chains and
direct formatting in native order”. No case exercises the paragraph part. The open list does not
name paragraph-style proofing, so the row claims it.

**Minimal fix (one fixed control and one X tweak):**
- Add a fixed control on all three installed routes:
  - Use two whole “the the” paragraphs in paragraph style ProbePara, which is based on ProbeParaBase,
    with no direct language or exclusion.
  - In one twin, ProbeParaBase supplies fr-FR. Expect role fr-FR over [0,7) and [(0,3,7)].
  - In the other twin, ProbeParaBase supplies `noProof` true. Expect no dispatch and [] under S.
- In X-St, put one more level in the character chain: ProbeChild → ProbeMid → ProbeBase. Keep the edit
  on ProbeBase. This also closes the brief's two-level case in F3 below.
- Optional: add a `review.language` `default: true` control. It is the only native edit of document
  defaults (`crates/engine/src/cmd/tools/actions.rs:50–57`).

### F2 · DC063: no target takes its language or condition from a style (reject DC063)

**The wrong implementation.** The DesignCraft projection reads `CharFormat.over.language` and
`over.conditions`. When there is no override, it falls back to the attribute default (“English: USA”,
no conditions). DesignCraft actually resolves run attributes in this order:
- the paragraph style chain's `chars`,
- the paragraph overrides,
- the character style chain,
- the run overrides.

This is `Styles::resolve_para` and `resolve_char` at `crates/doc/src/styles.rs:905–929`. Language
and conditions are ordinary character attributes, at `crates/doc/src/attrs/char_attrs.rs:5–6,171–174`.
Composition hides text by the **resolved** conditions, at `crates/compose/src/lib.rs:1879–1882`.

**Why it passes every clause.**
- G changes language through `type.char` on [4,7), which writes the override.
- The baseline en-US is the attribute default.
- Hh toggles `condition.options` visibility on an interval whose condition the row does not say how
  to apply. The probe and recipes imply a direct `condition.apply`, which also writes the override.
- No case or held fixture uses a paragraph or character style that sets language or conditions.
- The row's open list names “style-definition … edits”. That covers edits only, not values a target
  inherits from an unchanged style.

**Where it is wrong.**
- In a paragraph whose paragraph style sets French, the wrong projection dispatches role en-US where
  native resolution gives French (fr-FR). G's own rule, “a language change counts at actual dispatch”,
  shows that the role is part of the checked payload.
- Suppose a character style carries a hidden condition. The struct allows it, but I did not check
  whether the style editor UI can set it (unverified). Then the wrong projection sends hidden bytes to
  the guest. The hidden-twin and M rules forbid exactly that.

**Clause it slips past.** O's “admitted language/style roles” never says how DesignCraft derives a
role. Unlike WC002, it gives no resolution order. So the oracle is also ambiguous here (MX1
“contradictory or ambiguous expected behavior”).

**Minimal fix:**
- Add this O sentence: “Resolve roles and condition visibility through DesignCraft's paragraph style
  chain, paragraph overrides, character style chain and run overrides, as `Styles::resolve_para` and
  `resolve_char` do.”
- Add a fixed control on desktop and headless: a whole “the the” in paragraph style ProbePara, based
  on ProbeParaBase, where ProbeParaBase supplies French (fr-FR). Expect role fr-FR over [0,7) and
  [(0,3,7)].
- If a style can carry conditions, add a Hh twin. In it, apply the condition through a character style
  on [4,7), keep the same `condition.options` edit, and expect the same output as Hh. Otherwise, name
  style-applied conditions as open.

## Brief questions

### Q1 · WC002 IME with tracking on: commit is uncredited, and the row says so

- The refusal column says “live IME (tracking on with a prior Delete covers cancel only)”.
- O repeats that the trial “covers deferral, Busy and cancel retirement only”.
- H says “Run only the cancel branch on this copy” and “Tracking-on commit stays open”.

An adapter that mixes the two offset systems only on commit passes, but the row does not claim that
case, and it says so in three places. The mix it does claim is visible preedit against the stored
window. That mix is caught on every draw: [4,7) never meets [d+3,d+12) for d of 4 to 12 (measured).

**Nit.** The reverse mix compares the stored preedit [d+4,d+7) with a window converted to visible
[3,12). It defers by accident when d≤7, and all eight recorded first canaries are 4 or 5 bytes. This
mix needs two wrong conversions, so it is unlikely. Still, requiring d≥8 in at least one of the eight
draws costs nothing.

### Q2 · Cache that misses a two-level ancestor change

X-St edits ProbeBase, which is the **direct parent** of the assigned style ProbeChild. A host cache
that refreshes when the assigned style or its immediate `basedOn` changes therefore passes St. It is
wrong when the edited style is a grandparent.

The row keeps every style outside St fixed, so a grandparent edit is uncredited under X67 (3). That
makes this a gap in what the row covers, not a pass-while-wrong. The F1 fix (a three-level chain)
closes it.

Feasibility check: St requires `Paragraph::rev` to stay equal. That holds on the native path, because
`styles.modify` calls `touch_all`, which only sets `dirty`
(`crates/engine/src/cmd/para/styles.rs:436–481`, `lists.rs:198–202`). The native layout cache is keyed
on the style sheet.

### Q3 · DC063 “every class that advances Story::rev”: decidable only at run time

At the pin, `Story::rev` is a per-story wrapping counter, restored by Undo (`edit.rs:276–293`).
- `delete` and `insert` each add 1, so `replace` adds 2 (`story.rs:486,552,555–559`).
- `format_chars` adds 1, but returns early on an empty range (`story.rs:565–586`).
- `condition.options` edits only `doc.conditions` (`conditions.rs:41–65`).

So the advancing set is W, S, G, M and A. Hh, N, K, F and V do not advance it. A language change on
an empty selection would not advance it either, but G uses [4,7).

The report names that set, but the row states only the property. The row also records counters only
for forked classes, so a runner can under-fork without leaving evidence. A wrong host keyed on
`(StoryId, Story::rev)` is still caught: every advancing class is forked on the fixtures as written,
and non-advancing classes fail on their first edit.

Fix (should, not decision-changing):
- Name {W, S, G, M, A} at the pin in the row.
- Require StoryId and counter captures around every class's first edit.
- Fork any class whose counter moves.
- Say what “the other value” means if a two-valued class ever advances.

WordCraft has no matching collision. `Paragraph::rev` comes from a global `fetch_add`
(`crates/doc/src/para/run.rs:27–28`), so Undo then a different edit always gets a fresh value. Forking
A and the last class is enough there.

## Closure of earlier findings

Each implementation below is now rejected by a clause in the row itself:
- **RB11–RB14:** C1–C5, W1–W3 and D1–D4, P1/D5, P2, P3 and R.
- **RB15:**
  - the separator cache (Xw and X-S);
  - the Undo-restored revision (DC063 forks, D1 F2 starts at 16 versus 12);
  - noProof walking (N, St);
  - tracked-deletion gaps (O, A).
- **RB16:**
  - `the THE the`;
  - `xthe the x` and `x the they`;
  - the 775-byte page;
  - `aς aσ`;
  - display-only diff;
  - the asset on P4.
- **RB25:** F1 (H tracking-on cancel) and F3 (DC063 fork rule; WordCraft has a global counter).
  F2 is closed **only for character styles**; F1 and F2 above are what remain.
- **RB26:**
  - C4 pages four to six (preflight, per-chain cap, width sort);
  - `a-b a-b` (endpoint-only token check);
  - Xw (separator memo);
  - the four R display negatives (the guard trusting the displayed value).

## Other notes (non-blocking)

- WC002 `proof_runs` also overlays table-style character formatting for cell paragraphs. An adapter
  that passes `table = None` is never tested. Body-table cells may sit outside the body-story credit,
  so say whether they do (hypothesis).
- MX1 classes: F1 and F2 above fall under “fixtures cannot separate two algorithms” and “key omits a
  dependency”. I found nothing new in the other 17 classes for these rows.

Not verified: live app behaviour, and whether DesignCraft's style editor can set conditions in a
style. Everything is from pinned source reads and the scratch probe.

Verdict WC002: reject 9c7ac70b4130b576
Verdict DC063: reject dd7976186d0733fb
