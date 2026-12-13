# P22 · Checking a NoteCraft task from selection to reopen

## Round 2 · 2026-12-13 UTC · closing RB162

**Writer.** P22b, claude-opus-5-5 high. Work ran 22:47–23:00 UTC (`date -u`). Base: plugins-home `2e28e4a`.

**Short answer · measured.** Yes. NC095 now states the command's history step kind and compares the caret block. It
adds three fixed cases: T (typing next to the command), S (a same-length page-text reuse) and D (non-zero local
offset). Admission, the generator, the held draw, the W walk and every figure RB163 reproduced are unchanged. New
study hash **63d56d1de2f7f190** (round 1 was `1ef437d5f4ab2d86`). The manifest names RB199 (correctness) and RB200
(recomputation). Sections 1–7 below are round 1. They still hold except where this section replaces them.

### What changed in the row

Only NC095 changed: one line, still 12 columns. The table quotes every change.

| Finding | Change |
|---|---|
| F1 · step kind | W now says: "E records exactly one Edit step of its own, as the ribbon does (`remember_step` before, `remember_edit` after, `app.rs:5393–5400`, issue #153 at `app.rs:11465–11470`), never folded into native typing before or after it within 700 ms (`history.rs:26,111–118`)." New **case [T]**: see below. |
| F4 · page-text key | New **case [S]**: see below. The sentence on tier assertions now covers W,S,H,V. |
| F2 · local offset | "Default desktop settings, UTC" becomes "UTC local offset except in D". New **case [D]**: see below. |
| F3 · caret | W compares "body/block/caret-block states". After every command it compares the live caret block, and that no selection spans blocks, through `obs.native_state@1`. E leaves the caret in block i. Undo and Redo restore the caret block saved with the step they land on (`app.rs:11420,11424`). The caret offset inside a block is uncredited. |

**Case T.** It runs for each task i, each day d and each level of the other task (0, 4 or 5): 2 × 2 × 3 = 12 starts.
T1 and T2 run on separate clones.

* **T1.** Type "!" before the first letter of task i. Then run E(i,d) as the next input, at most 200 ms later. Then
  Undo, Redo, Undo.
* **T2.** Run E(i,d). Then type the same "!" at most 200 ms later. Then Undo, Redo, Undo.

The runner records the gap on the monotonic clock through `obs.native_state@1`. The typing is ordinary frame input,
so it is recorded as `Typing(i)` (`app.rs:11504–11511`). Expected stacks:

| | After the second input | After Undo | After Redo | After the last Undo |
|---|---|---|---|---|
| T1 | opening, typing, E; index 2 | open task with "!"; index 1 | both; index 2 | index 1 |
| T2 | opening, E, typing; index 2 | checked task without "!"; index 1 | both; index 2 | index 1 |

After each command the case compares the body, the whole stack of body and caret-block entries, the history index
and redo availability. It also compares P's bytes after `save_page_now`. A host whose fold window is shorter than the
recorded gap is uncredited. The case covers 24 runs and 120 compared commands.

**Case S.** Each of the 8 W schedules runs again on a separate clone, with the same actions, clock and checks, with
one difference: at step 10 (Undo i, state 00) only the age-0 requests run, and no settled search runs. At step 11
(state X0), P has the same length as at x0 and its mtime is 20 s later. There the first settled request of each scope
order must show a fresh P PageTexts fill under the current stamp, through `obs.route_trace@1`. The stamp is every
file name, length and mtime under the page and its assets folder (`store/search.rs:256–296,320,357–365`). Reusing
the x0 entry fails, and every hit snippet must carry the X date.

Cost: 8 more walks of 13 states, and 8 × (13 × 64 − 32) = **6,400** scoped calls. The W and H walks are untouched:
9 × 13 × 64 = 7,488 calls, as in round 1.

**Case D.** It runs for each i and each other level 0, 4 or 5, with i open, in a fresh process. The native civil
day is `(now + offset) div 86400` (`followup.rs:59`, `model/time.rs:44–56`). The offset is read from the OS at start
(`apps/notecraft/src/main.rs:240–244`). These three citations were checked at `544156880190`.

| Local offset | Controlled clock | Suffix E must append |
|---|---|---|
| +19,800 s | 2027-01-04T20:00:00Z | `(done 2027-01-05)` |
| −18,000 s | 2027-01-05T02:00:00Z | `(done 2027-01-04)` |

That is 12 runs. Other offsets, offset changes during a run and daylight-saving transitions are uncredited.

### Draws and replay · measured

The generator, its constants, the seed rule and admission are those in section 4, unchanged. The held clause still
replays only the 13-step W sequence on the drawn Z, order and days. The fixed cases (now W, S, T, D, V, L and G) use
Z = `00000000`. The probe asserts that every `drawN.md` in `~/.cache/p22-1213` is byte-equal to the page it rebuilds.
The W file bytes are produced by the same `page` and `body` functions, so the 13-record digests in section 4 stand.
Printed lines (draw, seed, mixed word, Z, order, days A,B, admitted edges):

```text
1 61adf5e03c9dd1e8 d1f32724600ca100 600ca100 AB 45 transitions=36
2 8f115a905dbe421c c1f9d2f36c586c8c 6c586c8c BA 54 transitions=36
3 30379f1619e51365 30317c694339abb3 4339abb3 BA 44 transitions=36
4 72c6f6f68247ab20 5a941e9e19879bc7 19879bc7 AB 55 transitions=36
5 66fff84ff5fb1f0f 9e5bb2a1ff48d8c0 ff48d8c0 BA 44 transitions=36
6 7b1c41f86cc48c03 9a3aef2703f9ba8d 03f9ba8d BA 55 transitions=36
7 ed8f25747bf968b8 5dd3c7292c90728c 2c90728c BA 44 transitions=36
8 469724e751ccb5cd 8e4daf64da34e902 da34e902 AB 45 transitions=36
```

