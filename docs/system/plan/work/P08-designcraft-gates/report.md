## Round 3 · 2026-12-13 UTC

**Paper proposal.** DC063 requires the amended X67 walk and closes the known
[RB15](../RB15-tp-review.md) and [RB16](../RB16-tp-review.md) failures within TX-R1.
[The converted row](designcraft.tsv) governs acceptance under [X66 and X67](../../joins/README.md#L41).
The proposed hash is `5dc3418d6756f33f`. [The manifest](gates-designcraft.tsv) requires independent
accepting reviews from `RB25-tp-review.md` and `RB26-tp-review.md`.

### Closure

| Review finding | Closing clause and observable difference |
| --- | --- |
| RB15 F2a · projection after tracked Accept | O treats tracked-deleted bytes as a hard omitted gap, clears the adjacent flags and delivers neither tracking sentinels nor deleted text. The same authorized window is checked afresh after both tracked choices and Undo. Each adopted list is empty. Undo restores both hits under a fresh identity. |
| RB15 F2b · IME tracking | H turns tracking off on the two IME copies before preedit. Only commit changes native text to the drawn repeated word plus ` the`, with no new tracking mark and exactly (0,3,7). The blocked-adoption, pending-join and cancel cases still run. I separately defers a check whose composing suffix is disjoint from the evidence. |
| RB15 F3 · noProof, hidden and protection | X steps N, Hh and K start from independently warmed `the the` occurrences on unchanged UTF-8. Each excludes [4,7) and changes the delivered piece to `the ` with (true,false) and an empty list. |
| RB15 F3 · flags and window | C3 runs nine calls warm in one host session, with mutable provider state bound to exact effective authority under D117. X step F clears both flags on the same full piece and loses its hit. V changes only the selection to [0,6), delivering `the th` with (true,false) and an empty list. |
| RB15 F3 · language, unchanged text and Undo | X step G changes only the actual delivered role at [4,7), preserving (0,3,7). X step A compares both native tracked intervals, Undo and the alternate value on the same warm session. The proof uses exact decoded outputs even when the finding list is unchanged or empty. |
| RB16 · previous token alone folded | C1 adds `the THE the` with both (0,3,7) and (4,7,11). The mutant drops the first. In H every second accented word has an ASCII capital. The mutant drops (8,13,19) on every draw. |
| RB16 · flags checked only at both ends | C3 adds the two one-sided windows. [1,10) of `xthe the x` and [0,9) of `x the they` both return []. The mutant gives (0,3,7) and (2,5,9) respectively. |
| RB16 · 129-word preflight | C4 adds a 775 UTF-8 byte page of 130 words with exactly 128 hits. All tuples are the successful page's triples shifted by 2 bytes. Its last is (764,769,775). The mutant returns `TooLarge`. The 779-byte 129th-hit refusal still returns no partial output. |
| RB16 · Unicode simple fold | H adds `aς aσ`, required empty. Simple fold instead returns (0,3,7). This extends C1's `Été été` negative to the held draw. |
| RB16 · display-only substitution and receipt identity | R independently substitutes only the displayed diff. The first mark, selection, candidate, private draft and approval stay genuine. Both the trace and native guard must return `Conflict` under S before publication. The existing combined swap, deleted-edge, duplication, wrong-attempt and retarget faults remain. P2 separately retires the wrong live request. |
| RB16 · same-position separator cache | X step S primes and receipts a warm hit on `the<TAB>the the` with [(4,7,11)]. Editing just the native tab to U+0020 preserves word positions and changes the first result to [(0,3,7),(4,7,11)]. |
| RB16 · full held reuse walk | X compares the first delivery after restoring each sink, then requires a receipted warm hit. It walks kept edits, matches the predecessor and current full-input SHA-256 on each payload reuse, fails valid-edit refusals and compares the complete decoded record after each step. W exercises visible word bytes and M holds both guest pieces fixed while the actual native evidence and fix move. Admission covers all reachable one-edit transitions and the Undo branch. Eight draws replay from recorded values. |
| RB15 F1 and RB16 · completed layout cache after Undo | D1 and X-A Accept one overlap, capture its real warm composed hit, Undo to r0 and Accept the other with a fresh approval. The same story ID reaches r0+1 twice. On both fixed plates F2 leads at byte 16 with the third fill versus byte 12 with the second fill. D1 then Undoes and types `z`; cold L must match that commit. D3 stays a separate failed-draft test. |
| RB15 F3 · distinction between native condition, scoped exclusion and effect-set lock | X step Hh changes the native condition's visibility. N and K vary the proposed scoped checker input. D5 separately warms Review, locks F3 with the selection held in [0,20), checks both still-admitted hits and returns `Locked` on the first proposal's wider reflow effect set. |
| RB16 · P3 retained asset | D2 explicitly puts the fixture's referenced 16×16 px asset on P4, with no target frame on P4. P3 remains part of the reflow effect set. |

The hard cache counterexample fails on **X step Hh**, first in draw a. Warm
`the the` with both boundary flags and [(0,3,7)]. Hide only the second word.
The paragraph bytes and noProof remain fixed, so a cache keyed on those continues
to send `the the`. The required first call instead sends `the ` with
(true,false), and Review contains no finding. R captures both the actual changed
dispatch and its raw return in the warm session. A provider open on a separate
sink cannot supply this receipt.

**Source.** DesignCraft `3352c3c78dcb`, `crates/engine/src/cmd/conditions.rs:41–58`
changes only a named condition's visibility. `crates/engine/src/cmd/changes.rs:11–31`
marks original runs Deleted. `crates/engine/src/cmd/text/edit.rs:86–95` inserts
new typing after a tracked deletion. The pinned IME-to-typing route was not
verified. H avoids that dependency by freezing IME tracking off.
`crates/engine/src/cmd/edit.rs:276–319` restores the native document snapshot
and bumps the session revision. `crates/doc/src/story.rs:567–586` increments the
stored story counter during formatting. The existing compose cache holds
allocations and broader inputs at `crates/compose/src/cache.rs:1–13,554–594`.
The reference counter-only cache is a deliberate faulty model.

The proposed path uses `TextChecker::check` and `TextChecker::resolve` under
`document.read`, `text::ReplaceRange` under `document.propose` and
`TextLayoutRead` to verify scoped evidence and actual layout consumption.
The `ComposedStory` adapter and hidden-gap policy are prescribed in
[document-api.md](../../../document-api.md#L1611). Detecting no native group,
no new layout and no changed saved state is the idle null. N and K use
proposed adapter authority inputs. No native DesignCraft noProof command or
interval lock is inferred from them.

### Eight complete feasibility draws

These are recorded feasibility draws. Gate-time seeds are independently drawn after R freezes
the runner and models. Use the same common keys, UTF-8, flags and admitted roles in both
editors. Resolve native occurrence IDs and range maps locally. Use fixture paths
`<draw>/H/<paragraph>` and `<draw>/X/<class>`, plus `left` and `right` for split pieces.
Use the fixed C1–C5 order. In every draw keep the two shifted dispatches adjacent and
in the stated emoji then decomposed order.

The style digits 0–4 select plain, bold, italic, underline and strike, in that order.
A style sequence assigns properties to the three words and two spaces in source order.
The tab letter selects the target among two byte-identical fixtures opened with separate
native identities and roots. The overlap number is the first choice for both H's review
order and X's tracked branch. The second choice is the other overlap. Tags are literal
ASCII digits. All native authors are Reviewer A.

The paragraph rotation moves the listed number of entries from the front of this list
to its end, then appends the native-only fixtures in their listed clause order.

1. RTL
2. Digits
3. Both shift paragraphs as one entry
4. Both hidden twins in canary order
5. ASCII two-letter repeat
6. Singleton and doubled scalar
7. Accent and Greek control
8. Separator between, left and right

The refusal rotation uses the same rule for these independent branches.
Keep I, T, M and native-specific history and save branches in their clause order.

1. Same-counter evidence change
2. A/B return, A/B old review and foreign reply
3. Eager tab
4. Eager grant
5. Eager selection
6. Eager disjoint edit
7. Eager protection
8. Lazy selection and lazy grant
9. IME commit then cancel

Use a separate native copy for each independent refusal, fixed clock observations in
W3 or D4, the frozen driver join where specified, and the genuine R graph followed by
its independent trace mutations. H's intersecting IME copies and T start with tracking
off. Keep the walk's non-adoption fixtures untracked and A already tracked. Use the
whole approved check window after each A Accept and Undo, independently of the changed
caret. Use zero adjacent context, en-US and otherwise plain on the X fixtures except for
the G role change and the five styled A runs. All initial X locations are whole paragraphs
with admitted structure. N, Hh, K and Y start admitted. M starts with the shorter or
longer first canary exactly as listed and keeps it omitted when replacing it by the
second. The private body story holds a separate `the the` throughout.

| Draw | p, q (bytes) | Triple word and replacement | Accented pair | Short and numeric token | Scalar and RTL word | Separator | Canary 1 and 2 | IME word |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `P07d-1213-a` | 4, 7 | `red → ink` | `Café caFé` | `of`, `3074` | `日`, `שלום` | U+2009 | `moss`, `saffron` | `vat` |
| `P07d-1213-b` | 8, 2 | `the → one` | `café CAFé` | `is`, `218` | `é`, `בית` | U+0009 | `fern`, `granite` | `zed` |
| `P07d-1213-c` | 1, 11 | `ink → red` | `cAFé cAfé` | `in`, `7098` | `و`, `שלום` | U+3000 | `sage`, `copper` | `vim` |
| `P07d-1213-d` | 10, 1 | `red → ink` | `café caFé` | `to`, `506` | `日`, `בית` | U+00A0 | `lotus`, `peregrine` | `zed` |
| `P07d-1213-e` | 7, 5 | `the → one` | `CAFé cAfé` | `of`, `2561` | `و`, `בית` | U+0009 | `iris`, `topaz` | `vat` |
| `P07d-1213-f` | 2, 8 | `ink → red` | `Café CAFé` | `to`, `340` | `é`, `שלום` | U+2009 | `reed`, `marigold` | `vim` |
| `P07d-1213-g` | 11, 10 | `red → ink` | `cAFé caFé` | `in`, `9145` | `日`, `שלום` | U+3000 | `plum`, `juniper` | `vat` |
| `P07d-1213-h` | 3, 9 | `the → one` | `café cAfé` | `is`, `627` | `و`, `בית` | U+00A0 | `mint`, `chestnut` | `zed` |

| Draw | Tab, first overlap | Tag, styles | G new role | Paragraph, refusal rotation |
| --- | --- | --- | --- | --- |
| `P07d-1213-a` | B, 2 | `7319`, `23041` | `fr-FR` | 0, 0 |
| `P07d-1213-b` | A, 1 | `8624`, `10234` | `de-DE` | 3, 5 |
| `P07d-1213-c` | A, 2 | `5109`, `31240` | `fr-FR` | 1, 2 |
| `P07d-1213-d` | B, 1 | `1468`, `40123` | `de-DE` | 5, 8 |
| `P07d-1213-e` | A, 1 | `28314`, `04312` | `de-DE` | 2, 1 |
| `P07d-1213-f` | B, 2 | `6527`, `12403` | `fr-FR` | 7, 4 |
| `P07d-1213-g` | B, 2 | `9437`, `34021` | `de-DE` | 4, 7 |
| `P07d-1213-h` | A, 1 | `3816`, `21430` | `fr-FR` | 6, 3 |

| Draw | DesignCraft kept order before A | Prefix | Three-tail then fourth word | s (bytes), F1 (pt) |
| --- | --- | --- | --- | --- |
| `P07d-1213-a` | Hh S V G N K W F M | `ash` | `fir yew dog`, then `bay` | 4, 51 |
| `P07d-1213-b` | N F M Hh V K G S W | `oak elm` | `fir yew dog`, then `bay` | 8, 75 |
| `P07d-1213-c` | G M W S Hh F K N V | `elm` | `oak fir bay`, then `yew` | 4, 51 |
| `P07d-1213-d` | K S W N V M F Hh G | `ash elm` | `fir yew dog`, then `bay` | 8, 75 |
| `P07d-1213-e` | V Hh G F S K M N W | `oak` | `elm yew fir`, then `dog` | 4, 51 |
| `P07d-1213-f` | W N F M V G S K Hh | `oak ash` | `elm fir yew`, then `dog` | 8, 75 |
| `P07d-1213-g` | S V N K Hh M W G F | `elm oak` | `fir dog bay`, then `yew` | 8, 75 |
| `P07d-1213-h` | M G K Hh V W F S N | `ash` | `elm oak bay`, then `dog` | 4, 51 |

For each draw the H shifts give (p+5,p+8,p+12) and (q+4,q+7,q+11), and the
accented piece gives [(0,3,7),(8,13,19)]. The Greek control is empty.
For the two-letter, numeric and doubled-scalar pairs use (0,w,2w+1), where w is
one word's UTF-8 byte length. The single-scalar pair is empty even if its word is
multibyte. RTL gives (2,2+r,3+2r), where r is the Hebrew word's byte length.
The shifts after the q-byte prefix in the styled triple are (q+1,q+4,q+8)
and (q+5,q+8,q+12). The same-length substituted first word leaves only the second
hit. Each H hidden twin gives (0,2,5) on the left and an empty list on the right.

For the X map fixture with canary byte length m, the O list is always [(1,4,8)] on
the right. Review must move from evidence [3+m,10+m) and deletion [6+m,10+m)
to the corresponding spans for the second canary's length. In draw a these are
[7,14) and [10,14) before, [10,17) and [13,17) after. X's first delivery
takes the current result and map from the consumer before any helper query.

On desktop and then headless use both the three-tail and four-tail plates.
On the fixed plates use `oak ash`, then three `the` tokens, then
`elm fir yew`, with optional ` dog`. F1–F3 widths are 75, 51 and 51 pt.
On the drawn plates use the widths in the table. F1–F3 are on P1–P3 with
(36,36) pt origin, 18 pt height, 10 pt first baseline, 14 pt leading
and zero insets. Use L's font digests and remaining fixed options.
Use distinct fills for the five repeat runs, in source order
`#152B44`, `#A62D24`, `#206440`, `#8A4D16` and `#431A76`, at full
opacity and with identical advances. Preserve the separate footer's prior
revision. Use the D3 sentinel `redo-mark` and D4's disjoint `note`, typed to
`notez`. Use the D5 custom variable of index 0 at byte 10. On the alternate
D1 typing branch add `z` at the end of the last tail word.

The A Delete intervals are [s+3,s+7) and [s+7,s+11). Both yield [] during the
warm recheck of [0,s+19). Undo restores both original hits. For draw a,
F2 starts at byte 12 after deleting [7,11), filled by the third repeat word,
or byte 8 after deleting [11,15), filled by the second. On the fixed plates
F2 instead starts at byte 16 or 12 for those respective overlaps. This holds
with or without the fourth tail word. For the varied plates, original overset
starts at s+20 and adoption leaves only the fourth tail word if present, at
s+24. Verify every L output against cold native composition when the route
exists. The cell model checks source offsets, fill identity and overset.
It does not model actual shaper clusters or native stored layout receipts.

Use D2's opaque payload `DC063:TAG`, with the listed tag and zero newline bytes.
Set fixed D2 tags to `0001`. Use the L0 fixture's legally retained v6 slot and
freeze its name and allowed save stamps before execution. The slot and stamps
remain prerequisites. Place the referenced icon on **P4**, at (36,36) pt with
a 16×16 pt item box and no target frame on that page. The pinned 16×16 px
asset is `assets/app-icon/hicolor/16x16/apps/ai.storyteller.designcraft.png`
with SHA-256 `20c158c3f7180ffc84eb31bdf8c2655bc68ac6c07fc4dd5f7e9f5792987a8c31`
as measured in RB16. Use the same native filename in separate roots and D2's
320 px page 1 preview.

### Measured checks

| Check | Result |
|---|---|
| Dependency-free Rust 1.99.1 and Unicode 17.0.0, `cargo run --offline -j 3` under `~/.cache/p07d-1213/probe` | All eight feasibility draws pass. The independent separator oracle and frozen token scan agree on the fixed and drawn byte triples. The three RB16 checker variants and the Unicode simple folder fail their targeted expectations. The scratch models also reproduce the hidden-run, separator, tracked-projection, display-only and same-counter collisions. |
| X admission | 36,944 check/Review comparisons and 80 L comparisons across both plates. These totals include both final choices, both Undo edges and one additional comparison between alternate terminals for each relevant plate. Every compared exact semantic record differs at distance 1, against tolerance 0. The scratch sweep considers every subset of kept pre-final changes. |
| `tools/xtask/target/debug/xtask joins docs <scratch joins>` | Exit 0 on base and scratch. Only WordCraft and DesignCraft report lines differ. Their missing-operation counts are 32 → 33 and 56 → 57 for the already proposed moved-cell refusal entries. Exactly one row per study differs from the installed copy. |
| `--gates designcraft` against the scratch joins and gates | Exit 1 without reviews, with 4 missing-review errors. Exit 0 with two temporary format stand-ins across TP-DC/TX-R1 and TP-PAIR-DC/TX-R1. Removed both stand-ins. The proposal still needs genuine reviews. |

### Review workload and open proof

A manual gate review would exceed a practical session. The held checker
walk alone needs 352 kept edits across eight draws, two routes and both
plates, including the alternate edits after Undo. Independent L consumers,
fault retries, history, archive reads and reopen add further observations.
Require an automated driver with reviewable case transcripts. If gate-time
review needs smaller units, split into one checker/Review row for O, C1–C5,
I, P2/P3 and the non-adoption walk, and one threaded-adoption row for L,
D1–D5, T and the A layout branch. The second unit binds the first unit's
frozen checker, fixtures, proved publication route and trace identities,
including the exact diff and mapped native deletion.

The DesignCraft adapter, native cached and cold L, returned-error barrier,
history, IME, writer, v6 retention slot, reopen, shipping parity and the
real kit route remain unverified. Style-definition, frame-chain and geometry
edits, other font and section inputs, L1 screen/still/PDF, V1/V2, moved cells
and full pair acceptance remain uncredited.

---

## Round 2 · 2026-12-13 UTC

**Paper verdict.** DC063 can qualify the proposed TX-R1 slice under X66.
The row carries its full oracle, draw, graph, layout comparison and typed
failure observations. Each desktop or headless run uses an independent
grant and the same frozen kit and checker as WordCraft. The cold composer
runs on independent fixture models. The observer captures the actual warm
model used by each route before a helper can recompose it. The scripted
fixture branches and graph mutations give the gate reviewer finite cases
with state barriers. [DC063](designcraft.tsv#L45) · [X66](../../joins/README.md#L41) · [RB13](../RB13-tp-review.md) · [RB14](../RB14-tp-review.md)

### Closure

| Review finding | Governing clause and observed difference |
|---|---|
| RB13 F1 and RB14 earlier RB11 F5 | D4 observes the native Typing entry and the actual history state immediately before Accept at a fixed clock tick. The first Redo must restore `notez` with the exact pre-Accept model and selection, no target deletion and only Accept pending. Redo again restores adoption. One further Undo keeps `notez` and restores pre-Accept state, exposing a joined Redo history even when both initial Redos had visibly worked. The ordered stacks and warm layout are checked at every step. |
| RB13 F2 | D3 injects a returned error after the actual private native mark and caret change and F1 composition, before F3 or overset finishes. It keeps the original session and caches warm, reproposes and retries the same overlap there, and compares actual warm frame and line data with the cold L reference on both plates. A separate failed copy retries the other overlap in that same process and session with the same story ID and counter and a different byte range. This also exposes a complete cached layout for the wrong draft even when visible words agree. The original redo sentinel replays on a branch of the failed state. |
| RB13 F3 and RB14 manifest binding | O/S/C1–C5/L/D1–D5/P2–P3/I/T/R/M/H provide the full acceptance contract inline. The row binds no normative report or external digest block. |
| RB13 F4 and RB14 overflow/custody note | C4 explicitly permits 128 findings on the 773-byte page. Finding 129 on the 779-byte page rejects the whole page as `TooLarge`, with zero transient or settled partial output. This replaces the inherited under-128 wording. |
| RB13 F5 and RB14 seed font check | L binds three 64-hex SHA-256 digests. The pinned JetBrains Mono hash starts `e6fd` and local Noto Sans Hebrew starts `cdef`. The exact file digests were measured. Native face resolution to those files remains a freeze check. |
| RB13 nits 1–4 | I defers a whole composing window even when the [0,7) hit is outside preedit at [8,11). H still exercises live intersecting `Busy`. T compares a native tracking-off deletion and its history. L compares actual consumed layout. Style-definition and frame-geometry edits remain open in H. |
| RB14 order | C5 calls the checker separately on `prefix red red the ` and `the is is`. The raw replies are [(7,10,14)] and [(4,6,9)] in logical piece order. The raw combined host list and Next navigation keep that order. A piece-local-end sort reverses the two findings. |
| RB14 display | R captures the actual mark, selected finding, candidate, reviewed diff and approval. It keeps the genuine return and first approval while substituting the second overlap at display. The verifier and native guard return `Conflict` before adoption. The genuine display is accepted. The negative has equal visible final words, so checking just those words fails to distinguish it. |
| RB14 passing checkers 1–2 | C1 requires `CAFé café` to give (0,5,11) and `red red CAFé café` to give [(0,3,7),(8,13,19)] on both installed routes. H varies ASCII case inside the accented word. Pure-ASCII-only folding, first-chain scanning, and stopping at the first non-ASCII word after pure-ASCII-only folding each omit the second hit on the mixed piece. |
| RB14 passing checker item 3 and earlier RB11 nits | O fixes `doubled-word`, `Warning`, `doubled.message`, evidence, zero related ranges, and `doubled.fix` with exactly one empty plain replacement. C1 includes the mixed Hangul pair and both eligible same-spelling pairs, plus the U+0301 and U+0345 contrasts. R freezes the Unicode version and source. |
| RB14 custody and attempt-only fault | R names the expected graph and stage payloads through actual composed layout, consumed approval, writer and both reopen reads. Its independent trials drop each required edge, duplicate a record, retarget a same-scope record, swap a foreign-scope record and change only a stage's attempt to another real attempt. Each yields trace `Conflict`. P2 separately refuses authentic retired A at B's live admission. |
| RB14 earlier RB11 F1–F4 and RB12 items 2–3 | C1 forces two-scalar and digit hits and multibyte singletons. C2 includes the installed U+3000 case and all four installed separator choices with both outer edges and the internal negative. C3 covers both-clear on bare and padded projections with and without structure. D1 reads the actual tracked group. D2 parses the closed archive independently and reopens the same bytes in two fresh provider-absent processes. |
| RB14 earlier RB12 items 4–5 | P2 and P3 force live A/B retirement and actual delayed lazy resolution. Each isolated generation change has successful resolutions before and after it, an unchanged positive control, and an old computed fix released at its real delivery gate. That old result returns `Retired` before display. The old candidate returns `StaleAnchor` if carried to review. |
| RB14 earlier RB11 nits, RB12 draw and typed results | H adopts the exact logical RTL span and draws a same-length unequal-folded word. D5 checks same-counter evidence, the atomic field and the downstream lock separately. Its old approvals give `StaleRevision`, `StaleAnchor` and `Locked` for those respective triggers. H specifies the result at each tab, grant, selection, protection, disjoint-edit and IME boundary. C3 gives `Denied` for direct guest edit. S holds all refusals to live post-setup state. M tests the unoffered moved-cell route's `Unavailable` refusal. |
| RB14 feasibility and pair credit | H and the seed below tie common keys and bytes to WordCraft, give both shifted triples and name the target tab. The manifest has two proposed bindings, TP-DC and TP-PAIR-DC. Full pair acceptance remains open. |

### Joint feasibility seed `P07c-DC-1213-7319`

Start from byte-identical native fixtures in independent tabs A and B.
Use separate roots with the same basename, ordered page and story keys and
the same revisions. Tab B is the target. Use Reviewer A and tracking on
apart from T. Keep the footer story and its earlier revision. Use the
L font files listed below and assign auxiliary runs explicitly. Finish
a fresh draw after R freezes the subjects. Desktop runs the branch order
below. Headless reverses independent branches and keeps procedural steps
within a branch in order.

| Fixture or branch | Seed and expected observation |
|---|---|
| Common window keys | Run C1–C5 with the same keys, bytes, flags and roles as the WordCraft seed. Number each fixed case's windows in its listed order, beginning with `C1/01`. Use `C5/left` and `C5/right` for the same omitted [19,23) over `prefix red red the mossthe is is`. They give (7,10,14) then (4,6,9). |
| Common held shifts and accent | `H/emoji` is `xxxx🙂 the the`, p = 4 bytes, with (9,12,16). `H/decomposed` is `xxxxxxxé the the`, q = 7 bytes, with (11,14,18). The latter uses U+0301. On the same instance run these consecutively. `H/accent` is `red red Café café`, with [(0,3,7),(8,13,19)]. |
| Common held scalar, separator and RTL inputs | `H/two-letters` is `of of`, `H/digits` is `3074 3074`, `H/singleton` is `日 日` and `H/two-scalars` is `日日 日日`, with (0,2,5), (0,4,9), empty and (0,6,13). `H/sep-between`, `H/sep-left` and `H/sep-right` use U+2009 (3 UTF-8 bytes) and give (6,9,13), (4,7,11), (0,3,7). `H/rtl` is `x שלום שלום`. Runs are LTR `x `, bold RTL word, plain space, italic RTL word, with Hebrew language on those words. Adopt [10,19) for (2,10,19). |
| Common held hidden inputs | Use `H/gap-1` = `go go the mossthe`, gap [10,14), and `H/gap-2` = `go go the saffronthe`, gap [10,17). Exclude these as native hidden conditional spans. Each left piece `go go the ` has (true,false) and (0,2,5). Each right `the` has (false,true) and no hit. `H/private` is an unadmitted `the the` story. |
| Native shifted triple, atomic and edit | `xxxxxxx red red red` has (8,11,15) and (12,15,19). Change the first word to `ink`. The old bytes [11,15) stay ` red`, and only (12,15,19) survives. The five native run properties are italic, underline, bold, strike and plain. Accept overlap 2 before overlap 1 on separate copies. Insert the custom variable of index 0 at byte 10 of `is is the the ink ink` in D5. That partitions the former middle repeat, leaves (0,2,5) and (4,7,11) in local coordinates and gives `StaleAnchor` for the old review. |
| Fixed layout plates | Use `oak ash the the the elm fir yew`, with and without ` dog`. Widths 75, 51 and 51 pt. Each height 18 pt and origin (36,36) pt on pages P1–P3. Select [0,27). Findings are (8,11,15) and (12,15,19). Use distinct fills on all three repeat words and both spaces. Before, F1/F2/F3 show `oak ash the / the the / elm fir`, overset at byte 28. After either adoption the lines are `oak ash the / the elm / fir yew`. Overset clears on the base and moves to `dog` at byte 32 on the tail plate. |
| Drawn layout plates | Select prefix `ash`, s = 4 bytes including its space. Use `the the the` and tail words `fir yew dog` with and without ` bay`. Use F1 width 51 pt and select [0,23). Findings are (4,7,11) and (8,11,15). Before, lines are `ash the / the the / fir yew`, overset at byte 24 with `dog` or `dog bay`. After either overlap the lines are `ash the / the fir / yew dog`. Overset clears or contains `bay` from byte 28. On each plate retry both same-overlap and alternate-overlap fault branches. Capture source-byte layouts to distinguish the alternate overlaps. |
| Persistence, history and IME | Use tag `7319`, opaque payload `DC063:7319` with no newline in the L0 fixture slot, and the 16×16 px pinned PNG from D2 as a referenced image on P3, outside the target thread's geometry. Freeze its measured SHA-256 `20c158c3f7180ffc84eb31bdf8c2655bc68ac6c07fc4dd5f7e9f5792987a8c31`. Use the same native filename in separate roots, and the 320 px page 1 preview. For D4, type z into `note` in the footer. For D3, create then Undo `redo-mark` on a separate baseline, record the sentinel, and select the main thread. H uses intersecting preedit `vat vat` on [0,3) of `the the`, giving `Busy`. Commit yields `vat vat the` with (0,3,7). I separately uses preedit on `end` in `the the end`. |
| Paragraph and branch order | Share held window order with WordCraft: RTL, digits, emoji, gaps, two-letter, singleton, decomposed, accent, separator-left, separator-between, separator-right and two-scalars. Keep the shifted emoji and decomposed dispatches consecutive. Then add the native triple, required clips, layout stories and disjoint footer. Run D5 same-counter, A/B return, A/B old review, foreign receipt, eager tab, grant, selection, disjoint edit and protection, lazy selection, lazy grant, D5 field, F3 lock, IME commit, IME cancel, I, D4, D3 fixed base and tail, D3 drawn base and tail, T and M. Use the genuine R graph first and run each negative independently. |

**Measured fonts.** Freeze face 0 and the exact file bytes. The mono font's
1,000 units per em and 600-unit lowercase and space advances give 6 pt
cells at 10 pt. Its 300-unit descent puts the first baseline plus descent
at 13 pt, within the 18 pt frame. The next baseline is at 24 pt.
The host's actual font and shape resolution is a gate input to observe.

| File | SHA-256 |
|---|---|
| `plugins-designcraft@3352c3c78dcb:assets/fonts/JetBrainsMono-Regular.ttf` | `e6fd0d7e91550b3ed2b735d4312474362c4716edc4fc0577a0f61ed782d5aed1` |
| `/usr/share/fonts/noto/NotoSansHebrew-Regular.ttf` | `cdefaf8efd47045f6820928eba84db5bed7557539328952b5f828315485e02ee` |
| `/usr/share/fonts/noto/NotoColorEmoji.ttf` | `15671215ab769fdc7162a045d56fd7d7e477c51b04e6b3c761d914d8fdd6cc44` |

### Measured validation

Current `xtask joins docs --hash` printed `d6dbf3fd30465ef7` for DC063 and
`68625c94af828533` for WC002. The proposal lists the installed seams in the
seam column and cites the additional sources in evidence. It carries the
open moved-cell projection as a missing operation with an uncredited M
refusal case.

| Check | Output |
|---|---|
| `xtask joins docs <copy>` versus installed | Both exited 0. Only the two study lines differed, with DesignCraft missing operations 56 → 57 and WordCraft 32 → 33. The other 99 row bytes per study matched. |
| `xtask joins docs --gates designcraft <copy>` with no review files | Exit 1 with four missing-file errors for `RB15-tp-review.md` and `RB16-tp-review.md` across the two labels. |
| Same command with two temporary accepting files | Exit 0. TP-DC/TX-R1 and TP-PAIR-DC/TX-R1 each report one binding. Both files were removed afterward. |
| Dependency-free Rust 1.99.1, Unicode 17.0.0, `--offline -j 3` | Exit 0. It checked the 28 common C1 literals, both C4 pages, 72 separator contexts, seven clipped/flag inputs, both split fixtures, both seed shifts and the fixed and drawn layout plates. All eight adopted layout arithmetic comparisons honored source byte distinctions. The three checker mutants missed (8,13,19). |

**Pinned source.** `plugins-designcraft@3352c3c78dcb:crates/doc/src/story.rs:567–586`
increments the story counter on a tracked formatting change. The discarded
and retried drafts both reach the same next counter. Native composition
retains input allocations in `crates/compose/src/cache.rs:1–13,47–61`.
D3's alternative overlap detects a cache that serves a different draft
under just the story ID and counter. The fault is a source-grounded
counterexample. The native history path is at
`crates/engine/src/cmd/edit.rs:276–319`, the tracking toggle at
`crates/engine/src/cmd/text/edit.rs:297–321`, the atomic variable at
`crates/doc/src/vars.rs:8–15` and the native preview at
`crates/engine/src/cmd/file/bytes.rs:75–88,115`.

**Live proof pending.** The byte and cell model verifies feasibility.
The actual installed routes still owe native warm and cold composition,
author-attributed grouping, returned fault and warm retry, IME, custody,
save and reopen. The v6 opaque slot belongs to the L0 retention fixture and
needs its prerequisite proof. Shipping parity for injected states, L1
screen/still/PDF, V1/V2, moved cells and the full pair stay open. The historical
round below records the earlier approach. DC063's acceptance cell governs
this proposal. [Proposed manifest](gates-designcraft.tsv)

---

## Round 1 (historical)

# P08 · DesignCraft acceptance for DoubledWords

**Verdict (a), on paper. Convert DC063 for TX-R1.** X66 carries over if the
whole finding list is joined to a second oracle for the whole threaded layout.
The finding oracle cannot distinguish correct text from stale composition. A
fresh reference composition of an independently edited model supplies the
missing observation. The layout lesson applies to this test without changing
the X66 template.

`xtask products docs --sample` lists 100 DesignCraft rows, including DC063.
The study describes a scoped find and replace panel. The existing join already
asks for a cross-frame find, an exact replacement and stale-scope refusal.
The reviewed deletion behind that workflow fits TX-R1. DC065 stops at
previewing a match. DC098 starts with an external reviewer's supplied edit.
The checker has to both find its own occurrence and propose its exact fix.
The submitted study changes only DC063. It covers the one reviewed deletion
and its DesignCraft side of pair acceptance. General Find/Change remains open.
[Source study](../../../../redesign/apps/designcraft.tsv#L64) · [Installed row](../../joins/designcraft.tsv#L45) · [Roadmap](../../../roadmap.md#the-text-pair) · [X66](../../README.md#L52)

## Source to output

**Public, 2026-12-13 UTC.** Adobe's Exchange URL for DC063 returned only a
JavaScript shell. The named product's exact behavior and availability remain
unverified. Adobe's Find/Change instructions show scoped search, finding the
next match and replacing that match. The spelling instructions show finding
repeated words in a selection or a threaded story and deciding individual
corrections. The frame manual shows
one story continuing across linked frames and an overset indicator when the
story has run out of frames. These are native workflow references. The
DoubledWords predicate and the trusted proposal come from the kit example.
Access was to the relevant text excerpts in each manual and the full
one-line Exchange reader response. [DC063 Exchange listing](https://exchange.adobe.com/apps/cc/534dbaf4) · [Find/Change](https://helpx.adobe.com/indesign/desktop/language-and-proofing/glyphs-characters-and-expressions/find-and-replace-with-text-patterns-grep.html) · [Spelling](https://helpx.adobe.com/indesign/desktop/language-and-proofing/spell-check/check-spelling.html) · [Threading and overset](https://helpx.adobe.com/indesign/desktop/add-and-manage-text/add-and-import-text/thread-text-frames.html) · [SDK example](../../../sdk-examples.md#f-doubled-words-a-textchecker-with-a-fix)

Native seams below are **source**, all at `plugins-designcraft@3352c3c78dcb`.
The adapter, SDK calls and the observations through them are **paper**.

| Workflow and SDK operation | Pinned seam and permission family | Output to observe |
|---|---|---|
| Find the repeat in selected text and reveal a hit across frames. `text.checker`, `text.selection@1`, `para.anchor`. | DC-01/06/09/31. `Story` in `crates/doc/src/story.rs:143–162` owns bytes, runs, ordered frames and a compose revision. `validated_story_of` in `crates/engine/src/cmd/text/caret.rs:65` validates the target. The scoped native comparison is `find` and `find_next` in `crates/engine/src/cmd/find.rs:636,840–878`. `document.read` for selected text and admitted roles. | One projection of the admitted story interval through two or more frames. Both pieces of a cross-frame highlight resolve to one logical finding. A frame edge never creates a paragraph flag or a gap. A blank reply leaves no package findings or targets to reveal. |
| Review a deletion and Accept it with tracking on. `Propose<text::ReplaceRange>`, `cx.fix`, `text::Fragment`. | DC-02/03/04/05/08. `delete_selection` in `crates/engine/src/cmd/text/edit.rs:297–321` routes body-text deletion to `mark_deleted_reporting` in `crates/engine/src/cmd/changes.rs:11–31`. `changes.list` at 125–138 reports run spans. `check_editable` in `crates/engine/src/cmd/thread.rs:59–64` is a frame and layer check. `Story::replace` is a raw mutator. Its `story.replaceRange` caller at `crates/engine/src/cmd/text.rs:163–196` physically replaces bytes. Use the tracking-aware primitive in the private draft. `document.read` and `document.propose`. | One private diff. One exact native deletion on approval. No direct guest edit. Before publication, recheck the whole affected thread and its write eligibility, including locked ancestors. Different styles on the removed bytes show which overlap won. |
| Observe line flow and overset. `textlayoutread` is the scoped read shape under `document.read`. The verifier probes native output with host authority. The checker itself receives selected text only. | DC-06/07. `Line`, `FrameText`, `ComposedStory` in `crates/compose/src/lib.rs:229–241,289–308,344–351`. Cold entry `compose_story` at 1606. Reuse route `compose_traced` at 3877–3890 and `Cache::get` in `crates/compose/src/cache.rs:262–267`. `story.get` in `crates/engine/src/cmd/text.rs:200–212` reports aggregate line count, overset byte and scalar count using that cache. | Observe the actual warm layout consumed by each normal route. Compare every frame and ordered line plus overset to the cold control. A correct total line count can coexist with stale last-frame contents. |
| Abort a returned error before publication, then exercise history. These are host actions with guest permission `none`. | DC-02/03/07. `Session::edit` assigns document and selection at `crates/engine/src/lib.rs:1151–1182`. The error branch at 883–889 calls `record_undo_step`. Success reflow, history and journal run at 910–932. `push_undo` at 1198–1202 consumes redo. `guarded` in `crates/engine/src/guard.rs:180–198,253–266` passes through returned errors and restores selected state on panic. `edit.undo` and `edit.redo` in `crates/engine/src/cmd/edit.rs:276–319` restore document and selection. | Keep the draft detached until composition and validation succeed. Compare single-step live history on success. On the injected returned error, require the whole pre-action state and existing redo to survive, even at observer and writer boundaries. |
| Save and open the native result in fresh processes with the provider absent. Host actions with guest permission `none`. | DC-11. `file_save` in `crates/engine/src/cmd/file/save.rs:19–76`, `file_open` and `read_document` in `crates/engine/src/cmd/file/open.rs:72–86,121–125`, and `write`/`load` in `crates/format/src/lib.rs:36–60,88–110`. The writer compacts assets and rebuilds a typed archive. | Independently parse the closed `.designcraft` archive, then compare the actual reopened native model, marks and composed thread with the retained artifact. No provider dispatch, mark, proposal or live authority is restored. |

**Source gaps.** `ChangeMark` in `crates/doc/src/attrs/enums.rs:89–97` stores
only a mark kind. `changes.list` emits one row per native run, without
an author or group ID. The L2 route must retain one logical native
author-attributed group across dissimilar runs, as required by the text
contract. It cannot claim that the mark union alone proves the group.
`smart_reflow` in `crates/engine/src/lib.rs:1031–1119` is a void success pass.
It handles the primary story's automatic page creation/removal and ignores
one autoflow result at line 1094. It is a seam to extract, so a returned
mid-reflow failure requires an adapter hook and a fallible private composition
path. The pin has no such proof. Desktop IME enters through `ime_event` in
`crates/ui-egui/src/canvas/ime.rs:57`. The headless `ime` path is in
`crates/mcp/src/headless.rs:228–251`. Both are inputs to a future shared
composition guard. [Text contract](../../../document-api.md#75-text) · [Tracked change contract](../../../document-api.md#deciding-tracked-changes) · [DesignCraft obligations](../../../apps/designcraft.md#7-required-changes-to-the-app)

## Acceptance contract

**Paper.** Use P07's projection, finding and review oracles and boundary
receipts for the common behavior. Keep the canonical tuple exactly as P07
defines it, including the rule, evidence range, absence of related ranges,
and one empty-fragment replacement. Use its per-byte style and tracked-range
comparison for native adoption. The frozen P07 source is
`plugins-home@a5b1559a0157:docs/system/plan/work/P07-wordcraft-gates/report.md`,
SHA-256 `508a7ca202ac7f88099689d7fd558816d33502b75f70fc0becc21a63825287ad`.
The following requirements add the DesignCraft layout and the RB11/RB12
discriminators. [P07 oracle](../P07-wordcraft-gates/report.md#independent-oracle-paper) · [P07 receipts](../P07-wordcraft-gates/report.md#boundary-receipts) · [RB11](../RB11-p07-review.md) · [RB12](../RB12-p07-review.md)

**Projection and authority.** A selected story interval may include two frames
with a split between parts of one finding. Obtain scope from the selection
and permitted structure, with zero context. Map native byte ranges to one
logical paragraph exactly once. Check exact guest bytes, flags, legal local
offsets and evidence maps before checking marks and edits. Grant the checker
only the selected bytes and proposal authority. Try direct edit under the
same grant and require `Denied` with the live state unchanged. In the layout
witness the selection ends before overset, so it has a false right flag. Test the
true whole-paragraph flags on separate, fully visible paragraphs. Source
offsets, overset text and the withheld twin contents stay with the verifier.
A viewport cut with a missing neighbor may have one or both flags clear.
An atomic field or omitted range creates a barrier. Test projected structure
and marks for both hidden twins, and retire a pending review if only its first
word becomes protected. [Text projection](../../../document-api.md#75-text)

**Layout reference.** Before dispatch, assemble two immutable native models
in the harness from the fixture source. Keep the first as the original. In the
second, apply just the oracle deletion to the native per-byte mark map and add
the one native logical change with the fixture author. Preserve original bytes,
all other formatting, references and IDs. The harness constructs this model
directly without running the candidate edit, its adapter or any guest code.
Freeze a known-good reference composer build and run full `compose_story` on
each independent model in an isolated process with cold font resolution and no
incremental composition trace. Compose all frames from the story start. For
this restricted plate the independent cell-width oracle below also checks
painted word placement and overset. Validate the cold control against that
arithmetic before invoking the system under test. The cold reference shares
native shaping and line-break semantics. It independently tests whether the
host composes the right version at the right boundary. It does not certify
the compositor for typography beyond these fixtures.

Freeze exact font bytes and face indices (see witness), face mapping and
shaper/composer versions. Require exact faces with no ambient substitute.
Freeze locale, script, bidi policy and paragraph direction, feature flags,
axes, sizes, line-break mode, kerning, leading, hyphenation, grid, geometry,
measurement and baseline origin. Manual frames keep fixed positions and
sizes. Disable automatic page growth, auto-size, columns balancing, wrap,
optical alignment, justification, line and paragraph keep rules for the
witness. Preserve tracking. Compare the actual native composed object used
by each route while the original cached layout is warm. Capture it before
querying a helper that could force a fresh compose. Do the same through Undo,
Redo and reopen. Require the expected layout revision for that actual
committed snapshot. Canonicalize process-local IDs to fixture keys. Compare
thread order and page/frame keys, frame box, native frame byte coverage and
all ordered lines by column, source range, visible clusters with original byte
locations, and owner-local baseline endpoints. Use integer micro-points
(round once to the nearest 0.000001 pt) in the frozen numeric profile. Compare
the overset flag, first unplaced admitted source byte, and exact unplaced
suffix in the trusted observer. Also compare last-frame visible line contents
independently of the overset field. Require the native overset indicator
and Review navigation to agree with the observed layout. Positive controls
change the last frame and overset. One clears the overset. One shifts its
first byte while leaving a tail. A test that only reads `story.get` or
recomposes the adopted model itself as the observed result can miss stale
presentation. [Layout read contract](../../../document-api.md#75-text)

**Adopt, history and failure.** Inspect the private draft after recording the
native mark and the candidate selection and before publication. The live
document, selection, history, revision, dirty/save state, layout and
publication records still match the baseline. Normal Accept marks exactly
the selected overlap as one native deletion by the fixture's host user and
places the caret at the start of the deletion, with the applicable native
frame and affinity. Compare the underlying bytes plus the exact native
author, range and group from the model and review data. Distinguish a
display overlay from saved native state. Native Undo restores the pre-accept
document, selection and layout. One Redo restores the adopted counterparts.
Live revisions and layout generations follow the host's normal Undo/Redo
advances. Old acceptance identities stay retired. Immediately after native
typing in a separate paragraph, accept a current review. One Undo leaves the
typed character in place. The second Undo removes it. Two Redos restore both
actions. Barriers establish the action order, with no wait for a coalescing
timer.

Run a separate failure branch from a baseline with a nonempty, distinguishable
redo entry. Create the entry by making then undoing a known native edit in a
non-target story. Observe its snapshot and selection before the test. In the
attempt under test, record that the actual draft-native change has written the
proposed tracked range and moved the candidate selection. Stop the regular
reflow path after at least an earlier frame is computed but before the final
frame and overset result are available. Inject a unique typed returned error
there. Bind those milestones to the same attempt with barriers. Require the
injected error at native Accept and compare to the state immediately before
the attempt. The equality includes every story, track group, thread/page,
selection and affinity, undo and redo entries and their order, dirty/save and
committed layout state, pending IME and its native history join, scheduled
autosave, committed observer events and document command journal. Observe
attempt-time publication as well as settled state. Drain known queues at driver
barriers. Require zero provisional edit events, journal entries or writer
requests. A diagnostic error receipt is expected. Verify redo by playing the
original sentinel forward on a separate observation branch. Retry from a
fresh current review with injection disabled and require the normal success.
Show the production review dispatcher and checks are otherwise the same.
A typed early refusal alone cannot pass the fault case.

**Persist.** Save to a closed native `.designcraft` ZIP. Freeze the schema and
save options. Use the same native filename in independent roots to avoid a
title-only diff. Include an opaque v6 record and a referenced embedded asset
on a different page. Compare retained entries by name and exact uncompressed
bytes. Require the other parts to equal the independently edited native
control after decoding, with only documented save stamps normalized. The
ordinary native writer renders page 1 for its preview at a 320 px long edge
(`crates/engine/src/cmd/file/bytes.rs:75–88,115`). Freeze those settings and
require the same preview entry and pixels when the reference renders it.
Decode the actual closed file with an
independent reader. Require the underlying native text bytes, tracked group,
logical deletion and its author in the file. End the process that performed the
edit. Open those exact bytes in a fresh desktop process and a fresh headless
process with the package uninstalled and no recovery entry. Check the same
tracked state, final reading stream, line layout and overset. Observe zero
guest dispatches and no findings, reviews or reusable approvals. A reopening
test based on an old tab, a history object, or only the final visible text
could accept an untracked save.

**Receipts and routes.** Apply P07's boundary receipts to each credited
installed desktop and headless route. Before drawing, freeze kit and
package/module digests, hosts, drivers and driver hook, the oracle and
constraints, exact fonts and shipping authorization policy. Record Rust
`char::UNICODE_VERSION` for the guest and oracle and require agreement.
Distinguish the **attempt** from its check request, lazy-resolution request
and acceptance identities. An independent verifier captures the exact bytes
at each actual dispatch, reply, displayed diff, draft and adopted native
snapshot, normal layout consumer, writer input, closed file and reopen read
as applicable. It recomputes SHA-256 and matches digests, receipts and
canonical contents to the same route, target and attempt. Require every
applicable stage exactly once per call or native action, with explicit
absences for refusals. Reject omitted, duplicate or unmatched records.
Failure receipts bind the actual injected stage and both compared state
snapshots. Hash equality for identical content cannot detect identical
bytes relabelled before the independent capture. Compare attempt identity
at live admission even when all content and authority are equal. A guest
may memoize the semantic result if it reconstructs current request-bound
evidence and fixes. A second frozen lazy test subject uses the same rule
with a lazy replacement key. Only its `resolve` exercises pending lazy
fixes. Keep its digests and receipts separate from unchanged DoubledWords.
The row binds the exact UTF-8 bytes from the `## Acceptance contract`
heading through the byte before `## Validation` in this report.
[Adapter request lifetime](../../../adapter.md#510-per-keystroke-providers)

## Held draw and feasibility seed

**Paper.** For qualification, draw only after freezing the subjects above.
Record the seed, expanded fixture, private source maps and action order.
Independently permute paragraph order and race branches, select different
three-letter prefixes and tail words, offsets (1–12 ASCII bytes before the
supplementary scalar and before the decomposed prefix), distinct style
canaries, target tab, and which overlap goes first. Keep the structural
constraints below in every draw. Start branches from the prescribed
baselines and keep their explicit positive controls. Use the same
fixture keys and source bytes in both editors for the common tests. Keep
native line coordinates and process-local handles local to each editor.

**Explicit witness seed `P08-1213-oak-ash-07`.** The tables below are the
expanded seed record. Use the listed order on desktop and reverse
independent branch order on headless. The reviewer must make a fresh draw
for qualification. Use mono JetBrains Mono Regular at 10 pt, face index 0,
from the pinned `assets/fonts/JetBrainsMono-Regular.ttf`, SHA-256
`2e6fd0d7e91550b3ed2b735d4312474362c4716edc4fc0577a0f61ed782d5aed1`.
Witness aux faces are Noto Sans Hebrew Regular and Noto Color Emoji, both at
index 0, with observed file digests
`0cdefaf8efd47045f6820928eba84db5bed7557539328952b5f828315485e02ee`
and `15671215ab769fdc7162a045d56fd7d7e477c51b04e6b3c761d914d8fdd6cc44`.
They qualify fixture construction only after native face resolution matches.
The layout witness uses only the pinned mono face. At 10 pt all used Latin
lowercase letters and space have 6 pt advance. Fixed first baseline 10 pt,
explicit leading 14 pt, zero insets, 18 pt frame height. Use left alignment,
greedy single-line breaking with unscaled spaces and no kerning or ligatures.
One line fits: its baseline plus 3 pt descent is below 18 pt and the next
baseline would be at 24 pt. Put F1, F2 and F3 on page keys P1, P2 and P3 with
top left at (36,36) pt on each page. Their widths are 75, 51 and 51 pt.
Use style color IDs red, green and blue for the three repeat words, with
two distinct colors for the intervening spaces. They leave advances equal.
The footer in a different story is retained and has a pre-existing revision.
Capture the linked page and frame records unchanged. Keep both layout
controls on each draw. In varied draws with a different number of prefix
words, F1's width is 6 pt times its required cell count including one
trailing space, plus 3 pt. F2 and F3 retain 51 pt widths. Wrap and
overset properties are admission checks against the frozen reference.

| Witness | Required exact outcome or constraint |
|---|---|
| Main story `oak ash the the the elm fir yew`. Select bytes [0,27) in frames F1–F3. Use overlap 1 then 2, on separate copies. | `(a,b,c)` = (8,11,15), (12,15,19). Overlap 1 crosses the F1/F2 boundary. Before, visible words by frame are `oak ash the / the the / elm fir`. Overset starts at source byte 28, suffix `yew`. After either choice the words are `oak ash the / the elm / fir yew` and overset is empty. The tracked byte interval distinguishes the two identical final reading streams. The old F3 has `elm fir` and lacks `yew`, even if the other frames were refreshed. |
| Same plate with ` dog` added after `yew`. | The first overset byte moves from 28 to 32, suffix `yew dog` to `dog`. The post-edit F3 must still draw `fir yew`. An implementation blindly clearing overset on success fails. |
| Change `the` at [8,11) to `one` with the same-length, unequal-folded token. | In a driver-owned clone, substitute evidence at the same live document/target, public revision, story cache counter, generations, layout stamp, selected byte span and deletion bytes. Observe those equalities in the actual admission states. The old [11,15) review gets `StaleRevision` and zero further changes. The fresh list has only (12,15,19). Its review applies once. The frozen driver hook injects the snapshot into the actual admission path. A shipping-equivalent replay with the hook absent remains open at the pin. |
| Whole and clipped `the the` from `the theater` and `breathe the`. Bare `the the` and interior ` the the ` with both flags clear. Repeat both under a grant withholding paragraph structure. | Whole produces (0,3,7), left-only, right-only and neither bare variants are empty, and (1,4,8) survives with both flags clear. Include a second unadmitted story `skip skip`; no window, mark or fix may name it. The first two positive calls to the same instance have different canonical tuples. |
| `retina 🙂 Ink ink`, `xy e\u{0301} café café`, `été été`, and LTR `id ` / RTL `שלום שלום` / LTR ` go`. | Full tuples at (12,15,19), (7,12,18), (0,5,11) and (3,11,20). Give the two RTL words different fill and accept this hit in a separate clone. Verify exact logical deletion [11,20) and group; visual order can delete the wrong styled copy while keeping the same visible word. |
| `is is the the` and `10 10 ink ink`. Separate paragraphs `x x id id`, `é é id id`, `the, the, id id`, `Été été id id`, `cafe\u{0301} cafe\u{0301} id id`, and `α\u{0345} α\u{0345}`. | Whole-list comparison. The two-letter and numeric positives catch three-scalar and alphabetic-only gates. Both one-scalar repeats are empty for their token. A byte-length test flags `é é`. Punctuation, non-ASCII case-fold and normalization shortcuts add hits. U+0345 is alphanumeric under the frozen tables, so the last paragraph has (0,4,9). |
| For each separator tab, two U+0020, U+00A0 and U+2009, use `the<separator>the id id`. Also use `red  red x\tthe the\u{a0}x ink ink\u{3000}x`. | A negative between equal eligible tokens plus a valid finding after it. The final paragraph includes positives immediately after a tab and immediately before U+00A0 and U+3000. ASCII-only whitespace tokenization fails. In the pure scan, also use all 24 non-U+0020 whitespace scalars from Unicode 17.0.0 as interior separators and as outer boundaries. Native typed paragraph breaks stay outside single-piece host fixtures. |
| Two twins of `go go the <omitted>the end`, with hidden native conditional spans `HID` and `private17` (`Document::conditions_hide`, `crates/doc/src/lib.rs:262`). Protect only the first word on another valid review. In `is is the the ink ink`, inject one protected native custom text variable between `the ` and `the` (`var_char`, `crates/doc/src/vars.rs:8–15`). | Both visible pieces and roles are equal across twins, with (0,2,5) on the left only. Concatenation would falsely add (6,9,13). Send no hidden span length or original offsets in guest data. With the atomic field, keep `is is` and `ink ink`, lose the middle repeat and expire its review. Compare exact post-setup state on stale review. On a separate copy lock just F3 before dispatch, admit the positive evidence and require `Locked` at the expanded-effect gate with no changes. The unlocked copy still adopts once. |
| `red red red red red red`, then pages containing 129 and 130 copies of `été`, single U+0020 between copies, no extra whitespace. | A normal list of 5 findings. All 128 findings on the 773-byte page (last triple (762,767,773)). On the 779-byte page require `TooLarge` and zero partial marks/fixes. Non-finding budgets are nonbinding. Layout these controls in separate fully visible paragraphs with no page subdivision of the admitted provider response. |
| Start each refusal branch with a valid current positive. Native edit a disjoint footer, switch to an identical tab, select away and back, revoke and restore read, and change protection in separate clones. On each selection and grant branch, hold an eager check, then independently hold a lazy fix resolve from the frozen lazy subject. | Original evidence receives `StaleRevision` or `StaleAnchor` at admission as appropriate, or an already retired route yields the recorded typed refusal with no stale display. Retired input never yields a result, Review diff or edit. Compare the state after the setup action, then project and review afresh. This slice uses exact revision admission even for a disjoint native edit. |
| Refresh A then B on one instance with the same document, revision, selection, scope, grant generations, flags, bytes and result. Retire A, deliver its authentic reply and receipt at B's live admit point while B is pending, and then release B. Repeat the challenge at the adoption boundary with A's retired approval and B's current review. | Different request identities, actual live refusal of A and no mark, diff or native change on A. Only the genuine current B succeeds. Also substitute an authentic foreign-scope receipt with identical guest bytes. Check receipt fields and native matches separately. A same-bytes, same-scope cache guard cannot pass both substitutions. |
| Pending replacement preedit `zen zen` intersects the reviewed target. Cancel and commit on separate copies, and invoke the real IME gate on an otherwise-current attempt. | Deferral, zero exposed preedit bytes, typed `Busy` at the otherwise-current gate, intact IME/typing history and no premature publication. Retired attempts stay inert on cancel and commit. After native commit, check newly admitted bytes against the oracle and require a new review. A case already stale for another reason cannot claim this observation. |
| In a different paragraph type `z` and immediately review the current layout target. In the fail branch edit the foil footer to `redo-mark`, Undo that edit, select the thread and review again. Start the failure when the draft mark and caret changed and F1 has composed, before F3 finishes. Use one independent fresh positive retry. | Two independently reversible actions in the typing branch. In the failure branch, native selection before the attempt is a range with distinct anchor and focus and redo contains the foil document. On injected error the live comparison is exact, including the ability to replay the original foil redo. Reflow-only caches and partial annotations cannot survive. |

**Measured witness scope.** The scratch model reads the exact native font
metrics, then derives line word order and overset without native code. The
space advance and three width/height calculations show that the layout
constraints can coexist with the exact scan ranges. The rest of the seed
uses independent copies with the shared document and authority fixtures.
The adapter, authored group, fault hook and actual frozen cold-control
render on an installed host remain pending. Until those exist, exact native
frame ranges, baseline and shaping equality are test requirements rather
than measured outcomes. If the cold native control disagrees with the witness,
identify the first discrepancy before testing the candidate. Do not use the
candidate to supply its own expected result.

## Fixed cases, nulls and open gates

| Clause | Wrong implementation rejected | Do-nothing outcome |
|---|---|---|
| F1. Cross-frame find and positive adoption, both overlaps, fresh reopen. | Frame-splitting dispatch misses the first finding. After a correct edit, keeping just F3 from before changes its painted word sequence and leaves the wrong overset. A run-only overlay or untracked save fails the independent native archive read. | null: no finding, no marked deletion, F3 shows `elm fir` and `yew` stays overset. |
| F2. Returned fault, redo witness and clean retry. | A host that only restores text leaves the new selection or consumes the redo entry. A host that briefly publishes then compensates fails the event/journal observation. | null: no bound returned failure after a private draft change and no accepted fix on retry. Unchanged state alone cannot pass. |
| F3. Changed source evidence and retired same-scope delivery. | A guard compares only the story revision or deletion bytes. An authentic retired reply can also pass hash and scope checks without an active-request check. | null: no current mark, trusted diff or one applied deletion in the live control. |
| Held. Full seeded route comparison. | Adds detection for projection leaks, malformed or truncated tuples, obsolete lazy fixes, visual-order RTL edits, joined typing, dropped saved parts and a falsely cleared residual overset. | null: positive findings, review and newly saved redline are absent, and the committed thread and native file are still pre-edit. |

| Proposed gate | Coverage and open work |
|---|---|
| `TP-DC/TX-R1` | The selected cross-frame checker, private adoption, whole-thread compose and overset, fault atomicity, native history and provider-absent reopen. Open L0 Preserve, Trust and local install, v5/v6 retention and old-reader refusal, recovery paths, L1 frozen effect through screen/still/PDF, L2 tracked author/group and fallible composition, then real driver and independent-reader evidence. Fixed-frame compose has no pagination churn. Automatic primary-story page creation/removal needs its own proof. |
| `TP-PAIR-DC/TX-R1` | This row binds the DesignCraft half on UI and headless, with independent grants, exact same checker and kit digests and shared canonical text keys with P07. Both installed runs, lazy test subject, V1/V2 runner, and pair-level replay remain open. Do not count a moved cell projection on this body-story fixture. A supported moved-cell replay needs its own trace, or record `missing:designcraft-moved-cell-projection` at the offer. No credit for common EffectCraft provider, WordCraft, arbitrary regex sessions, grammar quality, catalogue merge, reporting or guest network. |

## Validation

**Measured, 2026-12-13 17:06 UTC.** Both required validator commands exited
0 against `~/.cache/p08-1213/`. `--gates designcraft` reported 100 rows,
98 partial (including this conversion), 2 blocked and 0 repeated nulls.
It found one binding for each of the two labels. `--hash designcraft DC063`
returned FNV-1a 64 `2189aa47b0cc9a6c`. The other 99 join rows are
byte-identical to the installed input. The manifest and study here are the
proposed versions. [Study copy](designcraft.tsv#L45) · [Gate manifest](gates-designcraft.tsv)

**Measured, scratch Rust 1.99.1 with Unicode 17.0.0.** The independent font
inspection found 1,000 units per em, 600 units of advance for the used ASCII
letters and space, and a 300-unit `hhea` descent. The arithmetic model
confirmed both accepted overlaps on each of the two layout plates. The old
F3 line and first overset byte differ independently from the reference in
all four comparisons. The fixture range checks included the 128 and 129
finding inputs and all 24 non-U+0020 whitespace scalars. This ran without
building DesignCraft. Actual native layout, attributed tracked adoption,
mid-reflow rollback and provider-absent reopen require the live adapter and
drivers. The Exchange listing's named feature behavior remains unverified.