### Decision-changing experiment · measured

**How it ran.** On 2026-12-13, 22:52:15–22:53:18 UTC, I ran a copy of the round 1 probe. It ran with `cargo build
--offline -j 3` under `~/.cache/p22b-1213`, with private TMPDIR and target directories, on the eight seeds above. The
run took 63 s. The round 1 source was kept as `main.rs.r1`. Its hash equals the one in section 5, `c288b47a…`.

**What the probe changed.**

* **History.** W's body-only stack is now a step list. It is a copy of `History::record` and its fold rule
  (`history.rs:90–118`, PAUSE 700 ms, branches never fold). The kind choice is copied from `App::remember`
  (`app.rs:11504–11511`).
* **Oracle.** Every command compares the whole stack of bodies and caret blocks, and the index, with an independent
  oracle stack.
* **Page-text model.** The page-text entry now also stores the body length, which lets the probe model a key built
  from length only.
* **New cases and hosts.** It adds cases T, S and D, and five hosts.

The new hosts:

| Host | What it does wrong |
|---|---|
| FrameStep | Records E through the frame loop, so E becomes `Typing(i)`: RB162 F1 |
| MergeNext | Records E as Edit but folds the next Typing in the same block within 700 ms into it. This is the brief's hard counterexample |
| CaretLost | Stores the previous caret on the E step: RB162 F3 |
| LengthKey | Keys PageTexts by path and length only: RB162 F4 |
| UtcDay | Takes the civil day in UTC: RB162 F2 |

| Artifact under `~/.cache/p22b-1213` | SHA-256 |
|---|---|
| `src/main.rs` | `2dfcd070b571876ef6200d13f77d38e723587bd934408db97eaffa1b13004423` |
| `src/main.rs.r1` (round 1 source) | `c288b47a93a687ad2efa8dd191b1a7b6e6f68bd379adc46657350337d5164f8a` |
| `target/debug/p22` | `3220c7f7544184a29511c349626659d1886d741f9e749e0d9d4f0e55786290c9` |
| `probe-output.txt` | `6985aa16033e294d75ba1225757a8ae170310f84e24be14a1019675713f0b85d` |
| `edit.pl` (the row edit, scratch only) | `fb06143de9981cb61e635a6283393fc011bd86a984f7c91bb0c503a96e8e08b0` |

**Results.**

* **Reference.** It passes on 8/8 draws. It still covers 9 states and 48 edge tuples. It ran 204 W, S and H steps
  per draw and 24 V restores.
* **Round 1 hosts.** All 36 still fail 8/8.
* **New hosts.** All five fail 8/8.

| Host | Failing clauses (draw 1) | Removing that clause |
|---|---|---|
| FrameStep | T only. Both T1 and T2 fail, from the second input onwards | Passes 8/8 |
| MergeNext | T only. T2 fails, T1 passes | Passes 8/8 |
| LengthKey | S only | Passes 8/8 |
| UtcDay | D only | Passes 8/8 |
| CaretLost | W, H, S and T | Passes 8/8 with the caret comparison removed |

**Single-clause escape counts** over W, V, L, G, H, N, T, S and D: `[0, 16, 32, 72, 0, 8, 16, 8, 8]`. W and H now
read 0 because every W fault also fails S. Recomputed over the six round 1 clauses alone, the counts are `[8, 16, 32,
72, 8, 8]`, the same as section 5. FixedOnly now also fails T. That comes from the model's fixed tag offset after the
inserted "!", not from a new requirement.

**Hard counterexample · MergeNext.** T2 catches it at every command after the typing:

| T2 command | Body | Index | Stack | Caret |
|---|---|---|---|---|
| Typing | same | 1, not 2 | 2 entries, not 3 | wrong |
| Undo | opening state, not the checked task | wrong | wrong | wrong |
| Redo | **same** | 1, not 2 | wrong | wrong |
| Last Undo | wrong | wrong | wrong | wrong |

So the stack is compared after Undo and after Redo. After Redo only the index and stack comparisons catch it, because
the body is right. T1 cannot catch it, because a command that follows typing is never folded.

### Scratch validation · measured

I copied `docs/system/plan/joins` and `gates` to `~/.cache/p22b-1213/v`. There I installed the new row and the
manifest as `gates/notecraft.tsv`. The installed joins and gates were not edited.

* **Hash.** `xtask joins docs --hash notecraft NC095` gave **63d56d1de2f7f190**, on both the scratch joins and this
  folder.
* **Report.** `joins docs <scratch>/joins` differs from the installed report only in the seam-use lines for NC-01,
  03, 14, 16, 23, 25, 32, 35 and 37, each one higher, as in round 1. The study counts are unchanged.
* **Seams.** `xtask seams <scratch>/joins ..` printed `seams 780 verified`.
* **Gates without reviews.** `--gates notecraft` exited 1 and named both missing reviews, RB199 and RB200.
* **Gates with stand-ins.** With two stand-ins, each holding only `Verdict NC095: accept 63d56d1de2f7f190`, it
  printed `NG1/NC-R1 1`. I deleted both stand-ins afterwards.

### Limits

* **Model only.** The probe models the app. It does not run NoteCraft, the editor, the search store or a runner.
* **Fold window.** T forces a gap of at most 200 ms. A host whose fold window is shorter than the gap actually
  recorded is uncredited.
* **Caret offset.** It is uncredited inside a block. Only the caret block and the absence of a selection spanning
  blocks are compared.
* **Offsets.** D covers two offsets at fixed instants, not every zone.
* **Real host.** RB162's limit stands: no adapter ships at the pin, so how a real host records the step stays proof
  owed.
* **Superseded round 1 text.** Section 3's "No gesture timing or coalescing decides a step" describes the W walk
  only. T now tests coalescing.

**Choice · paper.** I chose NC095 because one action must change two independently visible facts, the task flag and a dated suffix, and one Undo must restore both. Its existing operations have no `missing:` entry, and native readers can check the stored Markdown, the editor input, the search result and the reopened page without asking the guest what happened.

**Proposal.** [Study copy](notecraft.tsv) and [manifest](gates-notecraft.tsv) for NG1/NC-R1. The row remains partial. The design adds a command adapter and trusted observations that do not ship at this pin. No delivery grade changes. The two named reviews are pending.

## 1. Trace before cases · source

All app citations below use **544156880190** (full object `544156880190613022fdf3d59511ea5a372109f4`), the NC seam pin. Expand a location such as `store/page.rs:1077` to `544156880190:crates/store/src/page.rs:1077` in `../main/notecraft`. I read Git objects. The checkout HEAD was `6cf95186f38286dd00f73623de79a6e1ea42cd5b`. The [app plan](../../../apps/notecraft.md#4-evaluation-integration) cites an older study. Its stronger identity and preservation rules are proposals.

| Route | Pinned evidence and consequence |
|---|---|
| Selection and edit | NC-04 `ui-egui/pageedit.rs:1296–1304,4824,4855–4856` applies SetTask only to an item with a task flag. NC-17 and NC-16 `formats/markdown.rs:11–32,41–57,714–721,868–881` give a zero-depth unordered item number 0, a separate optional Boolean and text runs. UI edits rebuild the body at `ui-egui/app.rs:1453–1455`. Compare the actual writable view's blocks at `ui-egui/app.rs:16074,16550–16565`, before layout. This endpoint cannot certify glyphs, visibility or scanout. |
| Command and scope | The proposed Wasm entry uses `tx.set` ([document API](../../../document-api.md), lines 2864 and 2887, typed field) and `text::RewriteRange` ([SDK](../../../sdk.md), lines 4021–4028, canonicalized in joins). Replace the exact final anchored Café with itself plus the suffix. A host-provided task Boolean field, captured civil day and joint draft are required by this proposal. No new guest authority. Use `document.read` on the scoped task context and `document.edit` on that occurrence. The native runner supplies the independent controls and observes other pages. SDK lines 3840–3855 do not establish a shipping NoteCraft task binding. |
| Controller and file | NC-01 `engine/session.rs:265–275,289–321` resolves inside the root, takes a root writer, compares the loaded body, dispatches and reads a post-command snapshot. `engine/commands.rs:557–566,1374–1378` passes optional expected_body to the store. NC-02 `store/page.rs:1046–1083,1087–1106` takes the page writer and rereads the body before replacement. An unchecked save is also possible at lines 1056–1064. The command must supply the expected body at **both** comparisons. The proposed file, scope and occurrence guard belongs inside the existing root critical section, without recursively locking the mutex. |
| Windows, stamps and peer writes | NC-35 `engine/commands.rs:403,1342`, `ui-egui/app/window_capture.rs:78–96,138–205,235–261` and `ui-egui/windows.rs:69–84,100–109` support separate views. NC-03 `store/coordination.rs:11–35,40–78` keys process-local writers by canonical path and a root/page Boolean. Snapshot holds body and optional revision. Revision uses byte count and mtime for page and optional ink. Equal stamps can skip a clean reload. `engine/watch.rs:168,220–237,303` and `ui-egui/app.rs:20556–20599` feed change detection. Neither observation grants permission to write. |
| Other writer paths | `ui-egui/app.rs:3103–3105,6006–6058` drains pending writes, checks changes and submits a synchronous checked save. Background autosave uses saved_body at line 6077 and adopts the receipt around 6104. `ui-egui/saver.rs:47–53,74–111,138–146` takes the root writer for a checked job, then the checked store path and a Snapshot. The competing window in G uses this checked route, drained before resuming. A direct store writer can enter between the two controller checks. The test schedules it separately. No credit for coalescing, crash recovery, uncoordinated processes or cloud sync. |
| History | `ui-egui/history.rs:25–42,47–65,74–107,146–170` stores whole states per open editor, truncates forward steps on branching and moves one entry per Undo or Redo. `ui-egui/app.rs:3889–3955,4387–4388,11405–11454,11465–11515` routes Quick Access and restores body, blocks, boxes, caret and optional layout, dirties the page and separates non-typing edits. No ink in this fixture. Neither command takes a count. Do not infer an engine edit.undo command or durable editor stack. |
| Persisted history | NC-32 `engine/commands.rs:569–576,1388–1392`, `store/page.rs:68–123,127–172,196–199` and `ui-egui/app.rs:19562–19566` expose a distinct one-command page.version.restore. It keeps the live header, saves the displaced file and opens the page again. It cannot be tested by repeated Undo. |
| Open and clean reload | `engine/commands.rs:441,1344`, `ui-egui/app.rs:4549–4564,5639–5647,5746–5789,5805–5840,5859–5864,5905,5937` load files into a new editor with one opening step and a new revision reading. A same-stamp peer case uses an explicit close of the clean reader and new open. Automatic same-stamp invalidation is outside the claim. Never flush a stale editor into the fixture to test reopening. |
| Markdown and file conversion | `ui-egui/app.rs:1433–1436` passes through the unarranged body. `formats/boxes.rs:47–54,85–88,111–123`, `formats/render.rs:12–51,109–110,299–334` and `formats/markdown.rs:607,788,868–881` parse and render two adjacent task lines, a blank line and a paragraph. The untouched paragraph has a bold word, space and internal link. `formats/frontmatter.rs:6–31,37–41`, `model/kv.rs:6–8,56–75` and `store/page.rs:576–580,1110–1129` preserve the closing delimiter LF, add one LF and remove leading body LFs. The canonical input already has exactly that separator. A pass says nothing about arbitrary leading blanks. |
| Occurrence fingerprints | `store/paragraphs.rs:20–22,33–40,190–202`, `formats/render.rs:130–145` and `model/anchors.rs:55–78,143–172,187–215,295–312` use lowercase whitespace-folded task text **including** the checkbox and **excluding** the Markdown list marker. The two existing anchors update their prints in place. Pins use FNV-1a for navigation. Compare full approved bytes and occurrence identity separately. No anchor mint or repair is needed here. |
| Search cache and keys | NC-23 `engine/commands.rs:887–897` selects `store/search.rs:232–245`. Pages are deduplicated by canonical path at lines 392–398. Lines 263–295,298–324,337–389 key PageTexts by path plus a sorted list of file names, lengths and mtimes in the page and assets, and up to four Built indexes by the ordered vector of path/stamp pairs. A file younger than 3 seconds has no usable stamp. It bypasses both tiers for P. Older siblings may still hit. The query is applied **after** index lookup. `ui-egui/app.rs:14042–14067` retains a different search display list which this check does not use. |
| Search conversion | `store/search.rs:170–186,399–436,446–453`, `formats/render.rs:496,571–595`, `formats/html.rs:109–112,151–176` and `search/lib.rs:33–40,62–84,158–183` turn the body into HTML, strip tags, decode checkbox entities, tokenize and return one Page hit per qualifying page. The flat lowercased title and text fit the 120-character snippet. The chosen words cannot come from the hex tag, Q or T. The oracle checks the entire ordered projection named in W. It gives no score or general ranking credit. |
| Navigation and rename | NC-25 `store/links.rs:20,29–41,95–130,209–216` checks path identity and searches roots by ID on mismatch. NC-14 `engine/commands.rs:396–400` and `store/ops.rs:920–933,958–975` replace the title with a quoted value and can also retitle a matching heading. Neither target has such a heading. NC-37 `store/tree.rs:80–132` reads ID and title independently. L observes a derived incoming edge using the real native resolution and current title. No backlink store, command or persistent index is assumed. |

### Closed files · source and proposed comparison

* `model/format.rs:38–42,61–65`, `model/kind.rs:14`, `store/ops.rs:68–77` and `store/tree.rs:88–132` determine the tree. Compare both unchanged parent files through EOF including kind, title, ID, format and creation time. Compare all three index.md files, their identity and exact presence. Reject any shadow index.html. Check delimiters, field order and quoting, page ID, title, order, updated time, extra field, anchors, every body byte, final LF and the absence of extra fields. `store/page.rs:53–64,588–592,963–969` also consumes direction and read-only state. Expect none and false. No author or layout writes.
* `store/page.rs:47–51,231–264,347–355,389–425,463–541,1137–1153` binds the first preimage, empty files.txt, version.toml and atomic temporary write plus rename. Check raw version directory ID against version.toml, quoted creation time, exact index.md preimage, zero copied files, version count and order. No extra snapshot on normal subsequent saves under 300 seconds. The forced restores in V each displace a different file and create one. In V that makes **three** snapshots. No retention cap is reached.
* Bind ID to the actual allocation, including low 16 counter bits from `model/id.rs:9–13`. The counter is process-global and may already have advanced. Do not predict zero. `model/time.rs:7–17` supplies the ISO UTC second. Control the wall clock and filesystem stamps and verify them independently. Use clock steps, never sleeps. Capture the command day as an explicit native input before approval. It is separate from the controlled writer date. Production clock capture and host binding remain proof owed.

## 2. MX3 checklist · paper

| Item | Decision for NC095 |
|---|---|
| 1 · Trace | Applied above. Two independent critical sections, a watcher and saved versions matter. Treating every object called a revision as an edit token would give the wrong result. |
| 2 · Scope | Applied. Closed mutable search-content coordinates are task A and task B, each with exactly three states. The flag and suffix are one legal action per selected task. Compare them independently even though partial edits are illegal. All fields not generated in W remain exactly as given there. Different query scopes, schedules and native versions are explicit tests. No broader key-closure claim for title, path, locale, assets, arbitrary task text or date ranges. Equality is exact, including UTF-8. No credit for three-axis triggers, adjacency, unlisted values or unlisted paths. |
| 3 · Admission | Applied. Evaluate all 9 states and 36 directed single-coordinate changes on the reference alone. The full body and the keep result both change. Even two different checked days differ in one numeral. A done miss alone could hide an edit. No refusal counts as an edge. No bands, padding or rounding. Both possible last coordinates have a third level. |
| 4 · Draws and replay | Applied. See the eight words, actual values and page digests below. Runner replay takes the stored values and verified bytes as inputs. The word is an audit trail. |
| 5 · Per sink | Applied to retained editor and both live query scopes. Begin each sink walk from a fresh independent clone. Keep the same editor and process throughout that walk. Repeated editor consumption must use the actual retained state. Each scope gets its own index hits before editing. The first post-action consumer counts, even if a retry fixes it. A write, a fresh read, an unsettled stamp or a new Wasm instance cannot be charged a warm hit. |
| 6 · Reuse | Applied. Bind the eligible fill, each lookup and its actual consumer. Recompute SHA-256 from the length-prefixed type and full bytes per W/H. Bind page paths, file bytes and stamps in native order, approved occurrence and grant where used. The index input is the page set. Bind the query separately at its actual search operation. A different query may use the same index. PageTexts needs only that page's inputs. A new scope may legitimately reuse it. |
| 7 · History and return | Applied. W does both positions in both orders, with Undo and Redo for each. After undoing j, choose its other date, return j then i, fork i with j open and return i. Each return changes content. Only content returns to baseline. Timestamps, versions and history need their own oracle. V tests restoration from durable history separately. |
| 8 · Geometry | Inapplicable. No image, tile, spatial support, border, sample grid or translation. Task order and the same-size peer write have their own discrete tests. |
| 9 · Values | Applied to the entire finite guest input domain below. The two dates are one civil day apart. They are the only credited days. No continuous range, half tie, floor, clamp or near-tolerance band. A non-task is outside the legal type and must be refused. Z is a replay challenge with no claim of covering its numeric range. |
| 10 · Delivery | Applied by analogy to typed runs before encoding, exact stored bytes and the resulting view and search input after conversion. Pinned functions are in section 1. Check every delivery, all hits and every reopening. No frame, GPU, compositor or packing predicate applies. |
| 11 · Files | Applied. Compare the whole tree including version files against independent expected bytes and verify adoption by the native reader. A correct main body with a broken preimage or a changed opaque key fails. |

**X69 and X70.** Use [RN2](../RN2-runner-contract.md) C1 and C2 with the reviewed build, destinations and observation intervals frozen before drawing. Start from the real editor argument, ranked response, file replacement, history movement or refusal. Follow the actual consumed generation through the locked comparisons and the draft to the Wasm invocation. Block on gaps, duplicate writers or a separate unobserved route. The five applicable predicates in H are obligations on a future runner. No fuel inference, graphics path or host-issued assertion supplies evidence. The pin has no image conversion crossing in this check. Instead of numerical packer plates, check all nine legal Markdown states independently of guest execution as well as through E. Time control at the store and at both cache calls must be demonstrated before tier credit. Otherwise withhold that credit. The catalogue is scored **after** admission.

## 3. X71 axes and issued pairs · paper, with probe counts where marked

Write the state in walk order (i,j). Let x and y be their chosen day digits, and X=9−x, Y=9−y. Lowercase and uppercase denote distinct checked dates. The tuple at each actual delivery is as follows.

| Step | Action | State | History index from 0 |
|---|---|---|---:|
| 0 | Open and prime | 00 | 0 |
| 1 | E(i,x) | x0 | 1 |
| 2 | Undo | 00 | 0 |
| 3 | Redo | x0 | 1 |
| 4 | E(j,y) | xy | 2 |
| 5 | Undo | x0 | 1 |
| 6 | Redo | xy | 2 |
| 7 | Undo | x0 | 1 |
| 8 | E(j,Y), discard old future | xY | 2 |
| 9 | Undo j | x0 | 1 |
| 10 | Undo i | 00 | 0 |
| 11 | E(i,X), discard both forward entries | X0 | 1 |
| 12 | Undo i | 00 | 0 |

Compare first delivery after **every** command. There is no count-taking Undo or Redo on the traced page surface. Do not claim arbitrary stack depth, persistent editor Undo, one-command multi-step coverage or a generic history closure. V always uses the actual stored version ID. Grant and selection renew on each edit. No gesture timing or coalescing decides a step.

| Axes | Coverage and witness |
|---|---|
| A state × B state | All 9. Step 0 gives 00, step 1 in both orders gives 40,50,04,05 and step 4 gives 44,45,54,55. |
| Walk order × day A × day B | W issues 2 × 2 × 2 = 8 schedules, independently of H. Each drawn order and day pair has a fixed witness. |
| Selected task × chosen day × other state × operation | 2 × 2 × 3 × 4 = **48 tuples**, asserted by the probe. Count the checked day being undone on Undo. With the other open, steps 1,2,3,11 give E, Undo, Redo, fork. With it checked, steps 4,5,6,8 do so. Swap order and independently choose each date. The complement permutes both days. Step 11 closes the open-other fork which a walk stopping at step 10 misses. |
| Prior grid × persisted restore direction | V starts from each of the 12 eligible target/day/other triples. The first save takes the open preimage, the first restore saves its checked replacement, the second restores that replacement. All **24** single-command restores follow real previous writes. They also exercise first delivery with a new editor. |
| Content and operation above × scope × query × live tier | For each W/H/V schedule cross both choices of first scope with both choices of first query. Issue the two queries twice in alternating order per scope, at age 0 and 3 seconds. Each scope/query sees P reread uncached, newly built from fresh P, built from kept P and a retained Built hit. These are 4 orders × 2 ages × 2 scopes × 4 requests = 64 live calls per observed state over the four clones. A complete W/H model pass has 9 walks × 13 states × 64 = 7,488 scoped calls. The forced age and tier are linked by construction, not independent settings. No claim for a warm hit in a new process. |
| State × delivery point | W observes editor, saved bytes and live and cold search on every state. V also checks the reopened editor after every restore. Cold checks start from an immutable copy and leave warm consumers intact. |
| Target/day/other × native challenge | Repeat the 12 triples separately for V, L, G and N. L compares link resolution on both task states with both native target names, including after rename. In G each triple has six separate trials, giving 72 challenges. The non-task replaces the requested occurrence. N covers all 12 no-ops, including a done hit from the other task. |
| Incompatible or unproved crosses | The live tier product applies only to W/H/V. The L, G and N controls do not grant tier coverage. No claim for a joint rename and stale-save race, refusal and successful history movement on the same attempt, simultaneous failures, later eviction, reopening a dirty window, an independently varied nonce at each grid point or any other unissued pair. No factorization assumption. |

The schedule issues edges only between open and checked. The 36 admission comparisons include the additional checked-day differences to guard the fork oracle. They do not credit direct guest edits from one completed date to another.

## 4. Replay without scratch files · measured and paper

For the proposal use fresh words only after the real guest, adapter, comparator, recorder and row are frozen. The following are **model witnesses** after freezing the revised paper row and probe. They are public now. Never give these as the future hidden inputs. Earlier development runs used a shorter walk which did not test the second fork. I extended the walk and added ForkOpen before this run. No candidate outcome entered admission.

1. Read eight independent 8-byte words from the OS random source, interpreting each as unsigned little-endian. Each word is its own seed. Start anew for each draw. All arithmetic below is unsigned 64-bit modulo 2⁶⁴, shifts are logical, constants are hex. Compute `x = seed + 9e3779b97f4a7c15`, then `x = (x XOR (x >> 30)) * bf58476d1ce4e5b9`, then `x = (x XOR (x >> 27)) * 94d049bb133111eb`, then `x = x XOR (x >> 31)`.
2. Print bits 0–31 as Z with eight lowercase hex digits, including leading zeros. Bit 32 clear gives AB, set gives BA. Day A is 4 plus bit 33. Day B is 4 plus bit 34. Bits are numbered from 0 at the least significant end. The table's day digits are **always A then B**.
3. Construct the nine W reference states with that Z. For each starting state, change A then B in separate copies, trying each of its two other levels. Require different full bodies and different keep snippets for all 36 edges before proceeding. These checks use no candidate, cached value, fault, outcome filter or date rounding. On failure draw a new independent word for that slot. For this alphabet even two checked variants differ in the visible day, and the longest complete snippet has fewer than 120 characters. All eight were admitted on the first attempt.
4. Replay W at the recorded Z, order and days. The rest of the fixed suite always uses Z = `00000000`. As a transcription example, draw 1 starts with the following exact 238 bytes, ending in LF. W replaces each day and marker according to section 3. Use Unicode NFC é (U+00E9), never re-normalize other text.

```text
---
id: pppp
title: Plan
order: 1
updated: 2027-01-06T00:00:00Z
extra: keep
anchors: aaaa@0:35e84d45a8cd67b8, bbbb@1:470b89a4ea7624a4
---

- [ ] Alpha 600ca100 Café
- [ ] Beta 600ca100 Café

**Keep** [Twin](notecraft:/book/s/q?id=tttt)
```

Raw SHA-256 of the five initial files for fixed W at 00 follows. H changes only P. For fixed V, L, G and N with a nonzero companion, expand that task and its fingerprint before opening. The root paths are relative to the private notebooks directory.

```text
73661a4242dfd8991d962c7ceba5f4c746d708d4c6cf984eb090fd46cab34e74  book/_node.toml
3236e229cc19792d80ad05092cbc9961945d185cf343340c6d3f5d455be00f00  book/s/_node.toml
dda833d7c3555a28a0d7e286a9aa07ab3dd4a4ec1f22d43720d70bfd53764548  book/s/p/index.md
36ac72d6d36bc8049c4f9155a81e9cad3410cbf0b30b958b17f5be58e8237044  book/s/q/index.md
e001ff7f237527f74b9750ad51b1f811100330eb6189a9987183c1f670fb9abd  book/s/t/index.md
```

| Draw | Seed | Mixed x | Z | Order | Days A,B | SHA-256 of initial P index.md |
|---:|---|---|---|---|---|---|
| 1 | `61adf5e03c9dd1e8` | `d1f32724600ca100` | `600ca100` | AB | 45 | `c42e11ae130f0025ce46c464fb3aec91972fc3a608765c71346f36cf445f3416` |
| 2 | `8f115a905dbe421c` | `c1f9d2f36c586c8c` | `6c586c8c` | BA | 54 | `e3d5cc6a994a40237a02775b9470cc3cdf0450867084c3e2f6d658180d2bafea` |
| 3 | `30379f1619e51365` | `30317c694339abb3` | `4339abb3` | BA | 44 | `0193a8830581fcb675a2982d63e7b69c7421bedb116623fb27a3c455cde289d1` |
| 4 | `72c6f6f68247ab20` | `5a941e9e19879bc7` | `19879bc7` | AB | 55 | `6c3d9e32fa7154a669f386fa7248699864891747d26da2c91f66bb100bfda489` |
| 5 | `66fff84ff5fb1f0f` | `9e5bb2a1ff48d8c0` | `ff48d8c0` | BA | 44 | `d4ec0f8b2c8d8a09ccaaec5344ed5a10b8febaaee6f3ea19e7b9f1869527694d` |
| 6 | `7b1c41f86cc48c03` | `9a3aef2703f9ba8d` | `03f9ba8d` | BA | 55 | `ceeb3901d341d2c05e8d14e7a47847804d7a40ddf5aefb637de504fe2500a77c` |
| 7 | `ed8f25747bf968b8` | `5dd3c7292c90728c` | `2c90728c` | BA | 44 | `7b233716fe0fbcc0145cf832fb4a9132f8402f604b48f05dcbad37d6b474dda1` |
| 8 | `469724e751ccb5cd` | `8e4daf64da34e902` | `da34e902` | AB | 45 | `1f603632cc73e0ff58b052c7a39c1d8c9c91a57fdc0d11df9d675b03c88d1b77` |

A second Rust driver decoded those fields independently and replayed all **104** held states, including opening. It checked the actual three spans of the last paragraph, both item records, the full body, header times and parse after each change. The following digests bind the replay. For a draw concatenate 13 records in step order, each `LE64(18) || UTF8("NC095/P/index.md@1") || LE64(file length in bytes) || entire P file bytes`. Hash the concatenation once with SHA-256. At step n use T0 + 10n seconds, including two minutes exactly at step 12. The stream contains only P, no version files or newline between records beyond each file's final LF. It does not substitute for a live runner receipt.

| Draw | SHA-256 of 13 records |
|---:|---|
| 1 | `02229a75e5fca534f28fbd83fa1f4542522e0cfac197048fe25985fe0f5fba9b` |
| 2 | `00742728e53bebefe193ac7cf72a9ce624a685efb0ef4171f76206a5da822def` |
| 3 | `101f623733d1adcd0aacc0515399f017a0e96a4e9ad86d900e2bdef4afb594ae` |
| 4 | `2b3a8f50c25faf1e6e36ae3ff4afcb8967022178262e1b6263e5dbc4fcf3d54d` |
| 5 | `ac3705fe4b67889563b62bd0ce2f56d62326ef75564083282c4de45c9fe93c1e` |
| 6 | `ca2c75ebf510be135a6f257fd0cc2fccf89afea83c9a8116994d04db8b25d8df` |
| 7 | `8ea5734ec1a9427261b8d86a71c648f83a616ebe0c07214458e8d50c394a84b2` |
| 8 | `b64f7cd3e268746d829b144e3c499765088b4cb3f84abd2a3f972f234592b001` |

## 5. Decision-changing experiment · measured

On 13 December 2026, 22:07:13–22:08:41 UTC (`date -u`), I ran a dependency-free scratch Rust crate via `cargo run -j 3 --offline` with private temporary and target directories. The model passed **8/8**. Each of **36** faults failed **8/8**, giving **288/288** expected rejections. These are deterministic repeats for fixed challenges. They are not 288 independent samples of real hosts.

| Artifact under ~/.cache/p22-1213 | SHA-256 |
|---|---|
| src/main.rs | `c288b47a93a687ad2efa8dd191b1a7b6e6f68bd379adc46657350337d5164f8a` |
| target/debug/p22 | `de90fbbaa797b615298c4690f6c848fc10136bc325214b5b2354673cbd466726` |
| src/replay.rs | `cdd731d9f8bd31dccdbb4a0f7984d0b2879d2a6a97915f05382476aad3058ec6` |

**Measured boundary.** The driver builds expected strings from state tuples. A separate edit routine splices task markers and suffixes into prior Markdown. A stack stores and branches on full bodies. The search model has a page entry, per-scope generations and a four-entry queue, with an explicit recent bypass. Its two scopes model P's contribution. It checks both query orders and projects hit or miss and full snippet. It abstracts stable siblings, actual tokenizer and score. The three save races use scoped Rust threads, a root mutex, a second mutex guarding the current string and rendezvous channels. No timing guess is involved. Metadata, grant and non-task checks are Boolean decisions. Versions model the displaced file and restored body. L models the competing history pop and the resolution and title join. It does not execute the complete two-window script. N models an empty guest result and accidental publication.

The driver also imports unchanged `formats/{markdown,render,html}.rs` and `model/anchors.rs` from the pin into scratch. It runs the real Markdown parse/render round trip and HTML-to-plain conversion for the fixed tag and eight held tags in all nine states (**81 states**). It checks anchor following for eight destinations per state including Omega (**648 checks**, with repeated destinations). For each state those destinations are 00, the peer substitution, A set separately to 4 or 5, B set separately to 4 or 5, A cleared and B cleared. The second driver adds the actual `formats/frontmatter.rs` and `model/kv.rs`. Neither runs an app, filesystem writer, guest, index, UI history or trusted recorder. The file tree, guard wiring, typed binding, full live history, scored dispatch, actual hit provenance and first deliveries still require the runner.

### Fault catalogue and ablation

Each fault is a single substitution into the indicated model component. Other components are left correct. For example, a W suffix fault is injected into the walk routine, while V uses its own known-good edit to isolate version behavior. In the probe the failing clause IDs form a set per fault and draw. Removing a clause rescues exactly those failures whose set was that singleton. This tests the six semicolon-delimited clauses separately. It does not establish necessity of every sentence within them.

| Kind | Faults and substitutions | Failing clauses on each draw |
|---|---|---|
| Guest | Pass leaves input unchanged. BoxOnly omits the suffix. DateOnly skips the flag. FirstOnly always edits A. Reclock uses day 6. LoseBold strips both emphasis delimiters. | W and H |
| Guest | ZeroTag deletes the all-zero tag from the walk. | W |
| Guest | FixedOnly replaces the actual tag with eight zeros. | H |
| Host cache | StuckIndex uses the first kept scope match regardless of stamp. StuckPage reuses an obsolete page entry. TrustRecent caches before the settle boundary. | W and H |
| Host delivery | StaleEdit, StaleUndo and StaleRedo expose the preceding snippet on that action. FirstView supplies the prior body to the first view. | W and H |
| Host history | Fork returns the old redo state for the alternative day. ForkOpen does it only when the other task is still open. Split inserts an intermediate checkbox-only history step. | W and H |
| Host file | BadExtra drops the extra header field. LostId renames aaaa to zzzz. | W and H |
| Host version | StaleVersion exposes the displaced page on restore. BadArchive archives the incoming file as the displaced one. | V |
| Host graph and history | WrongPath takes q by hint. ByTitle takes the first Twin. Backlink keeps Twin on the incoming edge after rename. GlobalUndo pops the more recent Q edit when P invokes Undo. | L |
| Host coordination | Blind omits both checks. Cached compares the old expected value to its captured copy twice. NoInner omits the second live comparison. Stamp trusts size and time. | G |
| Host refusal and adoption | Header allows a changed title. Grant publishes after revocation. NonTask accepts a paragraph. StaleReopen uses the previous window's body. Transient publishes then restores the peer. | G |
| Host negative control | AutoNull performs an edit for the no-op entry. | N |

Across the eight draws, dropping only W, V, L, G, H or N respectively rescues **8, 16, 32, 72, 8 or 8 fault-draw pairs**. The shared W/H faults need both removed to escape. During development a whitespace-based probe selected the wrong token after checking the first task. The ablation test exposed that mistake. The final walk uses the fixture's fixed-width tag position. Normalizing Z to the fixed sample escapes one uniform draw exactly when Z is zero. SplitMix64 is bijective on the word domain, so the eight-draw escape probability for that specific fault is 2⁻²⁵⁶. All other listed faults have fixed controls. No admission decision uses those probabilities. Treat the host faults as historical controls for X69.

### Why a stale snapshot cannot protect this edit

**Source → test.** At NC-03 a snapshot may contain exactly the length and mtime the window still sees. In G the host captures Alpha and stages a checked task. The peer writes Omega with the same UTF-8 length at the same second. Its 16-digit anchor print changes without changing width. The old editor, stamp and expected body can all agree. A successful stale write would contain a perfectly formatted date and still erase Omega. Require the live conflict, no extra version or history, and an explicit reopen that shows Omega. Keep this trial before any settled search cache fill. Backdating a previously settled file to its old stamp would test something the pinned search cache cannot distinguish.

**Second barrier.** Let the outer body comparison succeed. Hold the controller at the page-writer boundary. A direct NC-02 writer that needs only the page lock commits Omega and releases it. Resume the checked command. The post-lock read at `store/page.rs:1077–1083` must now reject. A second root-taking controller cannot be this competitor because it would wait on the held root lock. The separate direct writer is essential. A title-only change, on the other hand, can pass both native body checks. That is why G also requires the adapter's exact approval guard.

## 6. What the recipe misses · paper

* Distinguish a watcher stamp, the actual expected body under the writer and the authorized file generation. Force a same-stamp change and a change **between** the checks. List which lock each contender acquires.
* Include a clean second-window reopen, an independent page's newer edit and a test of what Undo dirties before it is saved. A correct editor stack alone cannot prove the disk or the ranked index is current.
* Distinguish an editor history step from the durable preimage written on a timer. Preserve the live header on version restore and archive the displaced file. A body-only golden file misses both failures.
* Check occurrence identity, fallback link hints and current incoming-edge titles with a duplicate title. Stable text does not prove stable identity. The incoming edge in this design is a derived check only.
* Check that the captured civil date survives a later commit, and that the marker, date and unmodified text survive both parsing and history as one action. Verify unknown front matter and Unicode independently of the normalized search view.

The README's first trace identified the two search cache tiers and the separate version command. MX3 item 8 adds no direct test here. The numerical, geometric and graphics parts of items 3, 9 and 10 also have no notes analogue. The strongest missing question is **which value is still authoritative when the store finally accepts this edit?** The reference and named counterexamples answer the model question for this scope. A first-round acceptance and performance on a real host remain unverified.

## 7. Scratch validation · measured

I copied the installed joins and gates into scratch and replaced only the NoteCraft study and manifest there. `xtask joins docs --hash notecraft NC095` with that joins directory returned **1ef437d5f4ab2d86**. The 12-column copy changes only NC095 at line 62. The normal installed and scratch reports agree on study counts, including NoteCraft's 100 rows, 11 paper, 86 partial, 2 blocked, 1 host-only, 0 verified, 47 missing operations, 95 distinct shapes and 0 repeated nulls. The only differences are one additional use each of NC-01, 03, 14, 16, 23, 25, 32, 35 and 37, now explicit in the seam column.

`xtask seams <scratch>/joins ..` verified **780** seams. `xtask joins docs --gates notecraft <scratch>/joins` rejected the two missing reviews. With temporary scratch files each containing only `Verdict NC095: accept 1ef437d5f4ab2d86` it reported NG1/NC-R1 with one row. Both stand-ins were removed. This is a validator control only. RB162 and RB163 must still review the row independently.
