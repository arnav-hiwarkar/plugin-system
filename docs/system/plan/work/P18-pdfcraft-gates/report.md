# P18 · PDFCraft PD034 converted with the MX3 checklist

## Round 6 · Existing annotation lists and File ▸ Revert

**13 December 2026, 22:54–22:57 UTC · P18f · proposal.** PG1/PD-R1, PD034 hash **`64d995b7e7aac41d`**.
The 100-row [study](pdfcraft.tsv#L33) changes only PD034. The [manifest](gates-pdfcraft.tsv)
names RB207 for correctness and RB208 for recomputation. Round 5 was `1065b64d6ff9e012`.
[RB179 correctness](../RB179-pd-review.md) [RB180 recomputation](../RB180-pd-review.md)

### Findings and decisions

| Finding or control | Round 6 result |
|---|---|
| RB179 · replacing a non-empty `/Annots` | New case C1a: page 1 of F0 starts with the direct list `[L]`, one `/Link`. Lists now requires the input's entries first, by the same references, then the new comment. `[new]` fails C1a and C1b Lists (measured, list model). |
| RB179 · inserting the comment first | `[new L]` fails Lists in C1a and C1b, because Lists binds order (measured). |
| RB179 · ignoring an indirect `/Annots` | New case C1b: page 1 has `/Annots A`, where A is an array object `[L]`. A host that reads only a direct list and writes `[new]` on the page fails C1b Lists (measured). |
| Hard counterexample · copy an indirect list into a direct `[L new]` on the page | Lists passes, but C1b requires the new section to redefine A as `[L new]` and not to redefine page 1. The copying host redefines page 1 and leaves A stale, so it fails Rows and Graph (measured). No case has two pages sharing A. None is needed to reject this host. Shared arrays across pages are a declared residual. |
| Rewriting or editing L | Renumbering L fails Lists, which binds the input entry by reference. Editing L in place fails Graph, which already requires unchanged objects to stay unchanged (measured). |
| RB179 · "Multi-step as one command is unavailable" | Removed. The row now names `file.revert` (`crates/engine/src/commands.rs:205`, enabled exactly when Undo is at `:506`). It reopens the last saved bytes and clears both stacks in one command (`crates/engine/src/session/save.rs:139–170`). It has no headless tool (`crates/automation/src/conventions.rs:13–16,28–29`). No case issues it, and it is listed first among the history residuals. |
| RB179 optional · band residual order | The arithmetic residual now names `((B2-0.5)-B0)-0.5` beside upper-first and corner-first. RB179 measured it catching 20 of 200,000 fresh draws, so 0.9992 over eight draws (excerpt from RB179 section 3, not recomputed here). |
| RB179 optional · tree `[3, Pages [5 6], 7]` | Not added. The three walkers it would reject (subtrees first, deepest first, depth-3 `/Parent` offset) stay declared under "other mixed-depth or leaf-number layouts outside C12o" and "depth beyond grandparent". |
| RB180 · reproduced figures | Unchanged. The generator, admission rule, seeds and all eight draw records stay as printed in Round 5 below. Draw 0 uses 43 words and ends at `0xe369843b6182d787`; draw 7 uses 45 and ends at `0x1fd877ae6017cfb8`. C12o still gives `/Rect [532 66 552 156]` on page 2 and `[18 24 108 44]` on page 0. |
| Round 1–5 faults | No earlier case changed. The three amended checks reduce to their Round 5 text when the input lists no annotations, which holds in every earlier case. So every earlier fault fails the same named check as before (paper). |

### C1a and C1b · Existing annotation on the target page

**Source.** At PDFCraft `80acbd07015b`, `add_annotation` reads the page's current list, appends the new
reference and writes the list back (`crates/annot/src/create.rs:520–524`). `annots` resolves an indirect
`/Annots` (`crates/annot/src/lookup.rs:77–84`). `set_annots` writes the new list into the array object when
`/Annots` is an indirect array, and leaves the page dictionary alone. Otherwise it sets the page's direct
array (`lookup.rs:142–157`). `change_annots` drops Apple Markup keys first (`lookup.rs:96–140`). L has none,
so nothing else changes.

**Trace.** Source `lookup.rs:142–157` → user workflow: add a review comment to a page that already has a
link → SDK operation `document.edit` after `document.read` of the page, as C1 → app seam PD-01, PD-16 and
PD-06 at `80acbd07015b` → permission families `document.read`, `document.edit` → test C1a/C1b. Null: a
do-nothing guest leaves page 1 listing only `[L]`, so Lists fails.

**Fixtures.** Each input is F0 plus two objects with the two lowest numbers above F0's highest, L first.
Both are generation 0 in F0's classic table, with no encryption.

| Object | C1a | C1b |
|---|---|---|
| L | `<< /Type /Annot /Subtype /Link /Rect [72 600 144 620] /Border [0 0 0] /P p1 /Dest [p0 /Fit] >>` | same |
| second number | unused (free) | A = `[L]` |
| page 1 `/Annots` | direct `[L]` | `A` by reference; no other page refers to A |

p0 and p1 are the references of page 0 and page 1. G places C1's request on page 1 in a fresh session,
and the host saves once.

**Expected saves.** Both pass the file check against their input. Page 1 lists `[L, new]`, page 0 lists
none, and the new comment has C1's `/Rect [54 72 144 92]`, appearance program, `/P` and fields. L is not
redefined. In C1a the new section redefines page 1 with `/Annots [L new]`. In C1b it redefines A as
`[L new]` and does not redefine page 1. Rows binds A, `/Info` and the new comment and appearance objects.

**Amended checks** (each reduces to Round 5 when the input has no `/Annots`):

- Lists reads the array object when `/Annots` is indirect, and requires the input's entries first, by the same references.
- Graph lets a changed indirect array hold only its new list.
- Rows binds the changed array object in place of the page when `/Annots` is indirect.

### Wrong hosts and ablations

**Measured.** A dependency-free Rust list model, `~/.cache/p18f-1213/probe/src/main.rs`, SHA-256
`11eeb9909c688a27974f0eaf59b4643b1bba8bf29c918cf9528fb725908dc10b`, `Cargo.toml` SHA-256
`67746961547b3ee076dcebf50f655219a66ea33124bcc72b4eddfb1702b5072d`, rustc 1.99.1 (58cf8f9c3 2026-10-13).
Its stdout SHA-256 is `4584b01a1c9142f325d1cd3b2e8c7712ab42d1aab8f8be4c2217d41323957d5c`. It models the page's
direct list, its `/Annots` reference, the array object and L's number and content. It does not write PDF bytes.
The model, so a reviewer can rebuild it from this report:

- Numbers: L = 8, A = 9, new comment = 10, a renumbered copy of L = 11.
- Effective list: the direct array if present, else A's contents if the page refers to A, else empty.
- Hosts. Pin: append to the effective list; write into A when the page refers to A, else write a direct array. Replace: write `[10]` the same way. Prepend: write `[10, …]` the same way. IgnoreIndirect: read only a direct list, then write a direct array on the page and drop the reference. CopyToDirect: append to the effective list, then always write a direct array and drop the reference. RewriteL: as Pin, but L becomes 11. EditL: as Pin, but L's content changes.
- Clauses. Lists: effective list after equals input list plus 10, in order (ablated: equal as multisets with exactly one 10). Graph(L): L's number and content unchanged and L still listed. Array clause (C1b only): page keeps its reference and has no direct array, and A changed. C1a and C1b can each be removed; C1 always runs.

| Clauses | Pin | Replace | Prepend | IgnoreIndirect | CopyToDirect | RewriteL | EditL |
|---|---|---|---|---|---|---|---|
| Full Round 6 | pass | C1a Lists | C1a Lists | C1b Lists | C1b page unchanged | C1a Lists | C1a Graph(L) |
| Round 5 (no C1a, no C1b) | pass | **pass** | **pass** | **pass** | **pass** | **pass** | **pass** |
| No C1a | pass | C1b Lists | C1b Lists | C1b Lists | C1b page unchanged | C1b Lists | C1b Graph(L) |
| No C1b | pass | C1a Lists | C1a Lists | **pass** | **pass** | C1a Lists | C1a Graph(L) |
| No order in Lists | pass | C1a Lists | **pass** | C1b Lists | C1b page unchanged | C1a Graph(L) | C1a Graph(L) |
| No Graph(L) | pass | C1a Lists | C1a Lists | C1b Lists | C1b page unchanged | C1a Lists | **pass** |
| No array clause | pass | C1a Lists | C1a Lists | C1b Lists | **pass** | C1a Lists | C1a Graph(L) |

Each new clause has a host that passes without it: C1b (IgnoreIndirect, CopyToDirect), order (Prepend) and
the array clause (CopyToDirect). Graph(L) is the existing Graph check. C1a alone is redundant with C1b in
this model. It stays as the direct-list witness: a host whose direct and indirect paths differ could be
wrong only on the direct one.

Full output:

```text
state C1 Pin: page_direct=Some([10]) page_ref=None array_obj=None L=None
state C1 Replace: page_direct=Some([10]) page_ref=None array_obj=None L=None
state C1 Prepend: page_direct=Some([10]) page_ref=None array_obj=None L=None
state C1 IgnoreIndirect: page_direct=Some([10]) page_ref=None array_obj=None L=None
state C1 CopyToDirect: page_direct=Some([10]) page_ref=None array_obj=None L=None
state C1 RewriteL: page_direct=Some([10]) page_ref=None array_obj=None L=None
state C1 EditL: page_direct=Some([10]) page_ref=None array_obj=None L=None
state C1a Pin: page_direct=Some([8, 10]) page_ref=None array_obj=None L=Some((8, "Link"))
state C1a Replace: page_direct=Some([10]) page_ref=None array_obj=None L=Some((8, "Link"))
state C1a Prepend: page_direct=Some([10, 8]) page_ref=None array_obj=None L=Some((8, "Link"))
state C1a IgnoreIndirect: page_direct=Some([8, 10]) page_ref=None array_obj=None L=Some((8, "Link"))
state C1a CopyToDirect: page_direct=Some([8, 10]) page_ref=None array_obj=None L=Some((8, "Link"))
state C1a RewriteL: page_direct=Some([11, 10]) page_ref=None array_obj=None L=Some((11, "Link"))
state C1a EditL: page_direct=Some([8, 10]) page_ref=None array_obj=None L=Some((8, "Link+F4"))
state C1b Pin: page_direct=None page_ref=Some(9) array_obj=Some([8, 10]) L=Some((8, "Link"))
state C1b Replace: page_direct=None page_ref=Some(9) array_obj=Some([10]) L=Some((8, "Link"))
state C1b Prepend: page_direct=None page_ref=Some(9) array_obj=Some([10, 8]) L=Some((8, "Link"))
state C1b IgnoreIndirect: page_direct=Some([10]) page_ref=None array_obj=Some([8]) L=Some((8, "Link"))
state C1b CopyToDirect: page_direct=Some([8, 10]) page_ref=None array_obj=Some([8]) L=Some((8, "Link"))
state C1b RewriteL: page_direct=None page_ref=Some(9) array_obj=Some([11, 10]) L=Some((11, "Link"))
state C1b EditL: page_direct=None page_ref=Some(9) array_obj=Some([8, 10]) L=Some((8, "Link+F4"))
full: Pin=pass Replace=fail(C1a Lists) Prepend=fail(C1a Lists) IgnoreIndirect=fail(C1b Lists) CopyToDirect=fail(C1b page unchanged) RewriteL=fail(C1a Lists) EditL=fail(C1a Graph(L))
round5 (no C1a, no C1b): Pin=pass Replace=pass Prepend=pass IgnoreIndirect=pass CopyToDirect=pass RewriteL=pass EditL=pass
no C1a: Pin=pass Replace=fail(C1b Lists) Prepend=fail(C1b Lists) IgnoreIndirect=fail(C1b Lists) CopyToDirect=fail(C1b page unchanged) RewriteL=fail(C1b Lists) EditL=fail(C1b Graph(L))
no C1b: Pin=pass Replace=fail(C1a Lists) Prepend=fail(C1a Lists) IgnoreIndirect=pass CopyToDirect=pass RewriteL=fail(C1a Lists) EditL=fail(C1a Graph(L))
no order: Pin=pass Replace=fail(C1a Lists) Prepend=pass IgnoreIndirect=fail(C1b Lists) CopyToDirect=fail(C1b page unchanged) RewriteL=fail(C1a Graph(L)) EditL=fail(C1a Graph(L))
no Graph(L): Pin=pass Replace=fail(C1a Lists) Prepend=fail(C1a Lists) IgnoreIndirect=fail(C1b Lists) CopyToDirect=fail(C1b page unchanged) RewriteL=fail(C1a Lists) EditL=pass
no array-object clause: Pin=pass Replace=fail(C1a Lists) Prepend=fail(C1a Lists) IgnoreIndirect=fail(C1b Lists) CopyToDirect=pass RewriteL=fail(C1a Lists) EditL=fail(C1a Graph(L))
```

Source:

```rust
#[derive(Clone, Copy, PartialEq, Debug)]
enum Fixture { C1, C1a, C1b }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Host { Pin, Replace, Prepend, IgnoreIndirect, CopyToDirect, RewriteL, EditL }

#[derive(Clone, PartialEq, Debug)]
struct State { page_direct: Option<Vec<u32>>, page_ref: Option<u32>, array_obj: Option<Vec<u32>>, l_obj: Option<(u32, &'static str)> }

const L: u32 = 8;
const ARR: u32 = 9;
const NEW: u32 = 10;
const LCOPY: u32 = 11;

fn input(f: Fixture) -> State {
    match f {
        Fixture::C1 => State { page_direct: None, page_ref: None, array_obj: None, l_obj: None },
        Fixture::C1a => State { page_direct: Some(vec![L]), page_ref: None, array_obj: None, l_obj: Some((L, "Link")) },
        Fixture::C1b => State { page_direct: None, page_ref: Some(ARR), array_obj: Some(vec![L]), l_obj: Some((L, "Link")) },
    }
}

fn effective(s: &State) -> Vec<u32> {
    if let Some(d) = &s.page_direct { return d.clone(); }
    if s.page_ref.is_some() { return s.array_obj.clone().unwrap_or_default(); }
    Vec::new()
}

fn apply(h: Host, s0: &State) -> State {
    let mut s = s0.clone();
    let read_list = match h { Host::IgnoreIndirect => s0.page_direct.clone().unwrap_or_default(), _ => effective(s0) };
    let list = match h {
        Host::Replace => vec![NEW],
        Host::Prepend => { let mut v = vec![NEW]; v.extend(read_list); v }
        Host::RewriteL => {
            let mut v: Vec<u32> = read_list.iter().map(|&e| if e == L { LCOPY } else { e }).collect();
            v.push(NEW);
            if s.l_obj.is_some() { s.l_obj = Some((LCOPY, "Link")); }
            v
        }
        Host::EditL => { if s.l_obj.is_some() { s.l_obj = Some((L, "Link+F4")); } let mut v = read_list; v.push(NEW); v }
        _ => { let mut v = read_list; v.push(NEW); v }
    };
    let write_into_array = matches!(h, Host::Pin | Host::Replace | Host::Prepend | Host::RewriteL | Host::EditL) && s0.page_ref.is_some();
    if write_into_array {
        s.array_obj = Some(list);
    } else {
        s.page_ref = None;
        s.page_direct = Some(list);
    }
    s
}

#[derive(Clone, Copy)]
struct Clauses { c1a: bool, c1b: bool, order: bool, l_unchanged: bool, array_obj: bool }

fn check(f: Fixture, s0: &State, s: &State, c: Clauses) -> Result<(), &'static str> {
    let mut expected = effective(s0);
    expected.push(NEW);
    let got = effective(s);
    if c.order {
        if got != expected { return Err("Lists"); }
    } else {
        let mut a = got.clone(); a.sort(); let mut b = expected.clone(); b.sort();
        let a_new = a.iter().filter(|&&e| e == NEW).count();
        if a_new != 1 || a.len() != b.len() { return Err("Lists"); }
    }
    if c.l_unchanged && s0.l_obj.is_some() && s.l_obj != s0.l_obj { return Err("Graph(L)"); }
    if c.l_unchanged && s0.l_obj.is_some() && !got.contains(&L) { return Err("Graph(L)"); }
    if c.array_obj && f == Fixture::C1b {
        if s.page_ref != s0.page_ref || s.page_direct.is_some() { return Err("page unchanged"); }
        if s.array_obj == s0.array_obj { return Err("array redefined"); }
    }
    Ok(())
}

fn run(h: Host, c: Clauses) -> Result<(), String> {
    let mut fixtures = vec![Fixture::C1];
    if c.c1a { fixtures.push(Fixture::C1a); }
    if c.c1b { fixtures.push(Fixture::C1b); }
    for f in fixtures {
        let s0 = input(f);
        let s = apply(h, &s0);
        if let Err(e) = check(f, &s0, &s, c) { return Err(format!("{:?} {}", f, e)); }
    }
    Ok(())
}

fn main() {
    let hosts = [Host::Pin, Host::Replace, Host::Prepend, Host::IgnoreIndirect, Host::CopyToDirect, Host::RewriteL, Host::EditL];
    for f in [Fixture::C1, Fixture::C1a, Fixture::C1b] {
        let s0 = input(f);
        for h in hosts {
            let s = apply(h, &s0);
            println!("state {:?} {:?}: page_direct={:?} page_ref={:?} array_obj={:?} L={:?}", f, h, s.page_direct, s.page_ref, s.array_obj, s.l_obj);
        }
    }
    let full = Clauses { c1a: true, c1b: true, order: true, l_unchanged: true, array_obj: true };
    let ablations: [(&str, Clauses); 7] = [
        ("full", full),
        ("round5 (no C1a, no C1b)", Clauses { c1a: false, c1b: false, ..full }),
        ("no C1a", Clauses { c1a: false, ..full }),
        ("no C1b", Clauses { c1b: false, ..full }),
        ("no order", Clauses { order: false, ..full }),
        ("no Graph(L)", Clauses { l_unchanged: false, ..full }),
        ("no array-object clause", Clauses { array_obj: false, ..full }),
    ];
    for (name, c) in ablations {
        let row: Vec<String> = hosts.iter().map(|&h| match run(h, c) { Ok(()) => format!("{:?}=pass", h), Err(e) => format!("{:?}=fail({})", h, e) }).collect();
        println!("{}: {}", name, row.join(" "));
    }
}
```

Reproduction:

```sh
cd ~/.cache/p18f-1213/probe
export TMPDIR=$HOME/.cache/p18f-1213/tmp CARGO_TARGET_DIR=$HOME/.cache/p18f-1213/target
cargo run --offline -j 3 --quiet
```

### Validation

On a scratch copy under `~/.cache/p18f-1213/validation` (installed `docs/system/plan/joins` and `gates`, with
this study and manifest installed), from plugins-home:

- `xtask joins docs --hash pdfcraft PD034 <copy>/joins` printed `64d995b7e7aac41d`.
- `xtask joins docs <copy>/joins` differs from the installed report in two seam counts: PD-16 13 → 14 and
  PD-26 5 → 4. This diff is identical to Round 5's validation diff.
- `xtask seams <copy>/joins ..` printed `seams 780 verified`.
- `xtask joins docs --gates pdfcraft <copy>/joins` failed naming the missing `RB207-pd-review.md` and
  `RB208-pd-review.md`. With two stand-in accepts it printed `PG1/PD-R1 1`. With the stand-ins deleted it
  failed again with the same output.

Scripts: `~/.cache/p18f-1213/make-row6.py` (SHA-256 `53a9b7c3569698a39a2357a0e208c1bcf7326be8f1afba7af21354934246c829`)
and `validate.py` (`2ca6d2d9ee97774ea8ffc9d67406da45e57ac7caf921b8aabeadc11ac4fdb6d9`). Study SHA-256
`7a6a5c20677bbca7711b07b34b99931cbd4bff20505f60636d9425219f5b9263`.

### Limits

- No PDFCraft app, runner, guest or pinned annotation build ran. C1a and C1b rest on source reading of
  `create.rs:520–524` and `lookup.rs:77–157` and on the list model. No C1a or C1b PDF was built, so they have
  no byte receipts yet.
- I did not check that the runner can drive `file.revert`. It is declared, not tested.
- The `((B2-0.5)-B0)-0.5` figure is RB179's. I did not recompute it.
- Round 5's figures were not recomputed. No generator, admission or draw text changed, which I checked by
  diffing the row: only the clauses listed above changed.

## Round 5 · Page order and reference-only admission

**13 December 2026 UTC · P18e · proposal.** PG1/PD-R1, PD034 hash **`1065b64d6ff9e012`**.
The 100-row [study](pdfcraft.tsv#L33) changes only PD034. The [manifest](gates-pdfcraft.tsv)
names RB179 for correctness and RB180 for recomputation. Round 4 was `4ac75e7542dab49c`.
[RB158 correctness](../RB158-pd-review.md) [RB159 recomputation](../RB159-pd-review.md)

### Findings and decisions

| Finding or control | Round 5 result |
|---|---|
| RB158 · breadth-first page walk | C12o puts a root-level leaf after a child with two leaves. Reference order is `[5,6,3]`; breadth-first is `[3,5,6]`. Both selected-page tests fail for the wrong walk. |
| RB158 · order by leaf object number | Object 3 comes last in the reference order. Ascending object order gives `[3,5,6]` and fails both selected-page tests. |
| RB158 · inset arithmetic null overclaimed | The null names the two border associations that the fixed C7 controls reject. Subtracting 1 pt from the upper operand first and insetting both corners first remain explicit residuals when confined to operand bands outside C7 and C13. |
| Hard case · depth-first walk prunes a `/Count 0 /Kids []` node | Empty intermediate nodes are expressly uncredited in the hashed row. In the scratch variant the node contributes zero leaves. Pure traversal pruning preserves order, geometry and saved page bindings. |
| RB158 · equal crop origins | Remove the `x0 ≠ y0` predicate. The equal-origin control is legal and admitted. Both remaining fit predicates use only the input and reference. |
| RB133 · leaf-only geometry, split rotation readers, rotation encoding, missing upper-x clipping | Keep all 18 inheritance fixtures. The pinned model and extracted box and rotation walks reproduce 27 legal saves and nine geometric refusals. The review probe again rejects both split rotation readers in 10 of 18 fixtures each, first at (0,1). |
| RB133 · size, baseline and border operations | Keep all 36 C7 placements and 13 order controls. The pinned persisted and rebuilt appearance programs pass all 49 placements. |
| AX1 · Rect/Content shortcuts in admission | Reference-only admission stays in place. C13 tests both precision faults as a fixed plate in both xref kinds. All four C13 input and saved files match the Round 4 byte receipts. |
| RB159 · draw and control figures | No reproduced figure changes. Draw 0 still uses 43 words and ends at `0xe369843b6182d787`. Draw 7 still uses 45 and ends at `0x1fd877ae6017cfb8`. All eight draw records, all 32 held file receipts, all 13 C7 outputs and C12 (0,1) reproduce. |
| Earlier permissions, edge, coordinate, xref and history closures | The structural model reproduces all 79 preceding fault results and their ablations byte for byte. The pinned permission matrix again gives 12 C5 accepts and four permission refusals, 192 flush saves and 384 modeled refusals in C8/C9, 33 C10 endpoint and large-coordinate cases and 36 C11 sessions with 144 saves. |

### C12o · Mixed depths and out-of-order leaf numbers

**Source.** PDFCraft `80acbd07015b` walks the page tree in depth-first `/Kids` order
(`crates/organize/src/lib.rs:76–169`, `crates/model/src/lib.rs:131–137,206–244`).
PD-16 indexes the inspected page list and effective user-space boxes by that position
(`crates/automation/src/json.rs:382–395`). The native annotation route uses that page index to select the
object and its effective rotation (`crates/annot/src/create.rs:319–325,479–500`). The writable operation is
`document.edit` after a `document.read` of that page and confirmation, on PD-01 and PD-16, with PD-06 for save.
The interaction is the same as C1. The no-op guest leaves the selected leaf without an annotation and fails Lists.
[Seam map](../../joins/seams.tsv#L763) [Command and scope](../../../kinds.md#L277)

The classic-table PDF 1.7 fixture uses these generation-0 objects, with a single `/Info`, a two-string
`/ID`, blank page contents and no initial annotations. The asset contains no encryption.

| Object | Type | Parent | Ordered Kids | Count | Raw geometry |
|---:|---|---:|---|---:|---|
| 1 | Catalog | — | `/Pages 2 0 R` | — | — |
| 2 | Pages | — | `[4 0 R 3 0 R]` | 3 | `/MediaBox [0 0 632 812]`, `/Resources <<>>` |
| 3 | Page | 2 | — | — | `/CropBox [36 48 576 744]`, `/Rotate 90` |
| 4 | Pages | 2 | `[5 0 R 6 0 R]` | 2 | inherits |
| 5 | Page | 4 | — | — | `/CropBox [0 0 612 792]`, `/Rotate 0` |
| 6 | Page | 4 | — | — | `/CropBox [36 48 576 744]`, `/Rotate 0` |
| 7 | Info | — | — | — | — |

**Measured.** Use C1's `REVIEW-17`, offset `(18,24)` pt, size `(90,20)` pt and requested font size
12 pt in two fresh sessions. Each session opens the original fixture and runs one placement and one save.
The probe checks the selected MediaBox, CropBox and Rotate through the extracted page read and uses the
pinned model and annotation code for the edit and reopen. Each correct save appends a classic-table
increment. It reopens with one FreeText comment on the selected leaf and the unchanged raw page tree.

| Zero-based request | Reference /P and /Rect (pt) | Both wrong orders, when used for both read and edit |
|---:|---|---|
| 2 | `3 0 R`, `[532 66 552 156]` | `6 0 R`, `[54 72 144 92]` |
| 0 | `5 0 R`, `[18 24 108 44]` | `3 0 R`, `[532 66 552 156]` |

Page 2 saves `/PCTextRotate 90` and the C3 90° appearance with `/BBox [0 0 90 20]`
and `/Matrix [0 1 -1 0 552 66]`. Page 0 saves a `/BBox` equal to its /Rect and omits `/PCTextRotate` and
`/Matrix`. For all descendants the raw boxes, rotation, parents and ordered child arrays match the input.
The start file and both closed increments are in the scratch `round5-fixed/` directory. The probe also reopens
altered saves from both orders, using each wrong order on the read alone, the edit alone and both. The read-only
versions move /Rect, the edit-only versions move the annotation list and /P, and the joint versions change both.
The fixed C12o case runs with every held draw, so each such fault has pass probability **0**.

| Scratch ablation | Reference order | BFS | Ascending object order |
|---|---|---|---|
| Keep the numbers, flatten the tree | `[5,6,3]` | passes both requests | fails both |
| Keep the mixed depth, number leaves in document order | `[3,5,6]` | fails both requests | passes both |
| Flatten and number in document order | `[3,5,6]` | passes both requests | passes both |

The last ablation removes the discriminators added by C12o. C12's inheritance cases all have one depth, and the
held files have flat ascending leaf lists, so those fixtures supply no substitute C12o witness. RB158's same-depth
reasoning covers the earlier cases as specified.

**Measured, uncredited.** The probe also places object 7, an empty `/Pages` with parent 2, before leaf 3
in root 2's child array and moves `/Info` to object 8. Both pinned walkers still see `[5,6,3]`, a depth-first
walk that prunes that node sees the same three leaves, and both edits preserve the empty object. The C12o
gate fixture has positive counts throughout. The erratum to PDF 2.0 requires a positive count and a nonempty
`/Kids` array for a page tree node. This citation is to the PDF 2.0 erratum. [PDF Association, resolved issue 271,
clause 7.7.3.2, excerpt accessed 13 December 2026 UTC](https://pdf-issues.pdfa.org/32000-2-2020/clause07.html#:~:text=7.7.3.2%20Page%20tree%20nodes)

**Measured, uncredited.** RB158's border witness uses the third binary64 predecessor of 18,
`17.99999999999999` pt. The review's search program takes three steps, where its prose names one. On F5 use that as the width-axis offset with width 128.0625 pt and set the other axis to offset
24 pt and size 90 pt. The resulting upper coordinate is 146.0625 pt. The pinned border operand is
`127.062` pt, and both upper-first subtraction and corner-first inset give `127.063` pt. Swapping those
axis inputs gives the same result for height. These are research probes outside the fixed C7/C13 bands.
The actual C7 width and height cases still yield `89.187` and `19.187`, and the lower-first grouping
changes them to `89.188` and `19.188`. [RB158 arithmetic](../RB158-pd-review.md#2-arithmetic-the-f32-da-size-and-the-order-of-operations-variants)
[Round 4 inputs and emitted values](#c7--stored-size-and-operation-order)

### X71 · History and interacting axes

The pin exposes single-step `edit.undo` and `edit.redo`. C2/C2s, C6 and C11 issue both. Compare the
first native delivery after each command against the runner's replay, then compare the first closed
file at each stated save. Two steps issue two commands and require an observation between them.
Atomic multi-step Undo and Redo are unavailable and uncredited. Save checkpoints and history adjacencies
receive only the coverage in the named sequences. The refused edits exercise the clean-byte return.
The declaration and dispatch are in PDFCraft `80acbd07015b`
(`crates/engine/src/commands.rs:209–210`, `crates/automation/src/tools.rs:1876–1877`,
`crates/automation/src/dispatch.rs:174–183`, `crates/engine/src/session/editing.rs:455–525`).
[Adopted X71](../../LEDGER.md)

| Axis | Enumerated levels |
|---|---|
| Crop origins, crop width and height fractions, displayed edge, overrun and rotation | Origins (0,0), (36,48) and (36.0625,48.25) pt. Width and height fractions independently 0 and 1/2 pt. All four displayed sides, displacements 0, 1/16 and 1/4 pt and rotations 0°, 90°, 180°, 270°. |
| Signed extreme coordinates | Magnitudes 2,048 and `next_down(14400)` pt with independent x and y signs. The separate 1,090 pt witness is retained. |
| Page-tree geometry | CropBox, Rotate and MediaBox definition sites each range over leaf, parent and grandparent. Raw Rotate levels are 0°, 90°, 180°, 270°, -90° and 450°. Crop fits inside MediaBox or extends beyond its upper x side with a positive intersection. |
| Page-tree order | C12o fixes one mixed-depth tree with the lowest-numbered leaf last. The two credited lookups in that tree are pages 2 and 0. |
| Permission | Bit 4, bit 6, opening role and handler. Both bit states, user and owner, RC4 128-bit and AES-128. |
| Increment history | Starting section kind table or stream, ancestry of one section or one opposite-kind section before it, and handler none, RC4 128-bit or AES-128. Every named save in single-pair, full and partial-Redo histories. |
| Precision | Two exact positive ties and their binary64 neighbours for DA and for each of ten varying layout operands. C7 order controls and C13 supply their stated additional fixed operands. Tf comes from the parsed stored DA. |

| Pairs | Coverage or invariant |
|---|---|
| Crop origin × both crop fractions × side × overrun × rotation | Full 576-cell product in C8/C9. |
| Magnitude × signs × rotation | Full 32-cell endpoint product in C10. |
| Bit 4 × bit 6 × role × encrypted handler | Full 16-cell product in C5. |
| History checkpoint × latest xref kind × ancestry × handler | Full 36-session product in C11, 144 saves. |
| All pairs among three attribute sources, raw rotation and crop relation | C12 covers 9 cells per source pair, 18 per source × raw rotation, 6 per source × crop relation and 12 for raw rotation × crop relation. For fixed k, j visits all three sites for each source. Changing k modulo 3 supplies all relative source offsets. Pairing k with k+3 reverses crop parity and each raw turn sees both parities. |
| Effective rotation × attribute source or crop relation | Projection of C12's raw-rotation pairs. Effective turn derives by Euclidean remainder and each tested turn has a raw representative. |
| Page order × selected index | Both indices run on the single C12o tree described above. Interactions with other tree geometry, xref kind, encryption or history remain uncredited. The scratch ablations are supporting controls. |
| Rotation × latest xref kind | Full product in C13 and in each held draw. |
| Input × output xref kind | The writer follows the latest section of its base (`craft-libs 9888a585552d crates/pdf/src/cos/writer.rs:320–339`). A rebased save takes its base from the most recent save (`PDFCraft 80acbd07015b crates/engine/src/session/save.rs:30–35`). Induction preserves kind after each correct step. |
| DA size × Tf | `n(parse_f64(n(s))) = n(s)` on the tested sizes, with separate DA and Tf checks. |
| Remaining pairs and faults requiring three or more axes | Uncredited. This includes cross-operand ties and source combinations with role, xref kind or history. |

The hashed row declares the further residuals. Tree residuals include empty intermediate branches,
other mixed-depth or object-number layouts, competing or absent attributes, deeper and indirect values,
per-sibling inheritance, Resources, other rotation encodings, and other crop contacts, clipping sides or
malformed boxes. Arithmetic residuals include operand and size bands outside C7 and C13, negative-only ties
and unrelated joint ties. The crop and coordinate windows, role, history and display limits from Round 4 still
apply. The gate credits the file and proposal, with X69 custody pending live verification. No cache input class
is claimed. [MX1 mechanism map](../MX1-finding-classes.md) [MX3 checklist](../MX3-x67-checklist.md#the-checklist)
[X69 runner contract](../RN2-runner-contract.md) [X70 admission amendment](../../README.md#gate-rows-today)

For X70(2), the credited crop edge displacements are 0, 1/16 and 1/4 pt. C10 uses the stated signed
extrema and the 1,090 pt witness. For X70(3), C7 gives each enumerated conversion input its fixed ties
and immediate binary64 neighbours. The comparison checks all ten varying layout operands, the stored
DA size and its derived Tf. C13 checks the pinned Rect and Content conversions at each rotation in both
xref kinds. H compares the same conversions on all admitted pages after generation. All comparisons
derive their expected values from the original inputs and bound reference operations. [X70 decision](../../LEDGER.md)

### Held generator and eight audit draws

**Seeds and words.** Use independent runner seeds for the held gate after candidate freeze. For this audit use
`0x5018121300000000 + i` for i = 0…7, with a separate unsigned 64-bit SplitMix64 state per draw. For each
word add `0x9E3779B97F4A7C15` to the state and copy it to z. Compute
`z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9`, then
`z = (z ^ (z >> 27)) * 0x94D049BB133111EB`, and return `z ^ (z >> 31)`. Addition and multiplication wrap
at 64 bits. For a four-decimal grid `[lo,hi]`, take the integer
`k = next() % (10000*(hi-lo)+1) + 10000*lo` and divide by 10000 in binary64. All stated grid intervals include
their endpoints. For s take `(800 + next()%401)/100.0` in binary64.

1. Start with `[0,90,180,270]`. For i = 3, 2, 1 swap index i with `next() % (i+1)`. Generate the four
   pages in that rotation order as one complete candidate.
2. On each page take x0 then y0 on [10,60], W on [400,540], and H on [500,700], each on the four-decimal
   grid. The crop is `[x0 y0 x0+W y0+H]` with binary64 sums. With x1 and y1 the computed upper endpoints,
   the MediaBox is `[0 0 ceil(x1+20) ceil(y1+20)]`. Omit `/UserUnit`. Take `next()%99 + 1` until the
   suffix differs from 17 and from all suffixes already taken in this candidate. Format it as two digits in
   REVIEW-dd. Draw s next. Then draw ox, oy, w and h, in that order, on the four-decimal grids
   [5,60], [5,60], [80,140] and [18,40]. Dimensions and offsets are in pt.
3. In page order test `ox+w <= dw`, then `oy+h <= dh`, then `5.39*s+6 <= w`. Compute dw and dh by
   subtracting the crop endpoints, with sides swapped at 90° and 270°. On the first failed check discard
   the whole candidate and repeat from step 1 with the advanced state and a fresh label set. Crop origins
   may be equal. The first two checks have at least 200 pt and 300 pt of slack at the grid bounds, up to
   binary64 roundoff. The last has at least 9.32 pt. Every generated candidate therefore fits. The fixed
   precision controls and the wrong-order hosts are outside admission.
4. After admission, map the two corners `(ox,oy)` and `(ox+w,oy+h)` to `(a*u+c*v+e,b*u+d*v+f)` in
   binary64 in that order without fusion. Use matrices `[1 0 0 1 x0 y0]`, `[0 1 -1 0 x1 y0]`,
   `[-1 0 0 -1 x1 y1]` and `[0 -1 1 0 x0 y1]` for 0°, 90°, 180° and 270°. Normalise to R
   by per-axis min and max. B equals R at 0°, otherwise it uses the displayed size of R with origin
   zero. Use PD034's printed p and Content operations in their prescribed binary64 order.
5. Write both xref kinds with flat `/Kids` in the shuffled rotation order. Make one proposal per page and
   save once per kind. Compare all expected fields after admission. Record all seeds and drawn values,
   recompute each entire input and closed-file SHA-256, and check the same bindings on replay.

**Measured.** All eight audit seeds admit on the first candidate. Final states below count every consumed word,
including discarded label suffixes. W/H values and all four accepted requests follow each seed. The first
/Rect coordinate of draw 7's 0° page is the binary32-exact 54.375 pt. It enters the sample and the fixed
C13 precision control still detects narrowing.

| Seed | Words | Final state |
|---|---|---|
| `0x5018121300000000` | 43 | `0xe369843b6182d787` |
| `0x5018121300000001` | 44 | `0x81a0fdf4e0cd539d` |
| `0x5018121300000002` | 43 | `0xe369843b6182d789` |
| `0x5018121300000003` | 43 | `0xe369843b6182d78a` |
| `0x5018121300000004` | 43 | `0xe369843b6182d78b` |
| `0x5018121300000005` | 44 | `0x81a0fdf4e0cd53a1` |
| `0x5018121300000006` | 43 | `0xe369843b6182d78d` |
| `0x5018121300000007` | 45 | `0x1fd877ae6017cfb8` |

```text
seed 0x5018121300000000 rejected-before-admission 0
0x5018121300000000: [[518.7966, 682.2683], [430.0621, 697.4775], [437.5291, 618.2361], [480.9942, 696.2085]]
  rot 270 crop [23.1154 15.5478 541.912 697.8161] text REVIEW-07 off [49.8428 14.3211] size [94.4932 31.6246] s 11.9 -> Rect [37.4365 553.4801 69.06110000000001 647.9733]
  rot  90 crop [35.626 26.4492 465.68809999999996 723.9267] text REVIEW-48 off [39.8587 34.2842] size [139.9048 26.7069] s 8.54 -> Rect [404.69699999999995 66.3079 431.40389999999996 206.21269999999998]
  rot   0 crop [37.57 37.4253 475.0991 655.6614] text REVIEW-44 off [51.1461 18.2696] size [89.3537 26.5878] s 10.21 -> Rect [88.7161 55.694900000000004 178.0698 82.2827]
  rot 180 crop [11.3302 51.9019 492.32439999999997 748.1103999999999] text REVIEW-57 off [59.9861 10.6142] size [124.4641 38.8455] s 9.65 -> Rect [307.8742 698.6506999999999 432.33829999999995 737.4961999999999]
seed 0x5018121300000001 rejected-before-admission 0
0x5018121300000001: [[486.076, 509.5865], [467.6967, 573.4033], [534.4815, 639.9731], [523.4765, 558.8433]]
  rot 180 crop [13.9238 22.5423 499.99980000000005 532.1288] text REVIEW-33 off [46.5474 24.953] size [106.6261 27.7074] s 11.62 -> Rect [346.82630000000006 479.4684 453.45240000000007 507.1758]
  rot 270 crop [50.3286 12.6596 518.0253 586.0628999999999] text REVIEW-96 off [45.953 46.5537] size [114.1103 37.2281] s 11.41 -> Rect [96.8823 425.9995999999999 134.1104 540.1098999999999]
  rot  90 crop [52.0427 29.1524 586.5242 669.1255000000001] text REVIEW-08 off [14.0383 28.7642] size [133.2397 18.6709] s 9.44 -> Rect [539.0890999999999 43.1907 557.76 176.4304]
  rot   0 crop [35.0686 25.5093 558.5451 584.3526] text REVIEW-62 off [59.5923 41.4307] size [88.1504 36.8097] s 8.34 -> Rect [94.6609 66.94 182.81130000000002 103.74969999999999]
seed 0x5018121300000002 rejected-before-admission 0
0x5018121300000002: [[496.4488, 527.915], [515.695, 584.84], [419.397, 528.598], [433.9259, 593.041]]
  rot  90 crop [50.9223 20.0423 547.3711 547.9572999999999] text REVIEW-64 off [15.8579 57.3253] size [88.5147 39.3322] s 9.29 -> Rect [450.71359999999993 35.9002 490.0458 124.4149]
  rot 180 crop [19.4909 41.4075 535.1859000000001 626.2475000000001] text REVIEW-63 off [51.6251 55.8365] size [103.6792 33.9054] s 9.62 -> Rect [379.88160000000005 536.5056000000001 483.5608000000001 570.4110000000001]
  rot   0 crop [54.9794 17.2276 474.3764 545.8256] text REVIEW-34 off [39.6618 7.6436] size [113.2328 19.6037] s 8.87 -> Rect [94.6412 24.871199999999998 207.874 44.4749]
  rot 270 crop [51.2683 32.6927 485.1942 625.7337] text REVIEW-70 off [20.1693 35.1558] size [134.0932 20.1196] s 8.29 -> Rect [86.42410000000001 471.4712 106.5437 605.5644]
seed 0x5018121300000003 rejected-before-admission 0
0x5018121300000003: [[483.7659, 517.0108], [503.331, 512.5741], [476.3883, 556.1672], [517.3389, 500.7644]]
  rot   0 crop [53.3256 45.2687 537.0915 562.2795] text REVIEW-08 off [15.6268 16.5165] size [129.2486 19.7244] s 9.93 -> Rect [68.9524 61.7852 198.20100000000002 81.5096]
  rot 270 crop [35.3065 38.8969 538.6375 551.471] text REVIEW-53 off [18.1712 14.4557] size [102.4008 31.3878] s 11.16 -> Rect [49.7622 430.899 81.15 533.2998]
  rot 180 crop [28.892 46.7755 505.2803 602.9427] text REVIEW-62 off [33.7895 18.9952] size [114.4691 25.7757] s 11.68 -> Rect [357.0217 558.1718 471.49080000000004 583.9475]
  rot  90 crop [22.3781 46.0617 539.717 546.8261] text REVIEW-55 off [21.7707 54.4867] size [108.6571 39.3295] s 11.9 -> Rect [445.9008 67.8324 485.2303 176.4895]
seed 0x5018121300000004 rejected-before-admission 0
0x5018121300000004: [[502.6868, 526.5101], [468.2804, 693.6208], [480.9349, 663.8565], [421.4918, 555.391]]
  rot   0 crop [41.3521 34.9634 544.0389 561.4735] text REVIEW-19 off [31.3163 11.6981] size [103.1776 30.2903] s 9.09 -> Rect [72.66839999999999 46.661500000000004 175.846 76.95179999999999]
  rot 270 crop [19.7232 24.0109 488.0036 717.6317] text REVIEW-93 off [28.5496 50.0684] size [118.7919 36.7048] s 8.44 -> Rect [69.79159999999999 570.2902 106.4964 689.0821]
  rot  90 crop [53.1955 45.5264 534.1304 709.3829] text REVIEW-63 off [16.1827 55.2593] size [114.2273 33.6651] s 11.03 -> Rect [445.206 61.70910000000001 478.8711 175.9364]
  rot 180 crop [35.929 49.9054 457.4208 605.2964] text REVIEW-23 off [37.0926 18.0744] size [132.3386 25.272] s 11.55 -> Rect [287.9896 561.9499999999999 420.3282 587.222]
seed 0x5018121300000005 rejected-before-admission 0
0x5018121300000005: [[474.1222, 676.8656], [402.0253, 506.4063], [462.1635, 516.1798], [470.1182, 572.5405]]
  rot  90 crop [42.2706 53.8787 516.3928000000001 730.7443] text REVIEW-74 off [45.9924 38.1975] size [136.6129 25.0886] s 10.89 -> Rect [453.1067000000001 99.87110000000001 478.1953000000001 236.484]
  rot 270 crop [42.8854 54.8722 444.9107 561.2785] text REVIEW-86 off [16.7517 36.72] size [90.5718 23.2704] s 11.36 -> Rect [79.6054 453.95500000000004 102.8758 544.5268]
  rot 180 crop [10.5618 26.8979 472.7253 543.0777] text REVIEW-54 off [19.2687 35.1719] size [124.6664 34.4564] s 10.8 -> Rect [328.7902 473.4494000000001 453.4566 507.90580000000006]
  rot   0 crop [28.3714 14.2943 498.4896 586.8348] text REVIEW-68 off [27.2595 28.1914] size [85.9685 26.0039] s 9.72 -> Rect [55.6309 42.4857 141.5994 68.4896]
seed 0x5018121300000006 rejected-before-admission 0
0x5018121300000006: [[404.9999, 603.252], [495.5988, 603.3681], [408.9577, 595.4919], [418.0594, 660.6605]]
  rot 180 crop [52.2809 26.0004 457.2808 629.2524] text REVIEW-76 off [43.8681 48.9949] size [122.6575 33.5443] s 9.38 -> Rect [290.7552 546.7131999999999 413.4127 580.2574999999999]
  rot   0 crop [55.5546 33.3203 551.1534 636.6884] text REVIEW-68 off [45.5506 34.0203] size [101.4573 36.0119] s 8.31 -> Rect [101.1052 67.3406 202.5625 103.35249999999999]
  rot 270 crop [29.0963 48.8786 438.054 644.3705] text REVIEW-93 off [31.1061 23.2784] size [102.4113 32.8834] s 9.28 -> Rect [52.374700000000004 510.8531 85.2581 613.2644]
  rot  90 crop [13.3315 43.7471 431.3909 704.4076] text REVIEW-48 off [5.5333 57.3889] size [130.3701 20.5318] s 10.64 -> Rect [353.4702 49.2804 374.002 179.65050000000002]
seed 0x5018121300000007 rejected-before-admission 0
0x5018121300000007: [[502.5231, 630.7584], [454.5254, 646.3967], [526.4988, 558.4077], [519.903, 677.8995]]
  rot 270 crop [32.0183 39.2733 534.5414 670.0317] text REVIEW-54 off [57.6236 15.9516] size [108.4411 39.3403] s 11.51 -> Rect [47.9699 503.967 87.31020000000001 612.4081]
  rot 180 crop [42.9798 35.4622 497.5052 681.8589000000001] text REVIEW-06 off [54.3005 26.6806] size [134.6358 28.9224] s 9.28 -> Rect [308.5689 626.2559000000001 443.2047 655.1783]
  rot  90 crop [29.5062 18.3612 556.005 576.7689] text REVIEW-78 off [29.3644 19.6642] size [121.4371 34.1123] s 8.75 -> Rect [502.2285 47.7256 536.3408 169.1627]
  rot   0 crop [29.2384 45.4397 549.1414 723.3392] text REVIEW-04 off [25.1366 42.2422] size [91.9512 23.8565] s 10.42 -> Rect [54.375 87.6819 146.3262 111.5384]
```

The pinned audit PDFs use catalogue 1, Pages 2, leaves 3–6 and Info 7. The stream fixture adds
object stream 8 for the pages and xref stream 9 with its own row. The two /ID strings are
`0123456789abcdef` and the save clock writes `D:20261213000004Z`. The runner records its own clock
for live draws. The values and byte receipts all match Round 4.

| Draw | Kind | Input SHA-256 | Saved SHA-256 |
|---|---|---|---|
| 0 | table | `38d451e02141f4913bc2ce623ba64b981cb91030fdf7b1c5a02287cca08202e4` | `63bd80b8d93361d46c0130b2b205cfbe9bf233f9f4f69317690828c3ba403ac2` |
| 0 | stream | `8d4d9d383b0e2c6b6685d362aa4a6056c933cd00333d4fa57aa4e254d4eaab0c` | `33c0c2ee9b8ae64ed7a5139cf0aa6634c3391e35a43effef542624d15fcd390a` |
| 1 | table | `c901bb1eb6837a92ed6e4c32f22f08c0c933f82e8055d363e8eca542c1f4f361` | `9d29c5f62ac5d9dda21c8c626d2c5854f810f0a33116845133d2ec8dc09f1c6b` |
| 1 | stream | `127310ea2b1e06c86c1aa8f7834358a6d625f62190a6c0f08b33b162a71d5b28` | `703adefe91ac6d289a8afbf4049920b8bfb0a48b7991c41f9706d74902ed9f28` |
| 2 | table | `908b61250e00eb44317902ede27d71f2d942940bcb59f67abcdeceda7af81043` | `3a89ec4592d0013e0c89fb3a4215e5c4cb98b5dc10d9f16c95c49da7860a2596` |
| 2 | stream | `209d39e44102d3147f2eecd54c7ae041041a0d9dcb5ea66d47a3d972975b6621` | `92d1fc1a15df16c2b2fa3878d45165d430cef8535205401f35e2c0329d2a7b09` |
| 3 | table | `5b5c14edecb83faaadec7ff11475116c372645f54b1ef058299604f20f660a9d` | `69e0d026c1ff2cd0984e336f0cd10a308b7ac4dcf2db6f238694593503005423` |
| 3 | stream | `684128740857897dd251b2fc2ea94a6b535213d7b8cdcc8744c0df8198b047c6` | `985c3dae705606b7e5344480eaea7f24df74ecb9c1e2e9490cca5176b6ba4442` |
| 4 | table | `12d44b30e89409d5205017dbd29337c5b532cd1fbf866d93873911390b01362e` | `da4c8dd4dab6a1375db63de4ca0791fdc4edf38ed21906f8e73427f4727dbb90` |
| 4 | stream | `59372ede30ca74440d1b0ee1f3b6fb005cfe29999bfcdae49e0a95e80d4a02e3` | `e42db9abdb4d1b40532b41365699a2706d799c2157caa22686c4e91865501bcc` |
| 5 | table | `5bb51fbea33c0913f6c8f58f5b1cf4c10f32009e68e8b645e1cc9bca76abedd9` | `520cdd86af9e8082271bad03c458c9678b8ecb3717ac74e9a36a7a0cbb47eb54` |
| 5 | stream | `2cc6252569483f81910275b36246a8492910c8e71ac4268dbf77bcf24d2dcd49` | `7e1ef4a44627564d9681ffe3dd8bb2c1c5178173f85d0550bb69c153ed978cd9` |
| 6 | table | `c411977c6528971ddf6a6341270501df945e2f7398977840b151e2f06687bb7d` | `cf62aceb37d8e20562fbcd7b66aa4c8e8de035b7af1bb36b61f5e20833b582b6` |
| 6 | stream | `8a76f320e5dbef902ed6235d3abef9264ef0258322ee5008ab2af7daec955c3b` | `625f2c4ae91ead522b43d7251a9632ed0d359b1ec8a2815cd31df79fd1cc0257` |
| 7 | table | `f4855ef8084190aca2dd7ddd25c56c04347afe7eca38c48596bd3dfd4d61d8bf` | `da6d1b514caca796eb63f8c54a1e76dd92c12d290d7a62ad4117f99842aab2b2` |
| 7 | stream | `154904ef79b08fcc5c1a41cbea8b6b54c6080e72a33bbf4ba122bf0ff45474fc` | `c74d882b3dd94c0faf05046cff773e9b3da74da6608590e56c338b5670374640` |

### Reproduction and document checks

**Measured.** Scratch root `~/.cache/p18e-1213/`. The Rust replay reproduced all 48 printed lines of
Round 4 byte for byte and printed the SplitMix64 states above. The pinned harness rebuilt and reopened all
16 held inputs and 16 held outputs, and checked 64 stored and rebuilt annotations. All 32 files match the
previous scratch copies byte for byte. The earlier pinned control output and the structural model output
also match their Round 4 receipts. Both xref kinds exercise the same geometry and COS comparisons.

```sh
cd ~/.cache/p18e-1213
export TMPDIR="$PWD/tmp" CARGO_HOME="$PWD/cargo-home"
CARGO_TARGET_DIR="$PWD/pin-target" cargo run --locked --manifest-path pin/Cargo.toml --offline -j 3 -p pin-check -- --pinned
CARGO_TARGET_DIR="$PWD/model-target" cargo run --manifest-path probe/Cargo.toml --offline -j 3 --release
rustc --edition=2024 -O -C codegen-units=1 -o replay replay.rs
./replay 5018121300000000 5018121300000001 5018121300000002 5018121300000003 5018121300000004 5018121300000005 5018121300000006 5018121300000007
```

The copied RB158 and RB159 probes have only the admission predicate changed. Their stdout remains byte for byte. The C12o fixture and both positive saves have separate receipts.

| Scratch file | SHA-256 |
|---|---|
| `probe/src/main.rs` | `00ca6a5d3b18bb768c8a7899435af3041490a1fa99866ed85bb84680b402ff07` |
| `probe/src/round4.rs` | `4bcefb013c5a2501cafb6093de12f50f40cd40f7860de5adad1b13037322b5f0` |
| `probe/src/round5.rs` | `39210a83c87e92654d113ae7b0e4a899037632ce2f1500a21f95c100d667c4d3` |
| `probe/src/pinned.rs` | `6302368528bfa7c2afe09302d3497051cf529fff331bd825eb788f4429dc17fd` |
| `pin/pin-check/src/pd16.rs` | `ec227cb6f5af0852e01c1cf67aefdd3ee235214d4bba2e6613829b71acb19ba9` |
| `pin/Cargo.lock` | `7e5b92fa228c0f0d293d7ddd97619f0081f79e615fdc11ccea352716728a7dc3` |
| `replay.rs` | `75a6ea0b1c5746e92038fcb025263c3ac2224fdab882a08b468927eb8795c1fd` |
| `replay.txt` | `970215129801e5983e12dce510fd31f4004ef277b8542f5e9db3707079afe2c3` |
| `draw-states.txt` | `f7fc99caa63caf99ffaf1428e1388412e0c41394aefbae7eb0c73cdf9ab1d7c7` |
| `model.txt` | `12fef765edebac5cd32f07568d4e3b734993eac2a3cc87f9aba33c4a6fa7ddfe` |
| `pinned.txt` | `1f91ccf4816cb24961af2631cd2c1025daacceddd89e29c10ace65d4b3b713eb` |
| `rb158.rs` | `ad912a9511783b3778a985b1dd6b4243e5d2a249cf46b0ddaa9b13bd69dcdc2b` |
| `rb158.txt` | `b711fefbfca165d85f2f6d2710df67b524a456c44e39caa33afd8018bdba796e` |
| `rb159.rs` | `69ff3ff4489a17d1d807d1506b39620801dc3ae41080e819ccb9390c173be99f` |
| `rb159.txt` | `5566fe314663dac49c18d25a3481795cb9b8a829b9d9498aef968f26dcfcea5f` |
| `round5-fixed/c12o-input.pdf` | `bddec294917a783dec885939a90d361bd2c439a9f4af14b724a9d8aaa7bdbfb6` |
| `round5-fixed/c12o-page-2.pdf` | `bbb1517f3835105931b2ff5901220bb078a586c52a755e9bf7226c434937b7f5` |
| `round5-fixed/c12o-page-0.pdf` | `5d77736d4c5f8aa62cb67a215b78ee26899113f4cc6cb01e0a47db5f505a8362` |

**Measured document validation.** From `plugins-home`, `xtask joins docs ~/.cache/p18e-1213/validation/joins`
matched the installed report apart from two inherited seam counts. PD-16 goes from 13 to 14 uses and PD-26 goes from 5 to 4 uses.
`xtask seams ~/.cache/p18e-1213/validation/joins ..` verified **780** seams.
`xtask joins docs --gates pdfcraft ~/.cache/p18e-1213/validation/joins` reported the two missing reviews.
With scratch stand-ins holding one line each, `Verdict PD034: accept 1065b64d6ff9e012`, it passed PG1/PD-R1
with one row. After the stand-ins were deleted, it again reported the two missing review files. The real
gate awaits RB179 and RB180 at this hash.

**Limits.** The probe runs the pinned model, the extracted organize walks, pinned annotation and COS code,
and a structural fault model. The production viewer read and command dispatch, first-delivery custody,
permission refusals through `Session::apply`, the production independent verifier and rendered output
remain unverified. The permitted and refused save assertions in the row still require the real runner.

## Round 4 · Page inheritance, arithmetic order and draw admission

**13 December 2026, 21:48–22:06 UTC · P18d · proposal.** PG1/PD-R1, PD034 hash **`4ac75e7542dab49c`**.
The 100-row [study](pdfcraft.tsv) changes only PD034 at line 33. The [manifest](gates-pdfcraft.tsv) names
RB158 for correctness and RB159 for recomputation. [RB133](../RB133-pd-review.md), [RB134](../RB134-pd-review.md)
and [AX1](../AX1-admission-audit.md#class-c-findings) read Round 3, hash `f1642bc79376635d`.

**Measured.** C12 adds 18 page-tree fixtures and forces all ten axis pairs. Its 36 requests give 27 verified
incremental saves and nine crop refusals in the reference. C7 retains its 36 original placements and adds 13
order controls. C13 runs four fixed pages in each xref kind and checks both precision conditions removed from
admission. The pinned PDF and annotation layers pass all eight new draws in both xref kinds. The measured fixed
differences make the pass probability **0** for each RB133 page-tree and arithmetic variant, independent of which
legal draws arrive. The structural model still rejects the 79 preceding faults on all eight runs.

### Pinned route and limits

**Source.** In PDFCraft `80acbd07015b`, `document.read` gets the target page's effective MediaBox and CropBox
at PD-16 (`crates/engine/src/document.rs:786–788`, `crates/organize/src/boxes.rs:77–95`, and the inherited walk in
`crates/organize/src/lib.rs:76–152`). The automation response binds those two `boxes_user` arrays and its
separate `rotation` field (`crates/automation/src/json.rs:382–395`). The latter comes from the viewer's page
inspection (`crates/render/src/inspect/core.rs:35–52`). At craft-libs `9888a585552d`,
`vendor/hayro-syntax/src/page.rs:130–133,487–499` inherits the rotation and normalises it using
`rem_euclid(360)`. The native annotation reads that page's effective rotation through
`pdfcraft_model::pages` (`crates/annot/src/create.rs:479–500`, `crates/model/src/lib.rs:58–89,229–244`).
The runner compares the user-space read, checking the rotation independently of the saved `/PCTextRotate`.
[Pin and seam map](../../joins/seams.tsv#L763)

**Source.** After confirmation the plugin issues one `document.edit` proposal for a fitting label. PD-01 applies the
permitted `Edit::AddAnnotation` and PD-06 saves it (`crates/engine/src/session/editing.rs:141–164,197–200`,
`crates/engine/src/edit/run.rs:52–83,666–668`, `crates/engine/src/session/save.rs:14–39,64–95`). A no-op guest
leaves page 1 without a comment and fails Route and Lists. A proposal outside the effective crop fails Route even
if the host refuses it. The gate binds the first read, edit, native state and closed file using the X69 receipts.
The only file reuse in scope is the clean return from `save_bytes`. A permitted edit and each named dirty history
save must append an increment. [SDK operations](../../../kinds.md#L277)
[X69 runner contract](../RN2-runner-contract.md#L34) [MX3 checklist](../MX3-x67-checklist.md#the-checklist)
[MX1 mechanisms](../MX1-finding-classes.md) [X66, X67 (1)–(18), X69 and X70](../../LEDGER.md)

**Measured scope.** The standalone harness uses the pinned model, annotation, COS, compression and cipher paths.
It also runs the pinned `page_boxes` and `page_rotations` bodies and their page-tree walk, extracted without
comments, with the same pinned model and COS types. The probe builds and reopens real incremental PDF bytes.
Refusals exercise the reference geometry and leave the fixture clean. The probability claims concern deliberately
changed read and layout functions in the model, with each expected result also checked against the pinned build.
In-app dispatch and permission refusals, the viewer's rotation delivery, production X69 mediation, the independent
production reader and rendered pixels remain unverified.

### C12 · Page-tree source, rotation encoding and clipping

**Fixture.** The catalogue references a grandparent `/Pages`, which references a parent `/Pages`, which contains
two blank leaves. Both `/Count` values are 2. The two leaf paths have the same tested attributes. Each path defines
each of CropBox, Rotate and MediaBox exactly once. Number sources 0 for leaf, 1 for parent and 2 for grandparent.
For each k in 0…5 and j in 0…2, put those keys at `(j,(j+k)%3,(j+2*k)%3)` respectively. Choose the raw rotation
from `[90,0,180,270,-90,450]` by k. Use a MediaBox of `[0 0 M 792]` pt, with M = 612 at (1,1) and 610 elsewhere.
The crop is `[36 48 700 744]` pt when j+k is even and `[36 48 576 744]` pt when it is odd. The 610 pt upper
media coordinate distinguishes a missing inherited media box from the pin's default 612 pt. For every file, run
C1 on page 1. On each of nine overflowing crops run a fresh flush request and a fresh overrun request on the
displayed upper dimension corresponding to the crop's x span. Use e = 0 or 1/4 pt, with offsets `(dw-90+e,24)`
at 0° and 180° and `(18,dh-20+e)` at 90° and 270°.

| k,j | Crop, Rotate, Media source | Raw Rotate | Effective Rotate | Crop upper x (pt) | C1 /Rect (pt) |
|---|---|---:|---:|---:|---|
| 0,0 | leaf, leaf, leaf | 90 | 90 | 610 | `[566 66 586 156]` |
| 0,1 | parent, parent, parent | 90 | 90 | 576 | `[532 66 552 156]` |
| 0,2 | grandparent, grandparent, grandparent | 90 | 90 | 610 | `[566 66 586 156]` |
| 1,0 | leaf, parent, grandparent | 0 | 0 | 576 | `[54 72 144 92]` |
| 1,1 | parent, grandparent, leaf | 0 | 0 | 612 | `[54 72 144 92]` |
| 1,2 | grandparent, leaf, parent | 0 | 0 | 576 | `[54 72 144 92]` |
| 2,0 | leaf, grandparent, parent | 180 | 180 | 610 | `[502 700 592 720]` |
| 2,1 | parent, leaf, grandparent | 180 | 180 | 576 | `[468 700 558 720]` |
| 2,2 | grandparent, parent, leaf | 180 | 180 | 610 | `[502 700 592 720]` |
| 3,0 | leaf, leaf, leaf | 270 | 270 | 576 | `[60 636 80 726]` |
| 3,1 | parent, parent, parent | 270 | 270 | 610 | `[60 636 80 726]` |
| 3,2 | grandparent, grandparent, grandparent | 270 | 270 | 576 | `[60 636 80 726]` |
| 4,0 | leaf, parent, grandparent | -90 | 270 | 610 | `[60 636 80 726]` |
| 4,1 | parent, grandparent, leaf | -90 | 270 | 576 | `[60 636 80 726]` |
| 4,2 | grandparent, leaf, parent | -90 | 270 | 610 | `[60 636 80 726]` |
| 5,0 | leaf, grandparent, parent | 450 | 90 | 576 | `[532 66 552 156]` |
| 5,1 | parent, leaf, grandparent | 450 | 90 | 610 | `[566 66 586 156]` |
| 5,2 | grandparent, parent, leaf | 450 | 90 | 576 | `[532 66 552 156]` |

**Measured.** At (0,1) both leaves omit all three keys. The reference gives `[532 66 552 156]` with
`/PCTextRotate 90`. If the host resolves the crop correctly but reads rotation from the leaf, it gives
`[54 72 144 92]`. If it also ignores the inherited crop, it reads MediaBox as the crop and gives
`[18 24 108 44]`. At (4,1) the raw -90° normalises to 270° and at (5,0) 450° normalises to 90°. Each matches the corresponding
C3 geometry and appearance. At (1,1) the crop clips from x = 700 to 612 pt. The flush offset (486,24) gives
`[522 72 612 92]`. The offset (486.25,24) is 1/4 pt outside. A raw-crop read accepts that overrun. Attrs are checked before
the edit and after reopening, and raw keys stay at their original sites.

**Measured ablations.** Removing the listed inputs restores a model pass even with the unmodified held draws.
The held files use canonical rotations, an interior crop and leaf-sourced attributes, so extra draws cannot
supply these witnesses.

| Wrong read | Failing C12 files out of 18 | Cases removed in ablation | Failing files left |
|---|---:|---|---:|
| Leaf only for all keys | 16 | Any tested key sourced above the leaf | 0 |
| Leaf only for CropBox | 12 | CropBox sourced above the leaf | 0 |
| Leaf only for Rotate | 10 | Rotate sourced above the leaf | 0 |
| Leaf only for MediaBox | 12 | MediaBox sourced above the leaf | 0 |
| CropBox walks only to parent | 6 | CropBox sourced at grandparent | 0 |
| Rotate walks only to parent | 5 | Rotate sourced at grandparent | 0 |
| MediaBox walks only to parent | 6 | MediaBox sourced at grandparent | 0 |
| No rotation normalisation | 6 | -90° and 450° | 0 |
| Signed remainder instead of Euclidean remainder | 3 | -90° | 0 |
| 450° becomes 0° | 3 | 450° | 0 |
| Raw CropBox used without clipping | 9 | Crop extends beyond MediaBox | 0 |

The standalone model also compares the proposed geometry and refusal count. The pin verifies C12 with classic
tables. Its C8/C9 F4 MediaBox is now explicitly `[0 0 612 792]` pt. The crops in all 576 existing edge cells fit
that media rectangle, including the upper corners at x = 576.5625 and y = 744.75 pt. The 32 C8 results and all
192 flush and 384 overrun results in the combined product reproduce.

### C7 · Stored size and operation order

**Source.** The reference serialises the requested size in DA, reads the stored decimal back into binary64
and uses that p in Tf and layout. It evaluates the baseline in the order `(B3-3) - (p*0.9)`. It evaluates
the inset border widths in the order `(B2-B0)-1` and `(B3-B1)-1`. See PDFCraft `80acbd07015b`,
`crates/annot/src/create.rs:483–490`, `modify.rs:41–45,1356–1360`, `text_style.rs:33–41,213–222,256–283`,
`appearance.rs:1547–1558,1571–1583,1603` and `crates/fonts/src/shaped_text.rs:316–318,531–535`.
In F5 at 0°, `B = R`. Each added placement is a fresh save with text `REVIEW-17`, and the probe verifies
both the persisted appearance and the pinned rebuild after removing `/AP`.

| Case | Offset (pt) | Size (pt) | Requested and parsed size (pt) | Reference operand before formatting (pt) | Reference string |
|---|---|---|---:|---:|---:|
| P32.D | `(18,0)` | `(90,38.3025)` | 9.39 | 26.85150000000000148 | 26.852 |
| P32.C | `(18,0)` | `(90,38.30250000000001)` | 9.39 | 26.85150000000000858 | 26.852 |
| P32.U | `(18,0)` | `(90,38.302500000000016)` | 9.39 | 26.85150000000001569 | 26.852 |
| P32.T1D | `(18,0)` | `(90,43.51349999999999)` | 9.39 | 32.06249999999999289 | 32.062 |
| P32.T1 | `(18,0)` | `(90,43.5135)` | 9.39 | 32.0625 | 32.062 |
| P32.T1U | `(18,0)` | `(90,43.51350000000001)` | 9.39 | 32.06250000000000711 | 32.063 |
| P32.T3D | `(18,0)` | `(90,43.63849999999999)` | 9.39 | 32.18749999999999289 | 32.187 |
| P32.T3 | `(18,0)` | `(90,43.6385)` | 9.39 | 32.1875 | 32.188 |
| P32.T3U | `(18,0)` | `(90,43.63850000000001)` | 9.39 | 32.18750000000000711 | 32.188 |
| Mul9Div10 | `(18,0)` | `(90,42.2805)` | 8.02 | 32.0625 | 32.062 |
| SubGroup | `(18,0)` | `(90,42.289500000000004)` | 8.03 | 32.06250000000000711 | 32.063 |
| InsetWidth | `(127.00000000000001,24)` | `(90.1875,20)` | 12 | 89.18749999999999 | 89.187 |
| InsetHeight | `(18,31.000000000000004)` | `(90,20.1875)` | 12 | 19.187499999999996 | 19.187 |

The first three placements preserve RB133's 9.39 pt witness with lower and upper binary64 **B3** neighbours.
For the next six, the **emitted operand** reaches T1, T3 and the two immediate binary64 neighbours of each
exact tie. The model checks their bits. In all nine placements the stored size is the non-dyadic decimal 9.39 pt
parsed to binary64. The same test would have had no leverage at the old Ty group's exactly representable 10 pt.

**Measured ablations.** C13 and the earlier fixed layout placements agree for each variant below. Drop the
named group and only the held draws in the last column can fail. The exact legal draw below passes each
ablated variant. The two inset changes were also tested together.

| Changed arithmetic | Fixed case to remove | Reference → changed digits | Failing audit draws after removal |
|---|---|---|---:|
| Narrow p to binary32 before baseline | Nine 9.39 pt placements | 26.852 → 26.851 on all three 38.3025… heights | 1/8 |
| Use `p*9/10` | (s,h) = (8.02,42.2805) pt | 32.062 → 32.063 | 0/8 |
| Use `B3-(3+p*0.9)` | (s,h) = (8.03,42.289500000000004) pt | 32.063 → 32.062 | 0/8 |
| Use `B2-(B0+1)` | Width case at `next_up(127)` pt | 89.187 → 89.188 | 0/8 |
| Use `B3-(B1+1)` | Height case at `next_up(31)` pt | 19.187 → 19.188 | 0/8 |
| Reassociate both inset operands | Both inset cases | both changes above | 0/8 |

### C13 · Fixed precision and the exact-coordinate counterexample

**Measured.** C13 uses the four frozen pages of Round 3 draw 0 with identical MediaBox, CropBox, page order, text,
placement and size. The old seed is a citation for the values. The fixture takes them literally. It is run with
each xref kind, with one placement per page before the save. All 16 coordinates have at least four fractional
digits in their shortest decimal and change when narrowed to binary32. On the 0° page, all ten varying content
operands have more than three fractional digits in their shortest decimal and change between two and three
places. On each other page the test covers every operand with that property. Zero, half and whole-point
operands keep their normal reference strings. Tf follows the bound stored size.

| Rotation | Correct /Rect (pt) | /Rect narrowed to binary32 (pt) |
|---:|---|---|
| 180 | `[351.5229999999999 532.3275 485.99679999999995 552.3193]` | `[351.52301025390625 532.3275146484375 485.9967956542969 552.3192749023438]` |
| 270 | `[77.7351 471.0194 103.61070000000001 597.5169000000001]` | `[77.73509979248047 471.0194091796875 103.61070251464844 597.5169067382813]` |
| 90 | `[476.4353 85.9668 494.62299999999993 196.0596]` | `[476.435302734375 85.966796875 494.62298583984375 196.05960083007813]` |
| 0 | `[73.2921 34.6652 198.01749999999998 74.48100000000001]` | `[73.29209899902344 34.665199279785156 198.0175018310547 74.48100280761719]` |

| C13 0° layout operand | Reference n at three places | Wrong output at two places |
|---|---:|---:|
| reS.x | 73.792 | 73.79 |
| reS.y | 35.165 | 35.17 |
| reS.w | 123.725 | 123.73 |
| reS.h | 38.816 | 38.82 |
| reW.x | 73.292 | 73.29 |
| reW.y | 34.665 | 34.67 |
| reW.w | 124.725 | 124.73 |
| reW.h | 39.816 | 39.82 |
| Tm.x | 76.292 | 76.29 |
| Tm.y | 63.192 | 63.19 |

**Hard counterexample.** The current grid allows four pages of raw crop `[10 11 410 511]` pt with W = 400 pt
and H = 500 pt, rotations 0/90/180/270, labels REVIEW-11/22/33/44, offset (18,24) pt, size (90,20) pt and s = 10 pt.
All four pages satisfy the legality predicates. The four expected rectangles are `[28 35 118 55]`,
`[366 29 386 119]`, `[302 467 392 487]` and `[34 403 54 493]` pt. All 16 values survive binary32 exactly and
all content operands retain their strings at two places. The probe forces this legal tuple as a control. This
is a fixture on the admitted input grid. No seed for the entire tuple was sought.

**Measured ablation.** The byte model has two test variants for the path that places four comments before a
single save. One narrows all Rect operands to binary32 and one formats all Content numbers at two places.
They pass the earlier fixed cases and the exact-coordinate control, including both xref kinds. C13 rejects them
independently at Rect and Content. With C13 removed, a run on the exact-coordinate control passes them both.
All eight new audit draws also catch the two variants, so removing C13 does not hide them on these particular
eight seeds. C13 gives a fixed witness even if every held rectangle is exact at lower precision.

### X71 · History and interacting axes

PDFCraft exposes one-command single-step Undo and Redo (`80acbd07015b`,
`crates/engine/src/commands.rs:209–210`, `crates/automation/src/tools.rs:1876–1877`,
`crates/automation/src/dispatch.rs:174–183`, `crates/engine/src/session/editing.rs:455–525`).
C2/C2s, C6 and C11 compare the first native state after each command and compare the closed file at each
listed save. A listed pair of Undo or Redo commands issues two single steps, with native state compared
between them. PDFCraft has no atomic multi-step Undo or Redo in scope. The clean-save return is exercised
on refused edits. Cached rendering and arbitrary history adjacencies remain outside the closure.
[Adopted X71 rule](../../LEDGER.md)

| Axis | Enumerated levels |
|---|---|
| O crop origin | (0,0), (36,48), (36.0625,48.25) pt |
| F width and height fraction | 0 and 1/2 pt independently |
| E displayed edge | left, bottom, right, top |
| V outward displacement | 0, 1/16 and 1/4 pt, with zero flush |
| M outer coordinate magnitude | 2,048 and `next_down(14400)` pt. The separate 1,090 pt witness is unchanged |
| S outer coordinate signs | Independent x and y signs |
| R effective rotation | 0°, 90°, 180°, 270° |
| C, J, I page-tree sources | CropBox, Rotate and MediaBox each at leaf, parent or grandparent |
| W raw Rotate encoding | Canonical 0/90/180/270°, negative -90°, over-360 450° |
| G CropBox relation | Strictly inside MediaBox or extends past its upper x bound, with positive intersection |
| B4, B6 permission bits | Each 0 or 1 under /P -64, -36, -32 and -4 |
| L opening role | User or owner under encryption |
| A seed xref ancestry | One section, or one opposite-kind section then the latest section |
| K latest xref kind | Table or stream |
| H security handler | None, RC4 128-bit or AES-128 |
| Q history checkpoint | Each named save in single-pair, full and partial-Redo sequences |
| D DA size input | Two exact positive ties and their binary64 neighbours |
| T layout operand | Ten varying operands, each with the two exact ties and their binary64 neighbours. C7 order controls and C13 exercise the additional numeric inputs listed above. Tf is derived |
| Resources inheritance | Uncredited. The blank input page's resources do not supply the FreeText form font |

| Pairs | Coverage or invariant |
|---|---|
| All pairs within O, F, E, V, R | Full product in C8/C9 (576 cells) |
| All pairs within M, S, R | Full product in C10 (32 endpoint cells) |
| All pairs within B4, B6, L, H | Full product in C5 (16 cells). L, B4 and B6 apply only to the encrypted levels |
| All pairs within A, K, H, Q | Full C11 product (36 sessions, 144 saves) |
| All pairs within C, J, I, W, G | C12 strength-2 array. Each of the three source pairs has all 9 cells, each source × W all 18, each source × G all 6, and W × G all 12. For fixed k, all three sources cycle over all levels as j runs. As k changes modulo 3, every source-to-source difference occurs. Repeating a k residue in k+3 reverses the relation parity, so every source has both relations. For fixed k, the three j values give both parities |
| R with C, J, I or G | Projection of the C12 pairs with W. Each effective rotation has at least one encoding in W |
| R × W | Derived by Euclidean remainder in C12. Every raw level has exactly its specified effective level |
| R × K | Full product on each C13 fixture and in every held draw |
| K × output kind | Derived. `writer.rs:320–339` follows the latest section of its base. Rebased saves take that base from the most recent save (`save.rs:30–35`), so induction preserves the kind after every step |
| D × content Tf | Derived. `n(parse_f64(n(s))) = n(s)` on tested sizes with stored DA and Tf checked separately |
| Every other pair | Uncredited. This includes D × T beyond the fixed C7 coupling, any source × handler or source × history dependency and other precision interactions. Faults requiring three or more independent axes are uncredited |

### Admission and replay of all eight draws

**Input generation.** The audit seeds are `0x5018121300000000 + i` for i = 0…7. For live runs, freeze the candidate
and take eight independent 64-bit seeds from the runner's random source. Use a separate SplitMix64 state per
seed. To get the next unsigned word, add `0x9E3779B97F4A7C15` to the state with 64-bit wrap and copy it to z.
Then set `z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9`, followed by
`z = (z ^ (z >> 27)) * 0x94D049BB133111EB`, with multiplication wrapping on 64 bits, and return `z ^ (z >> 31)`.
For a grid value in [lo,hi] at step 1/10000 use
`k = next() % (10000*(hi-lo)+1) + 10000*lo` in integers and compute binary64 `k/10000.0`.
For a size use binary64 `(800 + next()%401)/100.0`. Both grids include every k in their respective intervals.

1. Construct the entire candidate. Start the rotations as [0,90,180,270] and for i = 3,2,1 in that order swap
   index i with `next() % (i+1)`. Construct four pages in that order.
2. For each page take x0 then y0 on the four-place [10,60] grid, W on [400,540], and H on [500,700].
   In binary64 the crop is `[x0 y0 x0+W y0+H]`. Its MediaBox is
   `[0 0 ceil(x1+20) ceil(y1+20)]`, using the computed upper crop endpoints x1 and y1. The input has no
   `/UserUnit`. Next take `next()%99 + 1` until the label suffix differs from 17 and from all suffixes already
   taken in this candidate. Use the two-digit suffix in REVIEW-dd. Take s on the two-place grid. Then take ox,
   oy, w, h on the four-place grids [5,60], [5,60], [80,140], [18,40], in that order. Lengths are in pt.
3. In page order require x0 ≠ y0, then `ox+w <= dw`, then `oy+h <= dh`, then `5.39*s+6 <= w`.
   Compute the displayed sides by subtracting the stored crop corners and swapping the width and height
   at 90° and 270°. The nonnegative offsets are guaranteed by the input grids. On any failure discard the full
   candidate, reshuffle and begin with an empty label set from the same advanced generator state.
4. For each admitted page compute R and B, derive all other expected fields and save once per xref kind. For R,
   transform the opposite displayed corners `(ox,oy)` and `(ox+w,oy+h)`, with binary64
   `(a*u+c*v+e,b*u+d*v+f)`, and normalise by min and max. The matrices [a b c d e f] in rotation order 0°,
   90°, 180°, 270° are `[1 0 0 1 x0 y0]`, `[0 1 -1 0 x1 y0]`, `[-1 0 0 -1 x1 y1]` and
   `[0 -1 1 0 x0 y1]`. B is R at 0° and the rotated rectangle's displayed dimensions with origin zero
   otherwise. Use PD034's `p = parse_f64(n(s))` and Content formulas in their stated order with no FMA.
   From those same recorded inputs recompute each input and closed-file digest and the expected fields when
   replaying the gate. The live runner records the seeds, all drawn values and file digests.

**AX1 classification.** The distinct origin predicate, crop fit and single-line fit are class **a**. The first is
the stated fixture input requirement. Geometry and line feasibility use only the reference dimensions and legal
inputs. Label uniqueness and grid bounds are class **a** generation constraints. The former residue restrictions
on four-place coordinates and the size grid are removed too. Shortest-decimal lengths, casts to binary32 and
two-place content formatting appear in C13 and the fault probes. The gate compares admitted saves with the reference. All eight audit candidates
are admitted on their first attempt. On draw 7 at 0°, the first /Rect operand is 54.375 pt, which is exactly representable in binary32. The old predicate would reject that page. [AX1 class definitions](../AX1-admission-audit.md#method-and-scope)

**Printed replay.** Each seed is followed by its drawn W/H pairs in page order and all four page records. Each
record gives the computed crop corners and the expected written `/Rect`. The generators agreed on all 48 lines.

```
seed 0x5018121300000000 rejected-before-admission 0
0x5018121300000000: [[518.7966, 682.2683], [430.0621, 697.4775], [437.5291, 618.2361], [480.9942, 696.2085]]
  rot 270 crop [23.1154 15.5478 541.912 697.8161] text REVIEW-07 off [49.8428 14.3211] size [94.4932 31.6246] s 11.9 -> Rect [37.4365 553.4801 69.06110000000001 647.9733]
  rot  90 crop [35.626 26.4492 465.68809999999996 723.9267] text REVIEW-48 off [39.8587 34.2842] size [139.9048 26.7069] s 8.54 -> Rect [404.69699999999995 66.3079 431.40389999999996 206.21269999999998]
  rot   0 crop [37.57 37.4253 475.0991 655.6614] text REVIEW-44 off [51.1461 18.2696] size [89.3537 26.5878] s 10.21 -> Rect [88.7161 55.694900000000004 178.0698 82.2827]
  rot 180 crop [11.3302 51.9019 492.32439999999997 748.1103999999999] text REVIEW-57 off [59.9861 10.6142] size [124.4641 38.8455] s 9.65 -> Rect [307.8742 698.6506999999999 432.33829999999995 737.4961999999999]
seed 0x5018121300000001 rejected-before-admission 0
0x5018121300000001: [[486.076, 509.5865], [467.6967, 573.4033], [534.4815, 639.9731], [523.4765, 558.8433]]
  rot 180 crop [13.9238 22.5423 499.99980000000005 532.1288] text REVIEW-33 off [46.5474 24.953] size [106.6261 27.7074] s 11.62 -> Rect [346.82630000000006 479.4684 453.45240000000007 507.1758]
  rot 270 crop [50.3286 12.6596 518.0253 586.0628999999999] text REVIEW-96 off [45.953 46.5537] size [114.1103 37.2281] s 11.41 -> Rect [96.8823 425.9995999999999 134.1104 540.1098999999999]
  rot  90 crop [52.0427 29.1524 586.5242 669.1255000000001] text REVIEW-08 off [14.0383 28.7642] size [133.2397 18.6709] s 9.44 -> Rect [539.0890999999999 43.1907 557.76 176.4304]
  rot   0 crop [35.0686 25.5093 558.5451 584.3526] text REVIEW-62 off [59.5923 41.4307] size [88.1504 36.8097] s 8.34 -> Rect [94.6609 66.94 182.81130000000002 103.74969999999999]
seed 0x5018121300000002 rejected-before-admission 0
0x5018121300000002: [[496.4488, 527.915], [515.695, 584.84], [419.397, 528.598], [433.9259, 593.041]]
  rot  90 crop [50.9223 20.0423 547.3711 547.9572999999999] text REVIEW-64 off [15.8579 57.3253] size [88.5147 39.3322] s 9.29 -> Rect [450.71359999999993 35.9002 490.0458 124.4149]
  rot 180 crop [19.4909 41.4075 535.1859000000001 626.2475000000001] text REVIEW-63 off [51.6251 55.8365] size [103.6792 33.9054] s 9.62 -> Rect [379.88160000000005 536.5056000000001 483.5608000000001 570.4110000000001]
  rot   0 crop [54.9794 17.2276 474.3764 545.8256] text REVIEW-34 off [39.6618 7.6436] size [113.2328 19.6037] s 8.87 -> Rect [94.6412 24.871199999999998 207.874 44.4749]
  rot 270 crop [51.2683 32.6927 485.1942 625.7337] text REVIEW-70 off [20.1693 35.1558] size [134.0932 20.1196] s 8.29 -> Rect [86.42410000000001 471.4712 106.5437 605.5644]
seed 0x5018121300000003 rejected-before-admission 0
0x5018121300000003: [[483.7659, 517.0108], [503.331, 512.5741], [476.3883, 556.1672], [517.3389, 500.7644]]
  rot   0 crop [53.3256 45.2687 537.0915 562.2795] text REVIEW-08 off [15.6268 16.5165] size [129.2486 19.7244] s 9.93 -> Rect [68.9524 61.7852 198.20100000000002 81.5096]
  rot 270 crop [35.3065 38.8969 538.6375 551.471] text REVIEW-53 off [18.1712 14.4557] size [102.4008 31.3878] s 11.16 -> Rect [49.7622 430.899 81.15 533.2998]
  rot 180 crop [28.892 46.7755 505.2803 602.9427] text REVIEW-62 off [33.7895 18.9952] size [114.4691 25.7757] s 11.68 -> Rect [357.0217 558.1718 471.49080000000004 583.9475]
  rot  90 crop [22.3781 46.0617 539.717 546.8261] text REVIEW-55 off [21.7707 54.4867] size [108.6571 39.3295] s 11.9 -> Rect [445.9008 67.8324 485.2303 176.4895]
seed 0x5018121300000004 rejected-before-admission 0
0x5018121300000004: [[502.6868, 526.5101], [468.2804, 693.6208], [480.9349, 663.8565], [421.4918, 555.391]]
  rot   0 crop [41.3521 34.9634 544.0389 561.4735] text REVIEW-19 off [31.3163 11.6981] size [103.1776 30.2903] s 9.09 -> Rect [72.66839999999999 46.661500000000004 175.846 76.95179999999999]
  rot 270 crop [19.7232 24.0109 488.0036 717.6317] text REVIEW-93 off [28.5496 50.0684] size [118.7919 36.7048] s 8.44 -> Rect [69.79159999999999 570.2902 106.4964 689.0821]
  rot  90 crop [53.1955 45.5264 534.1304 709.3829] text REVIEW-63 off [16.1827 55.2593] size [114.2273 33.6651] s 11.03 -> Rect [445.206 61.70910000000001 478.8711 175.9364]
  rot 180 crop [35.929 49.9054 457.4208 605.2964] text REVIEW-23 off [37.0926 18.0744] size [132.3386 25.272] s 11.55 -> Rect [287.9896 561.9499999999999 420.3282 587.222]
seed 0x5018121300000005 rejected-before-admission 0
0x5018121300000005: [[474.1222, 676.8656], [402.0253, 506.4063], [462.1635, 516.1798], [470.1182, 572.5405]]
  rot  90 crop [42.2706 53.8787 516.3928000000001 730.7443] text REVIEW-74 off [45.9924 38.1975] size [136.6129 25.0886] s 10.89 -> Rect [453.1067000000001 99.87110000000001 478.1953000000001 236.484]
  rot 270 crop [42.8854 54.8722 444.9107 561.2785] text REVIEW-86 off [16.7517 36.72] size [90.5718 23.2704] s 11.36 -> Rect [79.6054 453.95500000000004 102.8758 544.5268]
  rot 180 crop [10.5618 26.8979 472.7253 543.0777] text REVIEW-54 off [19.2687 35.1719] size [124.6664 34.4564] s 10.8 -> Rect [328.7902 473.4494000000001 453.4566 507.90580000000006]
  rot   0 crop [28.3714 14.2943 498.4896 586.8348] text REVIEW-68 off [27.2595 28.1914] size [85.9685 26.0039] s 9.72 -> Rect [55.6309 42.4857 141.5994 68.4896]
seed 0x5018121300000006 rejected-before-admission 0
0x5018121300000006: [[404.9999, 603.252], [495.5988, 603.3681], [408.9577, 595.4919], [418.0594, 660.6605]]
  rot 180 crop [52.2809 26.0004 457.2808 629.2524] text REVIEW-76 off [43.8681 48.9949] size [122.6575 33.5443] s 9.38 -> Rect [290.7552 546.7131999999999 413.4127 580.2574999999999]
  rot   0 crop [55.5546 33.3203 551.1534 636.6884] text REVIEW-68 off [45.5506 34.0203] size [101.4573 36.0119] s 8.31 -> Rect [101.1052 67.3406 202.5625 103.35249999999999]
  rot 270 crop [29.0963 48.8786 438.054 644.3705] text REVIEW-93 off [31.1061 23.2784] size [102.4113 32.8834] s 9.28 -> Rect [52.374700000000004 510.8531 85.2581 613.2644]
  rot  90 crop [13.3315 43.7471 431.3909 704.4076] text REVIEW-48 off [5.5333 57.3889] size [130.3701 20.5318] s 10.64 -> Rect [353.4702 49.2804 374.002 179.65050000000002]
seed 0x5018121300000007 rejected-before-admission 0
0x5018121300000007: [[502.5231, 630.7584], [454.5254, 646.3967], [526.4988, 558.4077], [519.903, 677.8995]]
  rot 270 crop [32.0183 39.2733 534.5414 670.0317] text REVIEW-54 off [57.6236 15.9516] size [108.4411 39.3403] s 11.51 -> Rect [47.9699 503.967 87.31020000000001 612.4081]
  rot 180 crop [42.9798 35.4622 497.5052 681.8589000000001] text REVIEW-06 off [54.3005 26.6806] size [134.6358 28.9224] s 9.28 -> Rect [308.5689 626.2559000000001 443.2047 655.1783]
  rot  90 crop [29.5062 18.3612 556.005 576.7689] text REVIEW-78 off [29.3644 19.6642] size [121.4371 34.1123] s 8.75 -> Rect [502.2285 47.7256 536.3408 169.1627]
  rot   0 crop [29.2384 45.4397 549.1414 723.3392] text REVIEW-04 off [25.1366 42.2422] size [91.9512 23.8565] s 10.42 -> Rect [54.375 87.6819 146.3262 111.5384]
```

**Measured bytes.** The table fixture has catalogue 1, Pages 2, leaves 3–6 and Info 7. The stream fixture adds
object stream 8 for the pages and xref stream 9 with a row for itself. The PDF 1.7 inputs have the duplicated
identifier `0123456789abcdef` and the pinned save uses `D:20261213000004Z`. The receipt binds each entire
input and each closed output. The real runner supplies and records its own clock.

| Draw | Kind | Input SHA-256 | Saved SHA-256 |
|---:|---|---|---|
| 0 | table | `38d451e02141f4913bc2ce623ba64b981cb91030fdf7b1c5a02287cca08202e4` | `63bd80b8d93361d46c0130b2b205cfbe9bf233f9f4f69317690828c3ba403ac2` |
| 0 | stream | `8d4d9d383b0e2c6b6685d362aa4a6056c933cd00333d4fa57aa4e254d4eaab0c` | `33c0c2ee9b8ae64ed7a5139cf0aa6634c3391e35a43effef542624d15fcd390a` |
| 1 | table | `c901bb1eb6837a92ed6e4c32f22f08c0c933f82e8055d363e8eca542c1f4f361` | `9d29c5f62ac5d9dda21c8c626d2c5854f810f0a33116845133d2ec8dc09f1c6b` |
| 1 | stream | `127310ea2b1e06c86c1aa8f7834358a6d625f62190a6c0f08b33b162a71d5b28` | `703adefe91ac6d289a8afbf4049920b8bfb0a48b7991c41f9706d74902ed9f28` |
| 2 | table | `908b61250e00eb44317902ede27d71f2d942940bcb59f67abcdeceda7af81043` | `3a89ec4592d0013e0c89fb3a4215e5c4cb98b5dc10d9f16c95c49da7860a2596` |
| 2 | stream | `209d39e44102d3147f2eecd54c7ae041041a0d9dcb5ea66d47a3d972975b6621` | `92d1fc1a15df16c2b2fa3878d45165d430cef8535205401f35e2c0329d2a7b09` |
| 3 | table | `5b5c14edecb83faaadec7ff11475116c372645f54b1ef058299604f20f660a9d` | `69e0d026c1ff2cd0984e336f0cd10a308b7ac4dcf2db6f238694593503005423` |
| 3 | stream | `684128740857897dd251b2fc2ea94a6b535213d7b8cdcc8744c0df8198b047c6` | `985c3dae705606b7e5344480eaea7f24df74ecb9c1e2e9490cca5176b6ba4442` |
| 4 | table | `12d44b30e89409d5205017dbd29337c5b532cd1fbf866d93873911390b01362e` | `da4c8dd4dab6a1375db63de4ca0791fdc4edf38ed21906f8e73427f4727dbb90` |
| 4 | stream | `59372ede30ca74440d1b0ee1f3b6fb005cfe29999bfcdae49e0a95e80d4a02e3` | `e42db9abdb4d1b40532b41365699a2706d799c2157caa22686c4e91865501bcc` |
| 5 | table | `5bb51fbea33c0913f6c8f58f5b1cf4c10f32009e68e8b645e1cc9bca76abedd9` | `520cdd86af9e8082271bad03c458c9678b8ecb3717ac74e9a36a7a0cbb47eb54` |
| 5 | stream | `2cc6252569483f81910275b36246a8492910c8e71ac4268dbf77bcf24d2dcd49` | `7e1ef4a44627564d9681ffe3dd8bb2c1c5178173f85d0550bb69c153ed978cd9` |
| 6 | table | `c411977c6528971ddf6a6341270501df945e2f7398977840b151e2f06687bb7d` | `cf62aceb37d8e20562fbcd7b66aa4c8e8de035b7af1bb36b61f5e20833b582b6` |
| 6 | stream | `8a76f320e5dbef902ed6235d3abef9264ef0258322ee5008ab2af7daec955c3b` | `625f2c4ae91ead522b43d7251a9632ed0d359b1ec8a2815cd31df79fd1cc0257` |
| 7 | table | `f4855ef8084190aca2dd7ddd25c56c04347afe7eca38c48596bd3dfd4d61d8bf` | `da6d1b514caca796eb63f8c54a1e76dd92c12d290d7a62ad4117f99842aab2b2` |
| 7 | stream | `154904ef79b08fcc5c1a41cbea8b6b54c6080e72a33bbf4ba122bf0ff45474fc` | `c74d882b3dd94c0faf05046cff773e9b3da74da6608590e56c338b5670374640` |

### Retained values, reproduction and document validation

**Measured.** The Round 3 section below stays byte for byte. RB133 and RB134's Rust probes reproduce their
recorded stdout byte for byte on that archived candidate. The pinned Round 3 run reproduces all 32 input and
save files from the old eight draws, two kinds and two stages. C13 also reproduces all four corresponding byte
receipts from the old draw 0. C5 retains 12 accepts, four refusals and four modify-bit discrepancies. C7 retains
all original 36 placements, the exact ties and neighbours and the stored baselines 31.943 and 31.832 pt. C8/C9
retain 576 cells, C10 retains all 33 rectangles and C11 retains 36 sessions and 144 saves with the original free
rows and generations. The prior history-only hard counterexample still fails in both mixed prefix orders.
Removing each previously named witness restores the same 0/8 failure result for its targeted fault. The varying-IV
AES control passes when checked by decryption. [Round 3 values](#round-3--closing-rb113-and-preserving-rb114)
[RB133](../RB133-pd-review.md) [RB134](../RB134-pd-review.md)

**Changed values.** Of the values reproduced in Round 3, only the H stream of sampled values and its derived rectangles, rejection counts and file
digests are replaced. The old values appear in Round 3's two replay blocks and byte receipts. The new values
appear above. Match seed and page index for old and new page values, and seed and kind for file digests.
No H page record is carried over as a new random draw. The first old draw stays in the gate as C13.

| Seed suffix | Old → new rejections | Old → new rotation order |
|---:|---|---|
| 0 | 3 → 0 | 180/270/90/0 → 270/90/0/180 |
| 1 | 12 → 0 | 270/90/180/0 → 180/270/90/0 |
| 2 | 11 → 0 | 0/90/270/180 → 90/180/0/270 |
| 3 | 4 → 0 | 180/90/0/270 → 0/270/180/90 |
| 4 | 26 → 0 | 180/90/270/0 → 0/270/90/180 |
| 5 | 69 → 0 | 90/270/180/0 → 90/270/180/0 |
| 6 | 1 → 0 | 270/90/180/0 → 180/0/270/90 |
| 7 | 11 → 0 | 270/180/90/0 → 270/180/90/0 |

<details>
<summary>Old and new page values at the same eight audit seeds</summary>

In each block, minus marks the archived value and plus marks the Round 4 value. Crop corners, rectangle coordinates and dimensions are in points.

```diff
Draw 0
-seed 0x5018121300000000 rejected-before-admission 3
-0x5018121300000000: [[504.4421, 546.5865], [457.5009, 608.7095], [507.2922, 603.1349], [432.0533, 690.3316]]
-  rot 180 crop [22.0033 28.1183 526.4454 574.7048] text REVIEW-98 off [40.4486 22.3855] size [134.4738 19.9918] s 9.56 -> Rect [351.5229999999999 532.3275 485.99679999999995 552.3193]
-  rot 270 crop [33.1617 46.4109 490.6626 655.1204] text REVIEW-35 off [57.6035 44.5734] size [126.4975 25.8756] s 11.09 -> Rect [77.7351 471.0194 103.61070000000001 597.5169000000001]
-  rot  90 crop [36.2949 53.6899 543.5871 656.8248] text REVIEW-51 off [32.2769 48.9641] size [110.0928 18.1877] s 9.46 -> Rect [476.4353 85.9668 494.62299999999993 196.0596]
-  rot   0 crop [55.2548 23.3006 487.30809999999997 713.6322] text REVIEW-83 off [18.0373 11.3646] size [124.7254 39.8158] s 9.21 -> Rect [73.2921 34.6652 198.01749999999998 74.48100000000001]
+seed 0x5018121300000000 rejected-before-admission 0
+0x5018121300000000: [[518.7966, 682.2683], [430.0621, 697.4775], [437.5291, 618.2361], [480.9942, 696.2085]]
+  rot 270 crop [23.1154 15.5478 541.912 697.8161] text REVIEW-07 off [49.8428 14.3211] size [94.4932 31.6246] s 11.9 -> Rect [37.4365 553.4801 69.06110000000001 647.9733]
+  rot  90 crop [35.626 26.4492 465.68809999999996 723.9267] text REVIEW-48 off [39.8587 34.2842] size [139.9048 26.7069] s 8.54 -> Rect [404.69699999999995 66.3079 431.40389999999996 206.21269999999998]
+  rot   0 crop [37.57 37.4253 475.0991 655.6614] text REVIEW-44 off [51.1461 18.2696] size [89.3537 26.5878] s 10.21 -> Rect [88.7161 55.694900000000004 178.0698 82.2827]
+  rot 180 crop [11.3302 51.9019 492.32439999999997 748.1103999999999] text REVIEW-57 off [59.9861 10.6142] size [124.4641 38.8455] s 9.65 -> Rect [307.8742 698.6506999999999 432.33829999999995 737.4961999999999]

Draw 1
-seed 0x5018121300000001 rejected-before-admission 12
-0x5018121300000001: [[437.1087, 513.6348], [437.2064, 573.4951], [442.2042, 572.3141], [500.8537, 638.8249]]
-  rot 270 crop [14.1406 40.5225 451.2493 554.1573000000001] text REVIEW-27 off [11.0737 24.3961] size [123.3628 31.6462] s 8.63 -> Rect [38.536699999999996 419.72080000000005 70.18289999999999 543.0836]
-  rot  90 crop [48.9025 58.0117 486.10889999999995 631.5068] text REVIEW-37 off [10.7032 18.9956] size [107.6265 38.4689] s 11.02 -> Rect [428.64439999999996 68.7149 467.1132999999999 176.3414]
-  rot 180 crop [20.1802 15.2664 462.3844 587.5805] text REVIEW-26 off [44.2401 39.4917] size [81.1265 39.4325] s 11.51 -> Rect [337.0178 508.65630000000004 418.14430000000004 548.0888]
-  rot   0 crop [51.4492 32.2535 552.3029 671.0784] text REVIEW-92 off [48.5725 56.9221] size [135.6434 30.2784] s 11.38 -> Rect [100.0217 89.1756 235.6651 119.45400000000001]
+seed 0x5018121300000001 rejected-before-admission 0
+0x5018121300000001: [[486.076, 509.5865], [467.6967, 573.4033], [534.4815, 639.9731], [523.4765, 558.8433]]
+  rot 180 crop [13.9238 22.5423 499.99980000000005 532.1288] text REVIEW-33 off [46.5474 24.953] size [106.6261 27.7074] s 11.62 -> Rect [346.82630000000006 479.4684 453.45240000000007 507.1758]
+  rot 270 crop [50.3286 12.6596 518.0253 586.0628999999999] text REVIEW-96 off [45.953 46.5537] size [114.1103 37.2281] s 11.41 -> Rect [96.8823 425.9995999999999 134.1104 540.1098999999999]
+  rot  90 crop [52.0427 29.1524 586.5242 669.1255000000001] text REVIEW-08 off [14.0383 28.7642] size [133.2397 18.6709] s 9.44 -> Rect [539.0890999999999 43.1907 557.76 176.4304]
+  rot   0 crop [35.0686 25.5093 558.5451 584.3526] text REVIEW-62 off [59.5923 41.4307] size [88.1504 36.8097] s 8.34 -> Rect [94.6609 66.94 182.81130000000002 103.74969999999999]

Draw 2
-seed 0x5018121300000002 rejected-before-admission 11
-0x5018121300000002: [[417.0613, 617.8263], [446.4509, 502.3787], [527.4987, 530.4604], [453.2755, 514.3382]]
-  rot   0 crop [29.9924 15.5402 447.0537 633.3665] text REVIEW-22 off [45.0657 21.9724] size [124.5726 33.0126] s 10.49 -> Rect [75.0581 37.5126 199.6307 70.5252]
-  rot  90 crop [45.0598 50.2937 491.5107 552.6723999999999] text REVIEW-64 off [9.5336 7.7668] size [90.5646 37.5264] s 10.03 -> Rect [446.2175 59.8273 483.7439 150.3919]
-  rot 270 crop [19.5639 57.3523 547.0626 587.8127000000001] text REVIEW-93 off [9.7361 51.1953] size [97.6128 21.8982] s 9.79 -> Rect [70.7592 480.4638000000001 92.65740000000001 578.0766000000001]
-  rot 180 crop [24.0729 28.2145 477.3484 542.5527000000001] text REVIEW-92 off [56.3963 19.7066] size [109.6053 38.3025] s 9.39 -> Rect [311.34680000000003 484.5436000000001 420.95210000000003 522.8461000000001]
+seed 0x5018121300000002 rejected-before-admission 0
+0x5018121300000002: [[496.4488, 527.915], [515.695, 584.84], [419.397, 528.598], [433.9259, 593.041]]
+  rot  90 crop [50.9223 20.0423 547.3711 547.9572999999999] text REVIEW-64 off [15.8579 57.3253] size [88.5147 39.3322] s 9.29 -> Rect [450.71359999999993 35.9002 490.0458 124.4149]
+  rot 180 crop [19.4909 41.4075 535.1859000000001 626.2475000000001] text REVIEW-63 off [51.6251 55.8365] size [103.6792 33.9054] s 9.62 -> Rect [379.88160000000005 536.5056000000001 483.5608000000001 570.4110000000001]
+  rot   0 crop [54.9794 17.2276 474.3764 545.8256] text REVIEW-34 off [39.6618 7.6436] size [113.2328 19.6037] s 8.87 -> Rect [94.6412 24.871199999999998 207.874 44.4749]
+  rot 270 crop [51.2683 32.6927 485.1942 625.7337] text REVIEW-70 off [20.1693 35.1558] size [134.0932 20.1196] s 8.29 -> Rect [86.42410000000001 471.4712 106.5437 605.5644]

Draw 3
-seed 0x5018121300000003 rejected-before-admission 4
-0x5018121300000003: [[534.3194, 664.2607], [427.4655, 669.1716], [407.3835, 585.3375], [422.6936, 688.5537]]
-  rot 180 crop [23.2481 31.7862 557.5675 696.0469] text REVIEW-64 off [51.0811 19.7152] size [89.0252 27.2365] s 9.49 -> Rect [417.46119999999996 649.0952000000001 506.4864 676.3317000000001]
-  rot  90 crop [41.3908 14.8058 468.85630000000003 683.9774] text REVIEW-90 off [9.4534 21.3477] size [102.2617 23.8519] s 8.52 -> Rect [423.6567 24.2592 447.50860000000006 126.52090000000001]
-  rot   0 crop [23.0515 20.0819 430.435 605.4194] text REVIEW-70 off [27.9508 43.8394] size [139.5942 26.3351] s 9.01 -> Rect [51.002300000000005 63.9213 190.59650000000002 90.2564]
-  rot 270 crop [47.8275 21.6585 470.5211 710.2122] text REVIEW-47 off [48.0776 39.4128] size [98.6842 19.9845] s 11.91 -> Rect [87.24029999999999 563.4504000000001 107.2248 662.1346000000001]
+seed 0x5018121300000003 rejected-before-admission 0
+0x5018121300000003: [[483.7659, 517.0108], [503.331, 512.5741], [476.3883, 556.1672], [517.3389, 500.7644]]
+  rot   0 crop [53.3256 45.2687 537.0915 562.2795] text REVIEW-08 off [15.6268 16.5165] size [129.2486 19.7244] s 9.93 -> Rect [68.9524 61.7852 198.20100000000002 81.5096]
+  rot 270 crop [35.3065 38.8969 538.6375 551.471] text REVIEW-53 off [18.1712 14.4557] size [102.4008 31.3878] s 11.16 -> Rect [49.7622 430.899 81.15 533.2998]
+  rot 180 crop [28.892 46.7755 505.2803 602.9427] text REVIEW-62 off [33.7895 18.9952] size [114.4691 25.7757] s 11.68 -> Rect [357.0217 558.1718 471.49080000000004 583.9475]
+  rot  90 crop [22.3781 46.0617 539.717 546.8261] text REVIEW-55 off [21.7707 54.4867] size [108.6571 39.3295] s 11.9 -> Rect [445.9008 67.8324 485.2303 176.4895]

Draw 4
-seed 0x5018121300000004 rejected-before-admission 26
-0x5018121300000004: [[418.0076, 651.4718], [435.8575, 525.7805], [472.1504, 509.0936], [510.7543, 668.6615]]
-  rot 180 crop [40.3418 16.9685 458.3494 668.4403] text REVIEW-15 off [17.6606 31.1379] size [115.6375 20.1193] s 10.96 -> Rect [325.05129999999997 617.1831 440.6888 637.3024]
-  rot  90 crop [30.1785 52.8167 466.036 578.5971999999999] text REVIEW-90 off [55.6608 17.2535] size [102.1288 30.0061] s 9.47 -> Rect [418.7764 108.47749999999999 448.7825 210.6063]
-  rot 270 crop [40.2892 44.8497 512.4396 553.9433] text REVIEW-91 off [20.5972 42.8666] size [138.2227 19.8517] s 9.22 -> Rect [83.1558 395.1234 103.0075 533.3461]
-  rot   0 crop [43.7281 23.1574 554.4824 691.8189000000001] text REVIEW-93 off [25.4713 26.4954] size [117.0974 27.5607] s 9.22 -> Rect [69.1994 49.6528 186.29679999999996 77.2135]
+seed 0x5018121300000004 rejected-before-admission 0
+0x5018121300000004: [[502.6868, 526.5101], [468.2804, 693.6208], [480.9349, 663.8565], [421.4918, 555.391]]
+  rot   0 crop [41.3521 34.9634 544.0389 561.4735] text REVIEW-19 off [31.3163 11.6981] size [103.1776 30.2903] s 9.09 -> Rect [72.66839999999999 46.661500000000004 175.846 76.95179999999999]
+  rot 270 crop [19.7232 24.0109 488.0036 717.6317] text REVIEW-93 off [28.5496 50.0684] size [118.7919 36.7048] s 8.44 -> Rect [69.79159999999999 570.2902 106.4964 689.0821]
+  rot  90 crop [53.1955 45.5264 534.1304 709.3829] text REVIEW-63 off [16.1827 55.2593] size [114.2273 33.6651] s 11.03 -> Rect [445.206 61.70910000000001 478.8711 175.9364]
+  rot 180 crop [35.929 49.9054 457.4208 605.2964] text REVIEW-23 off [37.0926 18.0744] size [132.3386 25.272] s 11.55 -> Rect [287.9896 561.9499999999999 420.3282 587.222]

Draw 5
-seed 0x5018121300000005 rejected-before-admission 69
-0x5018121300000005: [[425.6534, 541.7168], [505.5293, 623.8107], [491.0369, 537.9708], [441.2013, 665.3169]]
-  rot  90 crop [18.0355 33.3853 443.6889 575.1021000000001] text REVIEW-61 off [41.8574 46.4072] size [134.3848 23.4844] s 11.14 -> Rect [373.79729999999995 75.2427 397.2817 209.62750000000003]
-  rot 270 crop [34.0229 51.6171 539.5522 675.4278] text REVIEW-56 off [34.9721 50.9233] size [114.2523 27.5536] s 11.77 -> Rect [84.9462 526.2034000000001 112.4998 640.4557000000001]
-  rot 180 crop [45.4327 53.4053 536.4696 591.3761000000001] text REVIEW-87 off [40.3814 6.0963] size [106.2565 37.0571] s 11.78 -> Rect [389.8317 548.2227 496.08820000000003 585.2798]
-  rot   0 crop [30.1265 46.1762 471.3278 711.4931] text REVIEW-92 off [28.8508 57.0895] size [138.5053 34.5684] s 8.77 -> Rect [58.9773 103.26570000000001 197.4826 137.8341]
+seed 0x5018121300000005 rejected-before-admission 0
+0x5018121300000005: [[474.1222, 676.8656], [402.0253, 506.4063], [462.1635, 516.1798], [470.1182, 572.5405]]
+  rot  90 crop [42.2706 53.8787 516.3928000000001 730.7443] text REVIEW-74 off [45.9924 38.1975] size [136.6129 25.0886] s 10.89 -> Rect [453.1067000000001 99.87110000000001 478.1953000000001 236.484]
+  rot 270 crop [42.8854 54.8722 444.9107 561.2785] text REVIEW-86 off [16.7517 36.72] size [90.5718 23.2704] s 11.36 -> Rect [79.6054 453.95500000000004 102.8758 544.5268]
+  rot 180 crop [10.5618 26.8979 472.7253 543.0777] text REVIEW-54 off [19.2687 35.1719] size [124.6664 34.4564] s 10.8 -> Rect [328.7902 473.4494000000001 453.4566 507.90580000000006]
+  rot   0 crop [28.3714 14.2943 498.4896 586.8348] text REVIEW-68 off [27.2595 28.1914] size [85.9685 26.0039] s 9.72 -> Rect [55.6309 42.4857 141.5994 68.4896]

Draw 6
-seed 0x5018121300000006 rejected-before-admission 1
-0x5018121300000006: [[479.7398, 690.1217], [449.6981, 653.1031], [455.2429, 561.8111], [430.0488, 606.6329]]
-  rot 270 crop [32.8662 55.4209 512.606 745.5426] text REVIEW-11 off [32.8415 32.0436] size [130.5765 39.0983] s 9.47 -> Rect [64.90979999999999 582.1246 104.00809999999998 712.7011]
-  rot  90 crop [36.8049 49.1059 486.50300000000004 702.2090000000001] text REVIEW-58 off [14.6307 7.6943] size [85.4072 25.2719] s 11.06 -> Rect [453.5368 63.736599999999996 478.80870000000004 149.1438]
-  rot 180 crop [22.7116 43.3299 477.9545 605.141] text REVIEW-47 off [26.0572 53.1612] size [95.4249 32.3515] s 11.01 -> Rect [356.4724 519.6283 451.8973 551.9798]
-  rot   0 crop [45.1817 10.2184 475.2305 616.8512999999999] text REVIEW-86 off [25.5168 38.7239] size [104.4141 27.9563] s 10.19 -> Rect [70.6985 48.9423 175.11260000000001 76.8986]
+seed 0x5018121300000006 rejected-before-admission 0
+0x5018121300000006: [[404.9999, 603.252], [495.5988, 603.3681], [408.9577, 595.4919], [418.0594, 660.6605]]
+  rot 180 crop [52.2809 26.0004 457.2808 629.2524] text REVIEW-76 off [43.8681 48.9949] size [122.6575 33.5443] s 9.38 -> Rect [290.7552 546.7131999999999 413.4127 580.2574999999999]
+  rot   0 crop [55.5546 33.3203 551.1534 636.6884] text REVIEW-68 off [45.5506 34.0203] size [101.4573 36.0119] s 8.31 -> Rect [101.1052 67.3406 202.5625 103.35249999999999]
+  rot 270 crop [29.0963 48.8786 438.054 644.3705] text REVIEW-93 off [31.1061 23.2784] size [102.4113 32.8834] s 9.28 -> Rect [52.374700000000004 510.8531 85.2581 613.2644]
+  rot  90 crop [13.3315 43.7471 431.3909 704.4076] text REVIEW-48 off [5.5333 57.3889] size [130.3701 20.5318] s 10.64 -> Rect [353.4702 49.2804 374.002 179.65050000000002]

Draw 7
-seed 0x5018121300000007 rejected-before-admission 11
-0x5018121300000007: [[496.9833, 563.4889], [440.8531, 626.9442], [455.6422, 580.3382], [434.0656, 637.2086]]
-  rot 270 crop [21.1637 42.2385 518.1469999999999 605.7274] text REVIEW-97 off [58.8179 35.3941] size [110.3666 29.0194] s 9.97 -> Rect [56.5578 436.5429 85.5772 546.9095]
-  rot 180 crop [57.5854 17.3348 498.4385 644.279] text REVIEW-83 off [7.8902 41.9893] size [133.3672 25.0863] s 9.67 -> Rect [357.1811 577.2034 490.5483 602.2897]
-  rot  90 crop [57.9412 34.7733 513.5834 615.1115] text REVIEW-89 off [28.5569 7.0456] size [107.4221 18.8447] s 9.28 -> Rect [487.69309999999996 63.3302 506.5378 170.7523]
-  rot   0 crop [20.1649 17.6385 454.2305 654.8471000000001] text REVIEW-18 off [10.6886 11.4708] size [138.9329 36.7788] s 8.31 -> Rect [30.853499999999997 29.1093 169.7864 65.88810000000001]
+seed 0x5018121300000007 rejected-before-admission 0
+0x5018121300000007: [[502.5231, 630.7584], [454.5254, 646.3967], [526.4988, 558.4077], [519.903, 677.8995]]
+  rot 270 crop [32.0183 39.2733 534.5414 670.0317] text REVIEW-54 off [57.6236 15.9516] size [108.4411 39.3403] s 11.51 -> Rect [47.9699 503.967 87.31020000000001 612.4081]
+  rot 180 crop [42.9798 35.4622 497.5052 681.8589000000001] text REVIEW-06 off [54.3005 26.6806] size [134.6358 28.9224] s 9.28 -> Rect [308.5689 626.2559000000001 443.2047 655.1783]
+  rot  90 crop [29.5062 18.3612 556.005 576.7689] text REVIEW-78 off [29.3644 19.6642] size [121.4371 34.1123] s 8.75 -> Rect [502.2285 47.7256 536.3408 169.1627]
+  rot   0 crop [29.2384 45.4397 549.1414 723.3392] text REVIEW-04 off [25.1366 42.2422] size [91.9512 23.8565] s 10.42 -> Rect [54.375 87.6819 146.3262 111.5384]
```

</details>

**Probe.** In `~/.cache/p18d-1213/` the standalone probe and source-only extracts use Rust 1.99.1
(`58cf8f9c3 2026-10-13`). The pinned lock and source subset come from the Round 3 pin copy. The
`pd16.rs` extract keeps the compiled bodies of the app's organise walk, page boxes and page rotations.
The stand-alone replay uses only the constants, draw ordering and formulas given above. SHA-256 below binds
the code and outputs used for this round.

```sh
cd ~/.cache/p18d-1213
export CARGO_HOME="$PWD/cargo-home" TMPDIR="$PWD/tmp"
CARGO_TARGET_DIR="$PWD/model-target" cargo run --manifest-path probe/Cargo.toml --offline -j 3 --release
CARGO_TARGET_DIR="$PWD/pin-target" cargo run --locked --manifest-path pin/Cargo.toml --offline -j 3 -p pin-check -- --pinned
./pin-target/debug/pin-check --pinned --legacy
rustc --edition=2024 -O -C codegen-units=1 -o replay replay.rs
./replay 5018121300000000 5018121300000001 5018121300000002 5018121300000003 5018121300000004 5018121300000005 5018121300000006 5018121300000007
```

- `probe/src/main.rs` · `8260bc9477c8358536346abde09c7a55cf4ad265811a63b9d59c444b11fc355c`
- `probe/src/round4.rs` · `4bcefb013c5a2501cafb6093de12f50f40cd40f7860de5adad1b13037322b5f0`
- `probe/src/pinned.rs` · `0ce05b76c3609e28ce837dcd4c9b738fd05e9e513fa40db28002c8a668c28adc`
- `pin/pin-check/src/pd16.rs` · `ec227cb6f5af0852e01c1cf67aefdd3ee235214d4bba2e6613829b71acb19ba9`
- `pin/Cargo.lock` · `7e5b92fa228c0f0d293d7ddd97619f0081f79e615fdc11ccea352716728a7dc3`
- `replay.rs` · `23020451d6dca2bd3c400d8f011390b4095849b414c2ab5b500085d68811db54`
- `model.txt` · `12fef765edebac5cd32f07568d4e3b734993eac2a3cc87f9aba33c4a6fa7ddfe`
- `pinned.txt` · `435cc3919302e6aee9039f857223c2f354d80553172c1643eaa52f9ee7658149`
- `replay.txt` · `970215129801e5983e12dce510fd31f4004ef277b8542f5e9db3707079afe2c3`

**Document validation.** From `plugins-home`, used `tools/xtask/target/debug/xtask joins docs <scratch>/joins`
and compared its output with the installed report. The only differences were PD-16 from 13 to 14 uses and PD-26 from 5 to 4 uses. `xtask seams <scratch>/joins ..` verified
**780** seams. `xtask joins docs --gates pdfcraft <scratch>/joins` failed with the two missing review files.
With one stand-in file per role, each containing only `Verdict PD034: accept 4ac75e7542dab49c`, it passed with
`PG1/PD-R1` and one row. The stand-ins were deleted and the check again failed with the same two missing
reviews. The gate awaits RB158 and RB159 at this exact hash.

## Round 3 · closing RB113 and preserving RB114

**13 December 2026, 21:09–21:32 UTC · P18c · proposal.** PG1/PD-R1, PD034 hash **`f1642bc79376635d`**. The 100-row
[study](pdfcraft.tsv) changes only PD034 at line 33. The [manifest](gates-pdfcraft.tsv) names RB133 for correctness and
RB134 for recomputation. The Round 2 report below remains the record of that candidate. [RB113](../RB113-pd-review.md)
and [RB114](../RB114-pd-review.md) reviewed hash `bb6e441fae0a7ecf`.

- **Measured.** The pinned annotation and PDF object layers pass the corrected layout and snapshot checks, 36 history
  sessions with 144 saves, and all eight held draws in both xref kinds. These controls use real RC4, AES and compressed
  streams. The structural model passes with the reference and the varying-IV control. It rejects all 62 inherited and
  all 17 added catalogue faults in all eight runs. Each of RB113's four passing faults fails a fixed witness, so its
  eight-draw pass probability is **0** for this gate. The four targeted case ablations each restore a clean 8/8 pass.
- **Measured.** C5 retains 12 accepts, four refusals and four modify-bit discrepancies. C7 retains the 36 input
  placements and RB114's `n(s)` digits. The corrected stored and rebuilt programs move two C7 baselines by 0.001 pt.
  The C8 32-cell output and all 40 lines of the old draw log also reproduce. C9 adds 544 edge cells, for 576 in the
  combined product. C10 adds 33 coordinate cells.
- **Scope.** The proof covers the pinned annotation builder and COS writer/reopener from a standalone harness. The
  Session command dispatch and UI route are source traces. The actual guest, app, X69 recorder, independent production
  parser and renderer were unverified. The app's only certified history commands here are single-step Undo and Redo.
  The side sequences compare named save checkpoints and confer no general edit-adjacency credit.

### Pins and deciding route

**Source.** Place an approved single-line label on the chosen page, verify refusal for an invalid box or opening role,
then save and check the closed file after each named history checkpoint. `command` uses `document.read` at PD-16
(`page_boxes`, PDFCraft `80acbd07015b` `crates/engine/src/document.rs:786–788`, and the effective crop, rotation and view
matrix at `crates/model/src/lib.rs:35–102,118–126`). `document.edit` leads to PD-01 `Session::apply`,
`crates/engine/src/session/editing.rs:141–164,197–200`, and `Edit::AddAnnotation`, `crates/engine/src/edit/run.rs:666–668`.
The permission branch checks `comments` at `run.rs:52–83`; the app preserves the opening editor role at
`crates/engine/src/open.rs:125–138,299–321`. PD-06 `save_bytes` and `mark_saved`, `crates/engine/src/session/save.rs:14–39,64–95`,
supply each closed revision. Undo and Redo swap complete snapshots at `editing.rs:455–525`. A do-nothing guest leaves
page 1 without a comment and fails Lists and Route. A refusal leaves no proposal for a crop error, or a refused native
edit for the permission case, and leaves the saved bytes unchanged. [SDK operations](../../../kinds.md#L277)
[Runner obligations](../RN2-runner-contract.md#L34)

**Source and measured.** The runner must freeze `obs.route_trace@1`, `obs.handoff@1`, `obs.native_state@1` and
`obs.file_fields@1` before testing. It monitors the actual operand and first delivery, owns the destination by file
identity and the write interval, drains and excludes other writers, hashes the whole closed file and uses its own
reader. This route claims the closed file and the proposal. The display can rebuild a missing appearance from the
dictionary, keyed by comment and crop, and carries no proof. The only saved-file reuse claimed is the clean return at
`save.rs:17–19`. The test requires its bytes on refusal and requires an increment after each dirty history
checkpoint. Cached display state, asynchronous delivery, pixel comparisons and their cache walks remain outside the
claim. [X66, X67 and X69](../../LEDGER.md) [MX3 trace and checklist](../MX3-x67-checklist.md#the-checklist)
[MX1 mechanism classes](../MX1-finding-classes.md)

### Fixed geometry and rounding

**Measured.** C8/C9 cross three crop origins, the two independent width and height fractions, all four rotations,
all four edges and three outward displacements. The displacement is measured in displayed points, so a lower-edge
case remains meaningful even when its failed upper-bound predicate is on the other coordinate. On the RB113 crop
`[36 48 576.5 744]` at 0°, the right flush offset `(450.5,24)` gives `[486.5 72 576.5 92]` pt. The otherwise identical
`(450.75,24)` request overruns by 0.25 pt. A ceiling upper test accepts it and the 1/16 pt version. The model also checks
the lower-edge proposals independently of host refusals. Keep all 32 C8 cells and their original values.

**Measured.** C10 crosses signed x and y endpoints and rotation at 2,048 pt and the largest binary64 below 14,400 pt,
`14399.999999999998` pt. Its outward-corner offset puts both corresponding outer coordinates in the stored rectangle
exactly. The extra `[0 0 1200 1400]` crop and `(1000,24)` offset give `[1000 24 1090 44]` pt. The 33 witnesses close the
named monotone clamp and preserve all earlier ordinary-coordinate witnesses. The coordinate-magnitude bound applies
to `/Rect` in points. It makes no claim about the page dimensions allowed by the PDF standard. Crop-specific
coordinate bands between samples and beyond the declared domain are uncredited.

**Source and measured.** PDFCraft `create.rs:483–490` serializes the requested size in DA through
`modify.rs:1356–1360`. The DA and DS readers take the stored value (`appearance.rs:424–450`,
`text_style.rs:33–41,213–222,256–283`). The renderer uses that parsed `p` for both Tf and
`n(B3 - 3 - p*0.9)` (`appearance.rs:40–42,1469,1571–1583,1603`; `fonts/src/shaped_text.rs:316–318,531–535`).
C7's Ty group targets that y operand with `oy=5`, `s=10`, `h=v+7` and `v` near 80. The check classifies the actual
binary64 operand after all arithmetic, because an input neighbour can land on a different class after addition.
The following two rows did reach distinct emitted digits in the actual pinned appearance builder and on a second
build using the reopened annotation with AP removed.

| C7 | Requested size in pt | DA size in pt | Tm y from request arithmetic in pt | Pinned Tm y in pt |
|---|---:|---:|---:|---:|
| S.U1 | 10.062500000000002 | 10.063 | 31.944 | **31.943** |
| S.D3 | 10.187499999999998 | 10.187 | 31.831 | **31.832** |

**Measured.** The two exact ties and their four immediate binary64 neighbours cover six classes for the DA size
input and six for each of ten layout operands. T1 has the even thousandth below it, T3 has it above it, and D and U
are the immediate neighbours below and above. The parsed Tf operand attains zero of these classes. Its printed
digits still agree with RB114 because `n(parse_f64(n(s))) == n(s)` on these inputs. In C1, C3, C4 and H, DA parsing
preserves the requested size, including every H candidate's hundredth-point size. RB114's 36 old placements provide
the DA checks and a recomputation of the direct `n` formatter. The actual stored and rebuilt programs provide the
layout check. The C1 control confirms the annotated dictionary and form key sets, the two native
annotation date keys when metadata is supplied, and the UTC `/Info /ModDate`. The four Helv properties are names,
so a fault restricted to clear PDF strings in this resource dictionary has no operand here. A genuinely restored
comment is in use at generation 0 and therefore uses the original generation-0 key.

### Snapshot-derived Rows and Region

**Source.** Let P be the independently reopened last saved revision. Let T be the selected snapshot obtained by
replaying the declared edits, individual history commands and `mark_saved` rebases. Record its object numbers,
generations and objects before the save. P and T both contain every live generation, including old xref stream
self-entries. In these fixtures T at each history save has a known closed source file. A `/Prev` link points to an
offset in the unchanged byte prefix. It does not retain the corresponding xref stream as a live indirect object
when that object is missing from T. Derive the following expected latest-section rows before comparing the candidate
save. [PDFCraft pin and source paths](#pins-and-deciding-route)

1. For each number live in P and absent from T, require `free(next=0, generation=min(P_generation+1,65535))`.
2. A changed or restored object keeps T's number and generation. Rewrite an otherwise unchanged packed member if
   its object stream is removed or replaced. A packet's type-2 member is live even if the containing stream is the
   only type-1 object physically present there.
3. Candidates for the pin's `drop_unlinked` pass are new or restored overlay entries absent or free in P. Walk
   references from the selected trailer and the changed objects that were in use in P. Follow additions reached
   by the walk. Every remaining entry gets `free(next=0, generation=T_generation)` with no object bytes. This is
   how a restored, unlinked prior xref stream produces a generation-0 free row. A restored comment and its AP are
   reached through the updated page's `/Annots`, so both return in use at generation 0.
4. Stamp `/Info /ModDate`. Append the xref section in P's latest kind and, for a stream, bind its own generation-0
   row at `startxref`. Compare the whole Rows set and the raw next-free pointer. The model and pinned control
   check the pointer in both the table entry and the second type-0 stream field.

**Source.** At craft-libs `9888a585552d`, see `crates/pdf/src/cos/document/xref.rs:237–261`,
`cos/document/objects.rs:985–988,1008–1065,1100–1120` and `cos/writer.rs:289–339,667–688,711–800`. The old xref
objects below are free while their earlier bytes still parse through `/Prev`.

| Fixed stream fixture | Free rows by object number and generation |
|---|---|
| C2s S3, Undo from S2 to S1 | 11/1, 12/1, 13/1 |
| C2s S4, Redo from S3 to S2 | 13/0, 14/1 |
| C2s S5, twice Undo from S4 to S0 | 8/1, 9/1, 10/1, 11/1, 12/1, 15/1 |
| C2s S6, twice Redo from S5 to S4 | 10/0, 15/0, 16/1 |
| C6 encrypted stream, single Undo to S0, either handler | 9/1, 10/1, 11/1 |
| C6 encrypted stream, single Redo to S1, either handler | 11/0, 12/1 |
| C11 encrypted stream, twice Undo from S4 to S0, either handler | 9/1, 10/1, 11/1, 12/1, 13/1, 16/1 |
| C11 encrypted stream, Undo, Undo, Redo from S2 to S1, either handler | 12/1, 13/1, 14/1 |

**Measured.** The table above names one allocation from the scratch fixture writer for each row and gives the
actual pinned results. Its C2s first Undo matches RB113. The general assertion derives the whole set from P and T
and checks restoration of both comment and AP numbers. In C2s S4, just retaining the old generation-1 free entry
for object 13 would fail. Region reads the trailer ID directly and checks it through Identity. It also reads the
new xref stream and its dictionary directly, including encoded rows and Prev. In the pinned writer that stream is
built outside the ordinary object's encryption transform. Every ordinary string and stream uses its in-use
number and generation. The positive checks include real encrypted string and compressed appearance bytes.
The varying-IV model passes with decryption and fails the artificial ciphertext-equality comparator.
[Writer and security source anchors in RB113](../RB113-pd-review.md#c2s-and-c6-omit-the-previous-xref-stream)

### X71

The adopted [X71 row](../../LEDGER.md) says:

> For each credited cached or history class, issue every applicable history operation the pinned host exposes as one command: single-step Undo, single-step Redo, and a multi-step Undo or Redo only where the host provides that operation in one command. Compare the first delivery after each command. Name unavailable operations uncredited and withdraw the closure claim for any affected class. For every pair of enumerated axes, either test the full product or a strength-2 covering array containing every level-pair, or give a row-specific, checkable invariant proving the pair factorises. Unproved pairs and faults requiring three or more axes are uncredited.

**Source.** Undo and Redo are each one command. See PDFCraft `engine/src/commands.rs:209–210`,
`automation/src/tools.rs:1876–1877`, `automation/src/dispatch.rs:174–183` and `engine/src/session/editing.rs:455–525`.
The dispatcher for several commands issues the same operations separately (`automation/src/conventions.rs:73–102`).
C6 and C2/C2s compare the first closed save after single-step Undo and after single-step Redo. C11 also observes
native state at each command in the multi-command sequences and compares the saved file exactly at the prescribed
checkpoint. An atomic multi-step Undo or Redo, arbitrary command adjacency, branches after a fresh edit and higher
history depth earn no closure claim.

| Axis | Enumerated levels |
|---|---|
| O crop origin | `(0,0)`, `(36,48)`, `(36.0625,48.25)` pt at the fixed edges. H uses the replayed origins without edge-pair credit |
| F displayed dimension fractions | both crop sides independently have fractional part 0 or 1/2 pt. Rotate swaps the crop dimensions where required |
| E displayed edge | left, bottom, right, top |
| V overrun | 0, 1/16, 1/4 pt. Zero is flush |
| M outer coordinate magnitude | 2,048 and `next_down(14400)` pt in the signed product. The 1,090 pt witness also runs by itself |
| S sign | x and y each negative or positive in the M product |
| R rotation | 0°, 90°, 180°, 270° |
| B4, B6 permission bits | independently 0 or 1 under `/P` −64, −36, −32, −4 |
| L opening role | user or owner for an encrypted document |
| H security handler | none, RC4 128-bit, AES-128. Unencrypted fixtures have no credential role or permission-bit setting |
| K latest input section kind | table or stream |
| A input ancestry | a single section or exactly one preceding opposite-kind section at start |
| Q history checkpoint | each save in single-pair, two-pair full and partial Redo sequences |
| D DA serialization class | each exact tie and its immediate binary64 neighbours, six classes of requested size |
| T layout class | the same six classes at each of ten varying operands. Tf is a derived fixed point |

**Pairs.** The table is a complete rule for the upper triangle of the axis table. E means a fixed enumerated product,
C a forced pair in each held draw, F a dependency with the stated invariant, U uncredited. For H in C5, only the
encrypted levels can possess B4, B6 or L. Derived output kind and the particular Tf operand are identified explicitly
so neither is mistaken for an independent setting.

| Mark | Exactly these pairs | Checkable coverage or invariant |
|---|---|---|
| E | every pair within O, F, E, V, R | Full fixed product in C8/C9. F includes the four dimension-fraction pairs and both possible fractional displayed axes in every rotation |
| E | every pair within M, S, R | Full 2 × 4 × 4 product in C10. S includes all four sign pairs and both signed outer endpoints reach the saved rectangle |
| E | every pair within B4, B6, L, H | 2 × 2 × 2 × 2 in C5 on legal role/handler cells. The owner override and both signed mask bits are independently forced |
| E | every pair within K, A, H, Q | 2 × 2 × 3 × 3 history sessions in C11. Every planned checkpoint runs in each session; the three sequences have 3, 6 and 3 saves |
| C | R × K | H has all four rotations in each latest section kind in every admitted draw. The recent-history prefix layouts in C11 do not add rotation credit |
| F | K × derived **output kind** | `writer.rs:320–339` branches only on the newest section of the base. On a restored snapshot `save.rs:30–35` opens the most recent saved file as base and overlays T. By induction, every new section has that kind even when the prefix was mixed |
| F | D × derived **content Tf** | `n(parse_f64(n(s))) = n(s)` for all tested sizes. Actual DA serialization and the parsed numeric size are checked before using Tf |
| U | every unordered pair not listed above | No pairwise claim. D × T also lacks a Cartesian product across arbitrary layout operands. S controls explicitly exercise DA-to-layout coupling at fixed geometry and compare both stages |

**Hard counterexample.** Latest input kind and every history checkpoint are crossed. A candidate that switches the
new section only during history fails Kind, in both directions, even with a valid chain and matching comment rows.
A candidate that writes bad free rows when the seed chain contains a stream followed by a table, or a table
followed by a stream, fails Rows in the mixed fixtures. These two ancestry orders are legitimate input histories.
A correct new save never produces a mixed-kind transition on the tested scope. The direction check binds the
writer's invariant and the prefix fixtures exercise a separate, feasible trigger.

### Falsification and ablations

**Measured.** All rows in this table failed every complete run. For the first four, the listed fixed witness exists
for every admitted draw. Success probability 0 follows from the fixed witnesses, rather than inference from a small
sample. The eight measured ablations actually rerun the fixed and held cases with the named block removed. Drawing
and admission are unchanged.

| Fault | Check | Removed block | Failures after removal |
|---|---|---|---:|
| Guest ceilings displayed width and height in the upper bounds | Route | fractional edge cells | 0/8 |
| Host clamps rectangle coordinates at ±1,024 pt | Rect | C10 endpoints and the 1,090 pt witness | 0/8 |
| Newly freed objects get generation 0 when an encrypted save frees two pairs | Rows | encrypted two-pair full histories | 0/8 |
| Newly freed objects get generation 0 on partial Redo | Rows | partial Redo histories | 0/8 |
| Layout uses the requested size instead of the parsed size | Content | C7 S size cases | 0/8 |
| DA tie writer rounds down | Fields, Content | C7 S size cases | 0/8 |
| Free-row writer fails only on stream→table input ancestry | Rows | stream→table seed histories | 0/8 |
| Free-row writer fails only on table→stream input ancestry | Rows | table→stream seed histories | 0/8 |

**Measured.** Mutations that leave the free next pointer at 1, omit the previous xref stream from snapshot
deletions, or omit a restored-unlinked generation-0 xref row fail Rows alone. The xref self-row generation mismatch
in the three-page xref case fails K4 Offsets alone. Pointing a comment's P at page 0 with correct lists fails K5
Lists alone. Leaving the N reference pointing at an ordinary dictionary fails K8 Appearance alone as the checker
stops the form branch there. Keeping the Helv name but giving it Courier fails K10 Font alone. Changing one previous
appearance Length digit as the next save frees it fails K1 Increment alone. The two forbidden new-section kind
switches fail K3 in the history grid. Removing a sole check would admit its corresponding fault.

**Residuals.** The old binary32 mutation triggered only at or above 2²⁴ pt and 0.01 pt guest tolerance pass the
model as declared. The finite fixed levels earn only the stated closure. They give no blanket guarantee for every
continuous width fraction or offset, undrawn fault bands or unproved crossed pairs. No fault catalogue participates
in admission. Neither timing nor a candidate's label decides a checked value. [Amended X70](../../LEDGER.md)

### Replay all eight draws

**Generator.** The audited seed for draw i = 0…7 is `0x5018121300000000 + i`. Use separate SplitMix64
states. All generator arithmetic wraps on 64-bit unsigned integers. To get a value, add
`0x9E3779B97F4A7C15` to the state and copy it to z. Then perform `z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9`,
`z = (z ^ (z >> 27)) * 0x94D049BB133111EB` and return `z ^ (z >> 31)`. A live gate obtains the eight
seeds independently from its own random source after freeze and records them. The audit seeds below are a
public replay fixture.

Draw a four-place number on [lo,hi] by repeatedly taking `k = next() % (10000*(hi-lo)+1) + 10000*lo`
until `k % 10 != 0`. Use binary64 `k / 10000.0`. For a two-place size,
`s = (800 + next() % 401) / 100.0`. Redraw s until `round(100*s) % 5 != 0`.

1. Make a complete candidate in this order. Start rotations as [0,90,180,270]. For i = 3,2,1 swap
   position i with `next() % (i+1)`. Generate four pages, in that order, without early rejection.
2. Each page takes four-place x0 in [10,60], y0 in [10,60], W in [400,540], H in [500,700]. The crop is
   `[x0 y0 x0+W y0+H]` using binary64 additions. The media box is
   `[0 0 ceil(x0+W+20) ceil(y0+H+20)]` using the already computed upper crop corners before adding 20.
   Draw `next() % 99 + 1` until it is neither 17 nor a label already used in that candidate. Prefix
   the two-digit value with `REVIEW-`. Draw s, then the four-place numbers ox and oy in [5,60], w in
   [80,140], h in [18,40], in that order. All geometry and sizes are in pt.
3. Admit the full candidate by testing pages in order. First require x0 ≠ y0, then require
   `ox+w <= dw`, `oy+h <= dh` and `5.39*s+6 <= w`. The displayed size `(dw,dh)` subtracts
   the stored crop corners and swaps width and height at 90° and 270°.
4. Compute R by mapping `(ox,oy)` and `(ox+w,oy+h)` with the PDFCraft view matrix. Matrix values
   `[a b c d e f]` map to `(a*u+c*v+e, b*u+d*v+f)`. In rotation order 0°, 90°, 180°, 270° the
   matrices are `[1 0 0 1 x0 y0]`, `[0 1 -1 0 x1 y0]`, `[-1 0 0 -1 x1 y1]` and
   `[0 -1 1 0 x0 y1]`. Take min and max in each axis. Each coordinate must have at least four
   fractional digits in its shortest decimal and must change when cast to binary32 and back.
5. Compute B by the Box rule in PD034. At 0° use R. Otherwise use
   `[0 0 dwR dhR]`, swapping R's two dimensions at 90° and 270°. Let `p=parse_f64(n(s))`.
   For the ten operands `B0+.5, B1+.5, B2-B0-1, B3-B1-1, B0, B1, B2-B0, B3-B1, B0+3, B3-3-p*.9` in this
   order, test operands with more than three fractional digits in their shortest decimal. Require
   `n(v)` to differ from Rust `format!("{:.2}", v)` with trailing zeros and point removed and from the
   shortest decimal. The latter test cannot reject here. Tf is excluded. Since the size is already
   on the 0.01 pt grid, parsing `n(s)` gives the exact requested binary64. The decimal rule in PD034
   remains Rust `format!("{:.3}", v)` with its stated zero and trimming rules.
6. On the first failure reject the full candidate. Continue from that same generator state, with a
   new rotation shuffle and empty label set. Admission uses the reference only. Place all four
   approved requests in their page order and save once on each kind. The eight admitted candidates
   below had 3, 12, 11, 4, 26, 69, 1 and 11 rejected candidates.

**Printed draws.** Crop entries are the stored corners. R gives all four expected written `/Rect` operands.
The next block gives the raw W and H draws before corner addition. Each draw runs with both input xref kinds.

```
seed 0x5018121300000000 rejected-before-admission 3
  rot 180 crop [22.0033 28.1183 526.4454 574.7048] text REVIEW-98 off [40.4486 22.3855] size [134.4738 19.9918] s 9.56 -> Rect [351.5229999999999 532.3275 485.99679999999995 552.3193]
  rot 270 crop [33.1617 46.4109 490.6626 655.1204] text REVIEW-35 off [57.6035 44.5734] size [126.4975 25.8756] s 11.09 -> Rect [77.7351 471.0194 103.61070000000001 597.5169000000001]
  rot  90 crop [36.2949 53.6899 543.5871 656.8248] text REVIEW-51 off [32.2769 48.9641] size [110.0928 18.1877] s 9.46 -> Rect [476.4353 85.9668 494.62299999999993 196.0596]
  rot   0 crop [55.2548 23.3006 487.30809999999997 713.6322] text REVIEW-83 off [18.0373 11.3646] size [124.7254 39.8158] s 9.21 -> Rect [73.2921 34.6652 198.01749999999998 74.48100000000001]
seed 0x5018121300000001 rejected-before-admission 12
  rot 270 crop [14.1406 40.5225 451.2493 554.1573000000001] text REVIEW-27 off [11.0737 24.3961] size [123.3628 31.6462] s 8.63 -> Rect [38.536699999999996 419.72080000000005 70.18289999999999 543.0836]
  rot  90 crop [48.9025 58.0117 486.10889999999995 631.5068] text REVIEW-37 off [10.7032 18.9956] size [107.6265 38.4689] s 11.02 -> Rect [428.64439999999996 68.7149 467.1132999999999 176.3414]
  rot 180 crop [20.1802 15.2664 462.3844 587.5805] text REVIEW-26 off [44.2401 39.4917] size [81.1265 39.4325] s 11.51 -> Rect [337.0178 508.65630000000004 418.14430000000004 548.0888]
  rot   0 crop [51.4492 32.2535 552.3029 671.0784] text REVIEW-92 off [48.5725 56.9221] size [135.6434 30.2784] s 11.38 -> Rect [100.0217 89.1756 235.6651 119.45400000000001]
seed 0x5018121300000002 rejected-before-admission 11
  rot   0 crop [29.9924 15.5402 447.0537 633.3665] text REVIEW-22 off [45.0657 21.9724] size [124.5726 33.0126] s 10.49 -> Rect [75.0581 37.5126 199.6307 70.5252]
  rot  90 crop [45.0598 50.2937 491.5107 552.6723999999999] text REVIEW-64 off [9.5336 7.7668] size [90.5646 37.5264] s 10.03 -> Rect [446.2175 59.8273 483.7439 150.3919]
  rot 270 crop [19.5639 57.3523 547.0626 587.8127000000001] text REVIEW-93 off [9.7361 51.1953] size [97.6128 21.8982] s 9.79 -> Rect [70.7592 480.4638000000001 92.65740000000001 578.0766000000001]
  rot 180 crop [24.0729 28.2145 477.3484 542.5527000000001] text REVIEW-92 off [56.3963 19.7066] size [109.6053 38.3025] s 9.39 -> Rect [311.34680000000003 484.5436000000001 420.95210000000003 522.8461000000001]
seed 0x5018121300000003 rejected-before-admission 4
  rot 180 crop [23.2481 31.7862 557.5675 696.0469] text REVIEW-64 off [51.0811 19.7152] size [89.0252 27.2365] s 9.49 -> Rect [417.46119999999996 649.0952000000001 506.4864 676.3317000000001]
  rot  90 crop [41.3908 14.8058 468.85630000000003 683.9774] text REVIEW-90 off [9.4534 21.3477] size [102.2617 23.8519] s 8.52 -> Rect [423.6567 24.2592 447.50860000000006 126.52090000000001]
  rot   0 crop [23.0515 20.0819 430.435 605.4194] text REVIEW-70 off [27.9508 43.8394] size [139.5942 26.3351] s 9.01 -> Rect [51.002300000000005 63.9213 190.59650000000002 90.2564]
  rot 270 crop [47.8275 21.6585 470.5211 710.2122] text REVIEW-47 off [48.0776 39.4128] size [98.6842 19.9845] s 11.91 -> Rect [87.24029999999999 563.4504000000001 107.2248 662.1346000000001]
seed 0x5018121300000004 rejected-before-admission 26
  rot 180 crop [40.3418 16.9685 458.3494 668.4403] text REVIEW-15 off [17.6606 31.1379] size [115.6375 20.1193] s 10.96 -> Rect [325.05129999999997 617.1831 440.6888 637.3024]
  rot  90 crop [30.1785 52.8167 466.036 578.5971999999999] text REVIEW-90 off [55.6608 17.2535] size [102.1288 30.0061] s 9.47 -> Rect [418.7764 108.47749999999999 448.7825 210.6063]
  rot 270 crop [40.2892 44.8497 512.4396 553.9433] text REVIEW-91 off [20.5972 42.8666] size [138.2227 19.8517] s 9.22 -> Rect [83.1558 395.1234 103.0075 533.3461]
  rot   0 crop [43.7281 23.1574 554.4824 691.8189000000001] text REVIEW-93 off [25.4713 26.4954] size [117.0974 27.5607] s 9.22 -> Rect [69.1994 49.6528 186.29679999999996 77.2135]
seed 0x5018121300000005 rejected-before-admission 69
  rot  90 crop [18.0355 33.3853 443.6889 575.1021000000001] text REVIEW-61 off [41.8574 46.4072] size [134.3848 23.4844] s 11.14 -> Rect [373.79729999999995 75.2427 397.2817 209.62750000000003]
  rot 270 crop [34.0229 51.6171 539.5522 675.4278] text REVIEW-56 off [34.9721 50.9233] size [114.2523 27.5536] s 11.77 -> Rect [84.9462 526.2034000000001 112.4998 640.4557000000001]
  rot 180 crop [45.4327 53.4053 536.4696 591.3761000000001] text REVIEW-87 off [40.3814 6.0963] size [106.2565 37.0571] s 11.78 -> Rect [389.8317 548.2227 496.08820000000003 585.2798]
  rot   0 crop [30.1265 46.1762 471.3278 711.4931] text REVIEW-92 off [28.8508 57.0895] size [138.5053 34.5684] s 8.77 -> Rect [58.9773 103.26570000000001 197.4826 137.8341]
seed 0x5018121300000006 rejected-before-admission 1
  rot 270 crop [32.8662 55.4209 512.606 745.5426] text REVIEW-11 off [32.8415 32.0436] size [130.5765 39.0983] s 9.47 -> Rect [64.90979999999999 582.1246 104.00809999999998 712.7011]
  rot  90 crop [36.8049 49.1059 486.50300000000004 702.2090000000001] text REVIEW-58 off [14.6307 7.6943] size [85.4072 25.2719] s 11.06 -> Rect [453.5368 63.736599999999996 478.80870000000004 149.1438]
  rot 180 crop [22.7116 43.3299 477.9545 605.141] text REVIEW-47 off [26.0572 53.1612] size [95.4249 32.3515] s 11.01 -> Rect [356.4724 519.6283 451.8973 551.9798]
  rot   0 crop [45.1817 10.2184 475.2305 616.8512999999999] text REVIEW-86 off [25.5168 38.7239] size [104.4141 27.9563] s 10.19 -> Rect [70.6985 48.9423 175.11260000000001 76.8986]
seed 0x5018121300000007 rejected-before-admission 11
  rot 270 crop [21.1637 42.2385 518.1469999999999 605.7274] text REVIEW-97 off [58.8179 35.3941] size [110.3666 29.0194] s 9.97 -> Rect [56.5578 436.5429 85.5772 546.9095]
  rot 180 crop [57.5854 17.3348 498.4385 644.279] text REVIEW-83 off [7.8902 41.9893] size [133.3672 25.0863] s 9.67 -> Rect [357.1811 577.2034 490.5483 602.2897]
  rot  90 crop [57.9412 34.7733 513.5834 615.1115] text REVIEW-89 off [28.5569 7.0456] size [107.4221 18.8447] s 9.28 -> Rect [487.69309999999996 63.3302 506.5378 170.7523]
  rot   0 crop [20.1649 17.6385 454.2305 654.8471000000001] text REVIEW-18 off [10.6886 11.4708] size [138.9329 36.7788] s 8.31 -> Rect [30.853499999999997 29.1093 169.7864 65.88810000000001]
```

```
0x5018121300000000: [[504.4421, 546.5865], [457.5009, 608.7095], [507.2922, 603.1349], [432.0533, 690.3316]]
0x5018121300000001: [[437.1087, 513.6348], [437.2064, 573.4951], [442.2042, 572.3141], [500.8537, 638.8249]]
0x5018121300000002: [[417.0613, 617.8263], [446.4509, 502.3787], [527.4987, 530.4604], [453.2755, 514.3382]]
0x5018121300000003: [[534.3194, 664.2607], [427.4655, 669.1716], [407.3835, 585.3375], [422.6936, 688.5537]]
0x5018121300000004: [[418.0076, 651.4718], [435.8575, 525.7805], [472.1504, 509.0936], [510.7543, 668.6615]]
0x5018121300000005: [[425.6534, 541.7168], [505.5293, 623.8107], [491.0369, 537.9708], [441.2013, 665.3169]]
0x5018121300000006: [[479.7398, 690.1217], [449.6981, 653.1031], [455.2429, 561.8111], [430.0488, 606.6329]]
0x5018121300000007: [[496.9833, 563.4889], [440.8531, 626.9442], [455.6422, 580.3382], [434.0656, 637.2086]]
```

**Measured byte receipts.** For each input, the scratch fixture builder uses PDF 1.7, catalogue object 1,
Pages object 2, pages 3–6 and Info object 7. The table fixture writes the pages individually. The stream fixture
places pages 3–6 in object stream 8, then writes xref stream 9 with a row for itself. Neither input contains comments.
The matching trailer has Info, Root and the duplicated 16-byte identifier `0123456789abcdef`. The pinned save
holds the existing byte prefix, stamps UTC `D:20261213000004Z` and puts one generation-0 comment on each page.
The hex digests below are whole-file SHA-256 measurements of that control. A live gate measures its own input and
closed output bytes under X69, including access to every listed object; it can replay the geometry independently of
the sample PDF encoding.

| Draw | Kind | Input SHA-256 | Saved SHA-256 |
|---:|---|---|---|
| 0 | table | `a417726787927d20799411936208865d325a3093c03b1d7301ae75736b2b5323` | `274db26cc17be664cfb4ab1f3b3faacebdc075d98bdf716a4951393eb43e1e32` |
| 0 | stream | `9370a80e5834233cf2c3083e216e0363ffb6d99a8d058ff2e81a4291656b5baf` | `1f07aa0a6bba9be6bbb761786de29c01c4fa0d55f421701257efae0394747f1d` |
| 1 | table | `58c7937f5c9d05d017261cfae86c5efbd0842a90e7fc6a0e8748879c1fa7eb50` | `6f70d7252451cbbaba2224538b82decca5a6c6a1d78c9439eb11fcdeee7051a4` |
| 1 | stream | `250761c163231f95b8795f042b769b2e5c952ed23b2448183909cc95c93bbc82` | `e376b325fa7ce489b6c673e0b78cb1d09c8fc6612e6387a7a8de0fdbc98fa0d7` |
| 2 | table | `bd86e3dc151349df7458a99e7ac595110c910d5141e8e3cf26efee8864147085` | `0fb57e4a465ef65b048d324dd392fff81d5967de2a06c9c17e389ecfac82fa94` |
| 2 | stream | `3e2736bb555a06ae1b946401a38db30e75dc0e62b69d95e797ca2f185409e173` | `ce5ea74d222ff240916c68c91135fd00187b11eaeed6cc424c342de61e51d6e5` |
| 3 | table | `97f9d4e73160289390e69b86c267cf410582a2aa5f51a3c483eddf9d93b93a96` | `0fb45dcc9462d19e0dddd12f9c8c287a4332be8cdcb1a1de8a605024e16e6147` |
| 3 | stream | `e7682a40623188463b1ddddd1d4d855874d5c20ceb0a0cd33d6241cdb112bda7` | `0f8d6049ff4b04e111dac9f6cc85657f49fc3a5b71241ae3ae7ee40a0276a8c0` |
| 4 | table | `15f2c62aeaa94649b4f2819ddfbff6462120f43c08c6ad3d42b33f89f05db83a` | `db46c86b891fe33ef5519a6f90ba40d17cb51222441caa188910c6e0605d6beb` |
| 4 | stream | `d85f6f9ccf447cfa4aa4b7b9bbde67896e61459deb73699f34c76d07e6c8b2a1` | `7e4ed1b209643ab9db36549dfdd9532ed6faaa10b90c665bf9854b7306a54b09` |
| 5 | table | `ae80cd9c83302b1738818a5ac289443bc94cf1a176608dfcd22a9106f005b5ac` | `6d1b6d821a09c3a85cc9dfee6b516d16bfcc847b36f3d646c54df8795c8c1d1c` |
| 5 | stream | `df356307cac5e0bb696def6d6f875888566e9d384b91dc909b7ae3fdcca32c7d` | `3f7dd1f2f6d81883985bf340285bb393eff4d94eeb49130d9f23beff5c73f6ae` |
| 6 | table | `a161e0596617f0f5aed6e61d605dc03032331b0f477c9e184ae4a3484d1aa342` | `d3917f6dbc4da683537d0f0f742aa6424f1d94a08e4a09e073a8303a61e057f2` |
| 6 | stream | `168d2b0c876bc93ddef23fc6c35c956dd33d9c2b75a4629a4a049db396e15eff` | `5ace88580581ac6c276721cdbe795db1e266a4fc5f826773e6a793a6e0d54ee0` |
| 7 | table | `b48172ff71484c6290ba99b08048c8124d1c2971e087e4f88fdda5b8714f9e8a` | `c782423c968f75400f396bfe8d3f50e1a369d4eb263acb3b70fd15fd44f7a44b` |
| 7 | stream | `4cde96a99e00c4a3c7760807ba4f83e0302d9d6a6df4d73cc9e9959636ff9056` | `158f5eb071a39411482ebaddab8f69ae94fac96db9906c6235647767420eeb1a` |


**Reproduction.** The copies in `~/.cache/p18c-1213/` are scratch evidence. All 39 copied PDFCraft source or
font blobs and 88 craft-libs source blobs match their pinned Git trees. Disabled packages were pruned from the
scratch manifests. The locked registry package versions and their checksums match the applicable entries in the
PDFCraft pin's lock. Both Rust runs used `rustc 1.99.1 (58cf8f9c3 2026-10-13)`. A compiler 1.95 run and app-level
dispatch, renderer and runner proof remain unverified.

```sh
cd ~/.cache/p18c-1213
export CARGO_HOME="$PWD/cargo-home" TMPDIR="$PWD/tmp"
CARGO_TARGET_DIR="$PWD/model-target" cargo run --manifest-path probe/Cargo.toml --offline -j 3 --release
CARGO_TARGET_DIR="$PWD/pin-target" cargo run --locked --manifest-path pin/Cargo.toml --offline -j 3 -p pin-check -- --pinned
rustc --edition=2021 -O -C codegen-units=1 -o replay replay.rs
./replay 5018121300000000 5018121300000001 5018121300000002 5018121300000003 5018121300000004 5018121300000005 5018121300000006 5018121300000007
```

- Structural model `probe/src/main.rs` · SHA-256 `a89b9a4221a2e32f4cadfe7647fae8bd43d4ca9e49e88544f2dca94938ce0e63`.
- Pinned control `probe/src/pinned.rs` · SHA-256 `f2a6388c34c4bed49202bef3e877414ac933e353cee26f52d7bcd52e9d5f16bf`.
- Pinned scratch lock `pin/Cargo.lock` · SHA-256 `7e5b92fa228c0f0d293d7ddd97619f0081f79e615fdc11ccea352716728a7dc3`.
- Independent draw replay `replay.rs` · SHA-256 `3e004ce78d003b8d3c2287b7e733fef6ce5faca08c774e0b34fb3a3eb625a41b`.
- Model output `model.txt` · SHA-256 `0e05a3e0b5f460a55ed8a2229b49fc85dbb0bf319a72cbf4204ad6c103ea6cdf`.
- Pinned output `pinned.txt` · SHA-256 `a9d8aa6404d6af893efcd0d88c628624e61b39be168c4d9e6a986203bed194a8`.


The replay matches all 48 lines above: eight seeds, 32 page lines and eight W/H lists. All 40 inherited
lines match Round 2 byte for byte. RB114's independent C5/C7/C8 probe was also rebuilt and returned byte-identical
stdout. On its original 11 direct `n(v)` values per placement there were zero half-even mismatches, six placements
differing under ties-up and six under ties-down. Its exact tie counts were
`[2, 2, 2, 4, 2, 2, 2, 4, 2, 2, 2]` in its operand order, including two for requested s. The pinned
build confirms those s digits in DA. The corrected layout after parsing produces the two Tm changes above.

**Gate validation.** From the `plugins-home` root I ran `tools/xtask/target/debug/xtask joins docs <scratch>/joins`
on a copy of the installed joins and gates with only the candidate row and manifest installed. The frozen
installed report matched a direct installed run. The candidate's only report deltas were PD-16 from 13 to 14
and PD-26 from 5 to 4 seam uses. The 100-row PDFCraft tally and other totals matched.
`xtask seams <scratch>/joins ..` verified **780**. `xtask joins docs --gates pdfcraft <scratch>/joins` failed
with exactly the two missing-review messages, then passed with `PG1/PD-R1	1` when both stand-ins contained
only the exact accepting verdict. After removing them the check failed with the original messages again.
The stand-ins were validator controls. RB133 and RB134 still decide the real gate.

## Round 2 · closing RB95 and RB96 by enumeration

**13 December 2026, 20:37–21:01 UTC · writer P18b (Opus High) · proposal only, not committed.** Only PD034 changed:
[pdfcraft.tsv](pdfcraft.tsv) differs from the installed join in one row (2 diff lines). [gates-pdfcraft.tsv](gates-pdfcraft.tsv)
proposes **PG1/PD-R1** at hash **`bb6e441fae0a7ecf`**, reviews RB113-pd-review.md and RB114-pd-review.md. Pins as in round 1:
PDFCraft `80acbd07015b`, craft-libs `9888a585552d` (blobs `objects.rs` 12bc69f17456, `writer.rs` 8ebe8081d21d, `security.rs`
b8dafa3305e6, `crypt.rs` 3d0ea8d42a0e, `open.rs` 03c427f8b961, each checked with `git hash-object`). Tags as in round 1:
**source**, **measured**, **paper**, **hypothesis**.

### Answer

- **Yes, in the model.** Every RB95 escape is now an enumerated axis or a declared residual, and RB96's replay gap is closed
  by the generator specification and the eight printed draws below. The probe's reference host and a second correct host
  that draws AES IVs at random pass every case and all eight draws. All 26 round 1 wrong hosts and 36 new ones fail all
  eight runs (measured). Removing any one new enumeration lets at least one named wrong host through (measured).
- **RB96's 15 fixed figures are unchanged.** C1, C2's page 0 anchor, C3's three Rect, Matrix and content values and C4's
  Rect and content are the same strings in the row. The eight held draws are byte-identical to round 1's printout
  (`diff` of the draw section: no difference), so RB96's replay of seeds `…00` and `…01` still holds.
- **What it cost.** The row grew from 1 file check with 13 clauses to 18 clauses and 8 fixed cases. The fixed cases add
  16 permission cells, 4 encrypted history runs, 36 tie placements and 32 crop-edge cells. All are deterministic: no new
  random draw.

### What changed in the row

Refusal, saved, comparison, acceptance and evidence. Scopes, seams (PD-01, PD-06, PD-16), compute, UI and status did not.

| Cell | Change |
|---|---|
| Refusal | Names the opening role. An owner has every permission. The guest makes **no proposal** for a box that crosses the displayed crop |
| Saved | Undo frees the comment and its stream with the generation incremented. Redo restores them under the same numbers |
| C1 | States the guest's crop test (`0 <= ox`, `0 <= oy`, `ox+w <= dw`, `oy+h <= dh`), `mark_saved` after each save, the X69 observables (`obs.route_trace@1`, `obs.handoff@1`, `obs.native_state@1`, `obs.file_fields@1`) and clean fixtures (generation 0, no `/Annots`, no other edits). RB95 asked for each |
| C2 | Adds Redo, two Undo in a row and two Redo in a row, each followed by a save (S4–S6), with free rows and restored numbers. C2s repeats C1 and C2 on an xref-stream file with object-stream pages |
| C5 | Was one cell (`/P -64`, user). Now 16: `/P` −64, −36, −32, −4 (bit 4 by bit 6) × user or owner × RC4 or AES |
| C6 | Was one save (`/P -4`). Now add, Undo and Redo saves under RC4 and AES on a table file and an xref-stream file. Strings are hex under encryption, as the pin writes them. Ciphertext is never compared |
| C7 | New. 36 placements put each of the 11 content operands on both tie classes and their binary64 neighbours |
| C8 | New. 4 rotations × 4 displayed sides × flush or 1/16 pt overrun |
| File check | New Rows, Keys, Graph, Region and Route clauses. Rect also binds the raw tokens and states the credited domain. Lists says "at or above P's /Size" (RB95). Offsets checks the generation |
| Uncredited | Every pair of axes not crossed (list in X71 below), deeper history, guest tolerance under 1/16 pt, coordinates outside the domain, AES-256 and 40-bit RC4, the BleedBox |

### RB95 and RB96 findings, one line each

| Finding | Disposition | Measured wrong host that now fails |
|---|---|---|
| RB95 1: `modify()` passes because C5 and C6 flip bits 3–6 together | C5 crosses bit 4 × bit 6 × role × handler (16 cells) | ModifyInsteadOfAnnotate, AnnotateOrModify, AnnotateAndModify (K12, C5 only) |
| RB95 1: owner mask | Owner password `craft-owner` opens every `/P`, including the denied ones | MaskAppliedToOwner (K12, C5 only) |
| RB95 1: guest without a crop check; flush and 1/16 pt overrun per side per rotation | C8, 32 cells. Route clause: proposals counted with `obs.handoff@1` | GuestNoCropCheck, GuestStrictFlush, GuestUnrotatedDims, GuestMediaBox, GuestNoLowerCheck, GuestTolerance (0.1 pt), HostRejectsForGuest (K17, C8 only) |
| RB95 1: bleed limit and unselected pages | BleedBox is uncredited. Unselected pages are bound by Graph | TouchOtherPage (K14, K18) |
| RB95 2: `/Rotate` reset to 0 | Graph: every unfreed object is unchanged except `/Annots` and `/ModDate`, and R is recomputed from the latest page | ResetRotate, DropCropBox (K14) |
| RB95 3: `/D` to another comment's stream, `/FormType 2`, `/PCFillSign true` | Keys: exact key sets and types for the comment, `/BS`, `/AP`, form and resources. No two comments share a `/N` | ForeignDownAppearance, FormType2, PCFillSignTrue, AsKeyAdded, ProcSetAdded (K15) |
| RB95 4: ties rounded down pass C4 (496 of 512 batches) | C7: every operand at both tie classes and the four neighbours | ContentTieDown, TieDownInTm, ContentDoubleRound (K11, C7) |
| RB95 5: plaintext between objects under encryption | Region: the appended bytes are objects with nothing between them, all listed, strings hex, every string and stream decrypts, no label in the bytes | PlainCommentLeak, UnlistedLeakObject (K16) |
| RB95 5: C6 risks rejecting the pin's hex strings | Fields: literal unencrypted, hex encrypted (`security.rs:328-334`, `writer.rs:118-148`, source) | LiteralUnderEncryption fails; the reference writes hex and passes |
| RB95: exponent in Rect only | Rect binds the raw tokens of `write_real` | RectExponent (K6) |
| RB95: narrowing above 2^24 | Declared residual: credited domain is magnitude below 14,400 (the PDF 1.7 page-size limit, paper) | NarrowAbove2p24 **passes**, as declared |
| RB95: deletion-dependent keys | C6 Redo writes objects at generation 0 after the Undo save freed them at generation 1 | KeyUsesXrefGen (C6 Redo saves only) |
| RB95: orphan disposition after Undo | Rows: free rows exactly the removed objects, generation 1 | OrphansOmitted, OrphansInUse, OrphanGen0, StreamFreeRowGen0 (K18) |
| RB95: "above" should be "at or above" P's `/Size`; generation-zero fixtures | Row text changed. Fixtures are generation 0 | (wording) |
| RB96 1: generator and draws not in the report | "Replay material" below: algorithm, constants, seed rule, admission order and all 32 drawn pages | — |
| RB96 2: tie direction unverified on rustc 1.95 | Still unverified. The row is void if the pinned build disagrees with C on C1, C4 or C7 (X70 (6)) | — |
| RB96 3: the extra admission test `n(v) == shortest(v)` | Stated in the admission order below. It cannot fire for values with more than three fractional digits | — |
| RB96 4: binary32 Rect caught only by H | Still true for C1–C6. C7's neighbour placements also catch it (measured: RectF32 fails C7 and H) | RectF32 |

### Axis table (X70) and interacting pairs (X71 (b))

| Axis | Values enumerated | Where |
|---|---|---|
| A1 page rotation | 0, 90, 180, 270 | C1, C3, C8, H |
| A2 cross-reference kind | classic table; xref stream with pages in an object stream | C1/C2 vs C2s, C3, C6, H |
| A3 permission bits | bit 4 × bit 6 (`/P` −64, −36, −32, −4) | C5 |
| A4 password role | user (empty), owner (`craft-owner`) | C5 |
| A5 security handler | none, RC4 128-bit, AES-128 (deterministic and random IV) | C5, C6 |
| A6 history operation | add, Undo, Redo, Undo ×2, Redo ×2, each followed by its first save | C2, C2s, C6 |
| A7 crop edge | left, bottom, right, top × flush or 1/16 pt over | C8 |
| A8 content operand × tie class | 11 operands × {tie with even below, tie with even above, the binary64 value above and below each} | C7 |
| A9 number writer | dictionary `write_real` vs content `n` | every case (Rect and Content clauses) |

**Pairs crossed (products, measured).** A3 × A4 × A5: 4 × 2 × 2 = 16 cells. A1 × A7: 4 × 8 = 32 cells. A1 × A2: every draw
has all four rotations in both kinds. A6 × A2: C2 and C2s. A6 × A5: C6 runs add, Undo, Redo under RC4 and AES. A5 × A2:
C6 on both kinds. A8 is crossed internally (each operand at all six values).

**Pairs not crossed, declared uncredited in the row.** A3/A4 × A1, A2 or A6; A7 × A2 or A6; A8 × A1 (rotated pages),
A2 or A5; A5 × A1; A6 × A1; A6 deeper than two steps, beyond `MAX_UNDO`, or Redo after a new edit. No covering-array
argument is used, so no proof is owed.

### X71 section

**(a) History as an axis.** The pinned host exposes Undo and Redo (`editing.rs:455-530`, source). Undo and Redo swap whole
document graphs, so a multi-step Undo is the same operation applied twice. C2 issues Undo, Redo, two Undo in a row and two
Redo in a row, and compares the first save after each with the file check (source path: `save_bytes` overlays the restored
graph on the last saved file, `save.rs:30-35`). Expected values come from the pin, read but not run:
`overlay_changes_from` (`objects.rs:1008-1065`) frees each number missing from the restored graph at its generation plus
one, and writes a restored number at the generation it has in the restored graph (0 here). `write_incremental` writes a
free row with offset 0 (`writer.rs:304-318,727-738`). `mark_saved` (`save.rs:64-95`) keeps both stacks. Measured: RedoNoop,
RedoReapply, MultiUndoOneStep, RedoOnlyOne and KeyUsesXrefGen each pass every case once the Redo and two-step saves
(E4) are removed. **Closure claim:** for the history class, only the four operations named are credited. Deeper history,
`MAX_UNDO` overflow and Redo after a new edit are uncredited.

**(b) Interacting pairs.** See the pair lists above. The checker does not factorise permission by role (the owner
override is a branch in `Permissions::bit`, `crypt.rs:106-109`), so it is crossed. It does not factorise rotation by edge
(displayed sides swap at 90 and 270), so it is crossed. Every other pair is either crossed or declared uncredited.

**Ablation of the new enumerations (measured).** Each line lists the wrong hosts that escape at least one of the eight
runs once those cases are removed:

- E1 permission product (keeping only round 1's `/P -64` user cell): ModifyInsteadOfAnnotate, AnnotateOrModify,
  AnnotateAndModify, MaskAppliedToOwner.
- E2 rotation × edge × flush or overrun: all seven guest and route faults.
- E3 tie classes and neighbours: ContentTieDown, TieDownInTm, ContentDoubleRound (H alone catches it in 7 of 8 draws).
- E4 Redo and two-step history saves: KeyUsesXrefGen, RedoReapply, RedoNoop, MultiUndoOneStep, RedoOnlyOne.
- E5 history × xref-stream kind: StreamFreeRowGen0.
- E6 encryption × history: KeyUsesXrefGen.

### Hard counterexample: AES with a random IV

**The threat.** A whole-region binding that compares ciphertext would reject a correct host whose AES encryption draws
its IV at random. The pin is deterministic: it derives the IV from the object key, number, generation and plaintext
(`crypt.rs:450-463`, source), but the row must not depend on that choice.

**What the row compares.** Per object in the appended region: the object header `n g obj`, the dictionary and array
syntax, names and numbers byte for byte, and the strings and streams **after decryption** with the key for that object's
own number and generation. Between objects: nothing at all (the pin writes `endobj\n` directly followed by the next
header). After the objects: one cross-reference section, `startxref` and `%%EOF`. Every string must be hex under
encryption and must decrypt with valid padding. Bound strings (`/Contents`, `/Subj`, `/DA`) must decrypt to their text.
The plaintext label must not appear anywhere in the region's raw bytes. Ciphertext bytes and stream lengths are not
compared (AES adds a 16-byte IV and up to 16 padding bytes).

**Measured.** The probe's `RandomIv` host draws a fresh IV for every string and stream. It passes every fixed case and all
eight draws (0/8 runs failed). With a checker that instead requires each ciphertext to equal the pinned deterministic
encryption of its decrypted plaintext, the reference still passes and `RandomIv` fails C6 (K16). The decrypted
comparison still catches every encryption fault: PlainOnEncrypted, LiteralUnderEncryption, KeyUsesXrefGen,
PlainCommentLeak and UnlistedLeakObject (measured, table below).

### Probe (measured)

**Source.** `~/.cache/p18b-1213/probe/src/main.rs`, 2,595 lines of dependency-free Rust with no comments, SHA-256
`4f03826a9b8e63d9fdcad9330dfe88d4998bf4995d0eb250c3f3ad9ea889cf81`, built with
`TMPDIR=~/.cache/p18b-1213/tmp CARGO_TARGET_DIR=~/.cache/p18b-1213/target cargo build --release --offline -j 3` on rustc
1.99.1. Output `~/.cache/p18b-1213/probe-out.txt` (265 lines, SHA-256 `b400ca1e02b6f964…238fb6`). It extends round 1's
model (`19606cc42be694dd`). New parts: generations and free rows; Undo and Redo stacks that swap whole graphs, with the
pin's overlay save; an encrypt dictionary with owner and user roles; two toy handlers (an RC4-like XOR keyed by number and
generation, and an AES-like one with a 16-byte IV and PKCS#7 padding, deterministic or random IV); hex strings; the
guest's crop test; checks K14 Graph, K15 Keys, K16 Region, K17 Route and K18 Rows.

**Results, new wrong hosts** (all 26 round 1 hosts still fail 8/8; their held-alone counts are unchanged, for example
ContentHalfUp 4/8). "Held alone" counts draws that fail without the fixed cases.

| Wrong host | Runs failed | Held alone | Checks |
|---|---:|---:|---|
| ModifyInsteadOfAnnotate, AnnotateOrModify, AnnotateAndModify, MaskAppliedToOwner | 8/8 | 0/8 | K12 (C5) |
| GuestNoCropCheck, GuestStrictFlush, GuestUnrotatedDims, GuestMediaBox, GuestNoLowerCheck, GuestTolerance, HostRejectsForGuest | 8/8 | 0/8 | K17 (C8) |
| ResetRotate | 8/8 | 8/8 | K14 |
| DropCropBox, InfoExtraKey | 8/8 | 8/8 | K14 |
| TouchOtherPage | 8/8 | 0/8 | K14, K18 |
| ForeignDownAppearance, FormType2, PCFillSignTrue, AsKeyAdded, ProcSetAdded | 8/8 | 8/8 | K15 |
| ContentTieDown, TieDownInTm | 8/8 | 0/8 | K11 (C7) |
| ContentDoubleRound | 8/8 | 7/8 | K11 |
| RectExponent | 8/8 | 8/8 | K6 |
| PlainCommentLeak, UnlistedLeakObject | 8/8 | 8/8 | K16 |
| LiteralUnderEncryption | 8/8 | 0/8 | K7, K14, K16 |
| KeyUsesXrefGen | 8/8 | 0/8 | K7, K11, K16, K18 (C6 Redo saves) |
| OrphansOmitted, OrphansInUse, OrphanGen0 | 8/8 | 0/8 | K18 |
| StreamFreeRowGen0 | 8/8 | 0/8 | K18 (xref-stream history only) |
| RedoReapply | 8/8 | 0/8 | K18 |
| RedoNoop | 8/8 | 0/8 | K1, K2, K5, K18 |
| MultiUndoOneStep, RedoOnlyOne | 8/8 | 0/8 | K5, K18 |
| **RandomIv (correct)** | **0/8** | 0/8 | none |
| **NarrowAbove2p24 (declared residual)** | 0/8 | 0/8 | none |
| **GuestTinyTolerance, 0.01 pt (declared residual)** | 0/8 | 0/8 | none |

**Ablation by check (measured).** With one check removed, these pass every run: K1 HeaderRewrite; K2 PrevOffByOne;
K3 TableAfterStream; K6 RectThreeDecimals, RectF32, RectExponent; K7 NoPrintFlag; K9 Turn270As90; K11 ContentShortest,
ContentHalfUp, TfAfterText, StaleAppearance, ContentTieDown, TieDownInTm, ContentDoubleRound; K12 the five permission
faults; K13 RegenerateId; K14 ResetRotate, DropCropBox, InfoExtraKey; K15 the five key faults; K16 PlainCommentLeak,
UnlistedLeakObject; K17 the seven route faults; K18 OrphansOmitted, OrphansInUse, OrphanGen0, StreamFreeRowGen0,
RedoReapply. **Changed from round 1:** K4, K5, K8 and K10 no longer have a fault only they catch, because K14, K15 and K18
overlap them (for example NoAppearance now fails K8 and K15, XrefOffsetShift fails K4, K5, K14, K16 and K18). They stay in
the row as named clauses.

**C7 coverage (measured).** For each of the 11 operands (`re S` x, y, w, h; `re W n` x, y, w, h; `Tf`; `Tm` x, y), the
36 placements produce all six classes: tie with even below (16v ≡ 1 mod 4), tie with even above (16v ≡ 3 mod 4), and the
next binary64 value above and below each. `0.9 × 10 == 9` exactly (measured), so the Ty group's `Tm` y is exact. Examples
(pinned `n`): X at 18.1875 → `18.688 18.188 21.188`; rounding ties down gives `18.687 18.187 21.187`. X just above
18.0625 → `18.563`; rounding through four decimals gives `18.562`. Every placement's operands are in `probe-out.txt`
under "C7 tie grid".

### Replay material (RB96)

**Generator.** splitmix64 on a `u64` state, wrapping arithmetic. `next()`: `state += 0x9E3779B97F4A7C15; z = state;
z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9; z = (z ^ (z >> 27)) * 0x94D049BB133111EB; return z ^ (z >> 31)`.
Draw i (i = 0…7) starts with `state = 0x5018121300000000 + i`. One state serves all candidates of a draw.

- `g4(lo, hi)`: repeat `k = next() % ((hi − lo)·10000 + 1) + lo·10000` (integers) until `k % 10 != 0`; return `k / 10000.0`.
- `grid(8, 12, 0.01)`: `i = next() % 401`; return `(800 + i) / 100.0`.

**Candidate, in this order.** (1) `rots = [0, 90, 180, 270]`; for i = 3, 2, 1: `j = next() % (i + 1)`, swap `rots[i]` and
`rots[j]`. (2) For page i = 0…3 with `/Rotate rots[i]`: `x0 = g4(10,60)`, `y0 = g4(10,60)`, `W = g4(400,540)`,
`H = g4(500,700)`, CropBox `[x0 y0 x0+W y0+H]` (f64 sums); then the label: repeat `v = next() % 99 + 1` until `v != 17` and
`v` is unused in this candidate, text `REVIEW-` + two digits; then `s`: repeat `s = grid(8,12,0.01)` until
`round(100·s) % 5 != 0`; then `ox = g4(5,60)`, `oy = g4(5,60)`, `w = g4(80,140)`, `h = g4(18,40)`.

**Admission, per page in page order; the first failure rejects the candidate and the next candidate continues from the
same state.** (a) reject if `x0 == y0`. (b) with `(dw,dh)` the displayed crop size (sides swapped at 90 and 270), require
`ox + w <= dw`, `oy + h <= dh` and `5.39·s + 6 <= w`. (c) for each coordinate x of R: require at least four fractional
digits in its shortest round-trip decimal, and `(x as f32) as f64 != x`. (d) with B from the Box rule, for each of the ten
values `B0+0.5, B1+0.5, B2−B0−1, B3−B1−1, B0, B1, B2−B0, B3−B1, B0+3, B3−3−s·0.9` (s itself is not tested) whose
shortest decimal has more than three fractional digits: require `n(v)` to differ from `format!("{:.2}", v)` with trailing
zeros and point removed, and (cannot fire, RB96 note 3) from the shortest decimal. Rejections before admission: 3, 12, 11,
4, 26, 69, 1, 11.

**The eight admitted draws** (probe printout, unchanged from round 1; Rect is the reference /Rect in shortest form):

```
seed 0x5018121300000000 rejected-before-admission 3
  rot 180 crop [22.0033 28.1183 526.4454 574.7048] text REVIEW-98 off [40.4486 22.3855] size [134.4738 19.9918] s 9.56 -> Rect [351.5229999999999 532.3275 485.99679999999995 552.3193]
  rot 270 crop [33.1617 46.4109 490.6626 655.1204] text REVIEW-35 off [57.6035 44.5734] size [126.4975 25.8756] s 11.09 -> Rect [77.7351 471.0194 103.61070000000001 597.5169000000001]
  rot  90 crop [36.2949 53.6899 543.5871 656.8248] text REVIEW-51 off [32.2769 48.9641] size [110.0928 18.1877] s 9.46 -> Rect [476.4353 85.9668 494.62299999999993 196.0596]
  rot   0 crop [55.2548 23.3006 487.30809999999997 713.6322] text REVIEW-83 off [18.0373 11.3646] size [124.7254 39.8158] s 9.21 -> Rect [73.2921 34.6652 198.01749999999998 74.48100000000001]
seed 0x5018121300000001 rejected-before-admission 12
  rot 270 crop [14.1406 40.5225 451.2493 554.1573000000001] text REVIEW-27 off [11.0737 24.3961] size [123.3628 31.6462] s 8.63 -> Rect [38.536699999999996 419.72080000000005 70.18289999999999 543.0836]
  rot  90 crop [48.9025 58.0117 486.10889999999995 631.5068] text REVIEW-37 off [10.7032 18.9956] size [107.6265 38.4689] s 11.02 -> Rect [428.64439999999996 68.7149 467.1132999999999 176.3414]
  rot 180 crop [20.1802 15.2664 462.3844 587.5805] text REVIEW-26 off [44.2401 39.4917] size [81.1265 39.4325] s 11.51 -> Rect [337.0178 508.65630000000004 418.14430000000004 548.0888]
  rot   0 crop [51.4492 32.2535 552.3029 671.0784] text REVIEW-92 off [48.5725 56.9221] size [135.6434 30.2784] s 11.38 -> Rect [100.0217 89.1756 235.6651 119.45400000000001]
seed 0x5018121300000002 rejected-before-admission 11
  rot   0 crop [29.9924 15.5402 447.0537 633.3665] text REVIEW-22 off [45.0657 21.9724] size [124.5726 33.0126] s 10.49 -> Rect [75.0581 37.5126 199.6307 70.5252]
  rot  90 crop [45.0598 50.2937 491.5107 552.6723999999999] text REVIEW-64 off [9.5336 7.7668] size [90.5646 37.5264] s 10.03 -> Rect [446.2175 59.8273 483.7439 150.3919]
  rot 270 crop [19.5639 57.3523 547.0626 587.8127000000001] text REVIEW-93 off [9.7361 51.1953] size [97.6128 21.8982] s 9.79 -> Rect [70.7592 480.4638000000001 92.65740000000001 578.0766000000001]
  rot 180 crop [24.0729 28.2145 477.3484 542.5527000000001] text REVIEW-92 off [56.3963 19.7066] size [109.6053 38.3025] s 9.39 -> Rect [311.34680000000003 484.5436000000001 420.95210000000003 522.8461000000001]
seed 0x5018121300000003 rejected-before-admission 4
  rot 180 crop [23.2481 31.7862 557.5675 696.0469] text REVIEW-64 off [51.0811 19.7152] size [89.0252 27.2365] s 9.49 -> Rect [417.46119999999996 649.0952000000001 506.4864 676.3317000000001]
  rot  90 crop [41.3908 14.8058 468.85630000000003 683.9774] text REVIEW-90 off [9.4534 21.3477] size [102.2617 23.8519] s 8.52 -> Rect [423.6567 24.2592 447.50860000000006 126.52090000000001]
  rot   0 crop [23.0515 20.0819 430.435 605.4194] text REVIEW-70 off [27.9508 43.8394] size [139.5942 26.3351] s 9.01 -> Rect [51.002300000000005 63.9213 190.59650000000002 90.2564]
  rot 270 crop [47.8275 21.6585 470.5211 710.2122] text REVIEW-47 off [48.0776 39.4128] size [98.6842 19.9845] s 11.91 -> Rect [87.24029999999999 563.4504000000001 107.2248 662.1346000000001]
seed 0x5018121300000004 rejected-before-admission 26
  rot 180 crop [40.3418 16.9685 458.3494 668.4403] text REVIEW-15 off [17.6606 31.1379] size [115.6375 20.1193] s 10.96 -> Rect [325.05129999999997 617.1831 440.6888 637.3024]
  rot  90 crop [30.1785 52.8167 466.036 578.5971999999999] text REVIEW-90 off [55.6608 17.2535] size [102.1288 30.0061] s 9.47 -> Rect [418.7764 108.47749999999999 448.7825 210.6063]
  rot 270 crop [40.2892 44.8497 512.4396 553.9433] text REVIEW-91 off [20.5972 42.8666] size [138.2227 19.8517] s 9.22 -> Rect [83.1558 395.1234 103.0075 533.3461]
  rot   0 crop [43.7281 23.1574 554.4824 691.8189000000001] text REVIEW-93 off [25.4713 26.4954] size [117.0974 27.5607] s 9.22 -> Rect [69.1994 49.6528 186.29679999999996 77.2135]
seed 0x5018121300000005 rejected-before-admission 69
  rot  90 crop [18.0355 33.3853 443.6889 575.1021000000001] text REVIEW-61 off [41.8574 46.4072] size [134.3848 23.4844] s 11.14 -> Rect [373.79729999999995 75.2427 397.2817 209.62750000000003]
  rot 270 crop [34.0229 51.6171 539.5522 675.4278] text REVIEW-56 off [34.9721 50.9233] size [114.2523 27.5536] s 11.77 -> Rect [84.9462 526.2034000000001 112.4998 640.4557000000001]
  rot 180 crop [45.4327 53.4053 536.4696 591.3761000000001] text REVIEW-87 off [40.3814 6.0963] size [106.2565 37.0571] s 11.78 -> Rect [389.8317 548.2227 496.08820000000003 585.2798]
  rot   0 crop [30.1265 46.1762 471.3278 711.4931] text REVIEW-92 off [28.8508 57.0895] size [138.5053 34.5684] s 8.77 -> Rect [58.9773 103.26570000000001 197.4826 137.8341]
seed 0x5018121300000006 rejected-before-admission 1
  rot 270 crop [32.8662 55.4209 512.606 745.5426] text REVIEW-11 off [32.8415 32.0436] size [130.5765 39.0983] s 9.47 -> Rect [64.90979999999999 582.1246 104.00809999999998 712.7011]
  rot  90 crop [36.8049 49.1059 486.50300000000004 702.2090000000001] text REVIEW-58 off [14.6307 7.6943] size [85.4072 25.2719] s 11.06 -> Rect [453.5368 63.736599999999996 478.80870000000004 149.1438]
  rot 180 crop [22.7116 43.3299 477.9545 605.141] text REVIEW-47 off [26.0572 53.1612] size [95.4249 32.3515] s 11.01 -> Rect [356.4724 519.6283 451.8973 551.9798]
  rot   0 crop [45.1817 10.2184 475.2305 616.8512999999999] text REVIEW-86 off [25.5168 38.7239] size [104.4141 27.9563] s 10.19 -> Rect [70.6985 48.9423 175.11260000000001 76.8986]
seed 0x5018121300000007 rejected-before-admission 11
  rot 270 crop [21.1637 42.2385 518.1469999999999 605.7274] text REVIEW-97 off [58.8179 35.3941] size [110.3666 29.0194] s 9.97 -> Rect [56.5578 436.5429 85.5772 546.9095]
  rot 180 crop [57.5854 17.3348 498.4385 644.279] text REVIEW-83 off [7.8902 41.9893] size [133.3672 25.0863] s 9.67 -> Rect [357.1811 577.2034 490.5483 602.2897]
  rot  90 crop [57.9412 34.7733 513.5834 615.1115] text REVIEW-89 off [28.5569 7.0456] size [107.4221 18.8447] s 9.28 -> Rect [487.69309999999996 63.3302 506.5378 170.7523]
  rot   0 crop [20.1649 17.6385 454.2305 654.8471000000001] text REVIEW-18 off [10.6886 11.4708] size [138.9329 36.7788] s 8.31 -> Rect [30.853499999999997 29.1093 169.7864 65.88810000000001]
```

The fixed cases C5–C8 need no draw: every input and expected value is in the row (C8's 16 flush Rect values are printed
there; C7's values follow from its stated construction and are printed per placement in `probe-out.txt`).

### Validation (measured, 20:55–20:57 UTC)

Scratch copy `~/.cache/p18b-1213/val/plan/` with `joins`, `gates` and this row and manifest installed; xtask at
`tools/xtask/target/debug/xtask`.

- `joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates` prints `bb6e441fae0a7ecf`.
- `joins docs <scratch>/joins` exits 0. Its report differs from the installed one only in seam counts: PD-16 13 → 14,
  PD-26 5 → 4 (as in round 1).
- Renaming `held:` in the scratch row makes `joins` exit 1; restoring it gives exit 0.
- `seams <scratch>/joins ..` reports `seams 780 verified`.
- `--gates pdfcraft` exits 1 without reviews (RB113 and RB114 missing). With two stand-ins holding only
  `Verdict PD034: accept bb6e441fae0a7ecf` it exits 0 and prints `PG1/PD-R1 1`. With one stand-in on the round 1 hash
  `f15b2a6d0148b0a2` it exits 1. The stand-ins were deleted.
- An earlier draft failed `joins` because semicolons inside clauses split them (`joins.rs:359-380` splits on every `;`).
  The row now uses semicolons only between clauses.

### Not verified (hypothesis unless marked)

- **The probe models the pin; nothing pinned ran.** The undo, redo and overlay semantics (free at generation + 1, restore at
  generation 0, same numbers) are read from source, not executed. If the pinned host differs on C2, the row is void
  (X70 (6)) rather than wrong.
- **Real cryptography.** The handlers are stand-ins with the same structure (per-object key from number and generation;
  16-byte IV and block padding for AES). No RC4 or AES code ran. Whether the pin re-keys a restored object correctly after
  a free at generation 1 was not checked.
- **Permission source.** `Permissions::bit` returns true for an owner (`crypt.rs:106-109`, source). Owner authentication
  (`crypt.rs:216-245`) was read; that the engine passes owner permissions to `run.rs:53` was not traced.
- **Exact key sets.** The model does not write `/RC`, `/DS`, `/NM`, `/M` or `/CreationDate`, and its form stream has no
  `/Filter`. The row lists them from `create.rs:147-169,479-500` and `appearance.rs:497-505` (source). Whether
  `add_popup` adds `/Popup` to a text box, and whether `font_resources` adds `/ExtGState` at opacity 1, were not checked;
  either would void the row on C1.
- **Tie direction on rustc 1.95** (RB96 2): still measured only on 1.99.1.
- **`/ModDate` form.** The row requires a PDF date string. The pin's `pdf_date` format was not read.
- **The 14,400 unit domain bound** is the PDF 1.7 page-size limit from memory (paper), not re-read.
- **No runner, guest or PDFCraft session ran.** The X69 observables named in C1 and C8 are paper until the recorder
  passes its control.

---

## Round 1

**13 December 2026, 20:06–20:24 UTC · writer P18 (Opus Medium) · proposal only, not committed.** Only PD034 changed:
[pdfcraft.tsv](pdfcraft.tsv) differs from the installed join in one row (2 diff lines). [gates-pdfcraft.tsv](gates-pdfcraft.tsv)
proposes **PG1/PD-R1** at hash **`f15b2a6d0148b0a2`**, reviews RB95-pd-review.md and RB96-pd-review.md. App source is
PDFCraft `80acbd07015b` (read with `git --no-lazy-fetch show`, never built), and its PDF object layer is craft-libs
`9888a585552d` `crates/pdf/src/cos/` (`craft-pdf` pin, pdfcraft `Cargo.toml:45`). Tags: **source** = read at the pin,
**measured** = probe run, **paper** = reasoning only, **hypothesis** = not checked.

### Answer

- **Yes, on paper and in a model.** The probe's reference host passes the fixed cases and all eight held draws. Each
  of 26 wrong hosts fails all eight runs (measured). Each of the 13 checks has at least one wrong host that only that
  check catches, so removing any one check lets a named fault through (measured). No review round was needed to get
  there, but no review has run yet: RB95 and RB96 decide whether the first round holds.
- **What the checklist did.** Items 1, 2, 4, 6, 7 and 11 applied directly. Items 3, 5, 8, 9 and 10 are written for
  pixel planes and cache walks. For a saved PDF they apply only in a narrowed form, or not at all (table below).
- **What it lacks for PDF.** Nine PDF fault classes have no checklist item (list at the end). The four that changed
  the row were: incremental-revision integrity, appearance stream versus dictionary, the two different number
  writers (dictionary versus content stream), and permission and encryption on save.

### Choice

PD034 is the one row of the 34 without a `missing:` operation whose guest output the host stores in the PDF, draws
into an appearance stream, saves as an incremental revision and reopens, all checkable from the closed file. Its
original intent (a "REVIEW-17" label anchored to two different crop origins) maps onto a native text-box comment
whose position and appearance are deterministic functions of the guest's numbers, so every check can be exact.

**Changed cells.** Scopes, seams (PD-26, the image stamp seam, replaced by PD-16, the effective page boxes the guest
reads), compute (`wasm,host-kernel`: the guest computes the anchor), refusal, saved, comparison, acceptance, status
(`paper+converted`) and evidence. Operations (`command`) and UI did not change.

### Trace (item 1), PDFCraft `80acbd07015b` unless noted

| Entry | file:line | What it says |
|---|---|---|
| Edit route | `crates/engine/src/session/editing.rs:141` `Session::apply` | Checks permission, runs the edit on a copy, keeps an undo snapshot |
| Permission | `crates/engine/src/edit/run.rs:53,76-82` | `Edit::AddAnnotation` needs `p.annotate()`, else `NotPermitted("comments")`. craft-libs `crates/pdf/src/crypt.rs:124-126`: annotate is `/P` bit 6 |
| Native edit | `crates/engine/src/edit/run.rs:666-668` | Calls `pdfcraft_annot::add_annotation` |
| Comment dictionary | `crates/annot/src/create.rs:147-169` (`base_dict`), `319-526` (`add_annotation`) | `/Rect` through `num_array` (`Object::Real`), `/F 4`, `/Subj`, `/P`; text box adds `/DA`, `/Q 0`, `/BS`, `/RC` and `/PCTextRotate` on a turned page (`479-500`) |
| Appearance drawn once | `create.rs:519` `draw_appearance(doc, r)` then `524` `change_annots` | The stored `/AP /N` is built at creation and appended to the page's `/Annots` |
| Appearance program | `crates/annot/src/appearance.rs:1461-1615` (`draw_free_text`), `497-505` (`form`), `crates/fonts/src/shaped_text.rs:297-320` (`show_line`) | Border, clip, `BT`, `/Helv s Tf`, colour, `1 0 0 1 x y Tm (T) Tj`, `ET`. On a turned page the box is `[0 0 dw dh]` and `/Matrix` is `view_matrix_for(turn, rect)` |
| Content number writer | `crates/annot/src/modify.rs:41-45` (`n`) | `format!("{:.3}")`, trailing zeros trimmed, `|v| < 5e-4` written 0. Ties: measured as half-to-even with rustc 1.99.1 (C4) |
| Dictionary number writer | craft-libs `crates/pdf/src/cos/writer.rs:83-103` (`write_real`) | Whole numbers as integers, others as Rust's shortest round-trip decimal |
| Rotation | `crates/model/src/lib.rs:118-127` (`view_matrix_for`) | The four matrices the row uses |
| Display-only appearances (the counterexample) | `crates/engine/src/document.rs:872-900` (`display_bytes`), `crates/annot/src/draw.rs:379-418` | A comment without `/AP /N` gets an appearance drawn **in memory only, never saved**. PDFCraft shows it correctly; the file does not carry it |
| Cache and key | `crates/annot/src/draw.rs:332-366` (`AppearanceCache`) | Key is (object reference, crop). Used only for comments without `/AP /N`. Cleared on annotation edits (`346`) |
| Save route | `crates/engine/src/session/save.rs:14-39` (`save_bytes`) | Returns the saved bytes unchanged when nothing is modified (`18`). After a restored snapshot it overlays changes onto the last saved file (`33`). Otherwise `write_incremental` |
| Increment | craft-libs `writer.rs:279-330` | Original bytes kept; new section in the style of the last one (table or stream); `/Prev`; `ensure_id` keeps a two-string `/ID` (`323`, `822-827`); `/ModDate` stamped into `/Info` (`803-817`); a reconstructed file, changed encryption or redaction forces a full rewrite |
| History | `editing.rs:455` (`undo`), `save.rs:30-35` | Undo restores the snapshot; the next save appends one revision |
| File fields read back on reopen | `/Annots`, `/Subtype`, `/Rect`, `/Contents`, `/DA`, `/Q`, `/BS`, `/PCTextRotate`, `/RC`, `/AP /N` (`appearance.rs:662` reads them to redraw) | All bound by the row |
| `/UserUnit` | `document.rs:795-801` | Read for display sizes only. No page in this row has one (uncredited) |

### Checklist, item by item (MX3)

| Item | Status for PD034 | What the row does |
|---|---|---|
| 1 Trace | **Applied** | Table above. It found the display-only appearance path, the two number writers, the save reuse and the permission bit. Each later clause cites an entry |
| 2 Scope | **Applied** | Credited sink: the closed saved file. Closed list of cached inputs: none credited, with the reason. Uncredited list in the row (display sink, rendering, other readers' redraw from `/DA` or `/RC`, `/NM` `/M` `/T` values, `/UserUnit`, wrapping, non-WinAnsi text, fill, opacity, border shapes, callouts, full save, signed files, user passwords) |
| 3 Admission | **Narrowed** | No reference transition or tolerance exists: every check is exact. Admission keeps only draws where the reference output separates the number writers: four fractional digits in every `/Rect` value, a binary32 change, and a different two- and three-decimal string for every content number with more than three digits. It reads only the reference, never a wrong host (X70 (7)). "Bands" and "padding" do not apply |
| 4 Draws and replay | **Applied** | Eight independent draws, recorded generator, seeds and every value. The probe's witness is below |
| 5 Per-sink walk | **Not applicable as written** | There is no rendered-result reuse on the credited sink. The appearance is drawn once at creation (`create.rs:519`). The display cache is bypassed for comments with `/AP /N`. The one reuse on the save path (`save.rs:18`) is exercised by C2's save after Undo, and returning the old bytes fails the increment check |
| 6 Reuse binding | **Narrowed** | Byte equality of the whole appearance stream and bit equality of `/Rect` replace hashes. The runner reads the closed file itself |
| 7 History and return | **Applied, short form** | C2: add, save, add, save, Undo, save. The third file must be the second plus one revision with the page list restored. No class has a third value to apply after Undo, so the "different value" step does not apply |
| 8 Geometric witnesses | **Replaced** | No plane, no tiles. The PDF analogues are the four rotations (each draw holds all four) and nonzero crop origins on both axes with x0 ≠ y0 |
| 9 Value witnesses | **Applied as tie witness** | C4 forces exact binary ties at three decimals (54.0625, 54.5625, 57.0625) against the pinned `n`. Range endpoints and near-tolerance witnesses do not apply: there is no tolerance |
| 10 Two-point delivery | **Narrowed** | Point 1: the runner's own parse of the closed file. Point 2: the pinned `appearance::build` of the reopened dictionary must give the same bytes. If they disagree on C1 the row is void (X70 (6)). Compositor and presented-frame observables do not apply |
| 11 Written files | **Applied** | Every field the app's reader consumes on reopen is bound, and also the increment structure, which no reader "consumes" as a field but every reader depends on |

X70 (1) geometry and (3) conversions map to the rotation set and the tie witness. X70 (4) cache tiers: the row lists
the one tier found (the display `AppearanceCache`) and leaves it uncredited. X70 (5) provenance: the reopen and
display check is marked as a diagnostic only.

### Hard counterexample

**A host that stores the comment dictionary without `/AP /N`.** PDFCraft draws it correctly, because `display_bytes`
(`document.rs:883-900`) adds a display-only appearance through `with_missing_appearances_cached` (`draw.rs:392-418`).
That appearance is never saved, so a reader that does not redraw FreeText from `/DA` and `/RC` shows nothing.

**Caught on save and reopen by the Appearance check** (held clause, applied to every saved file in every case). The
runner's own parser requires `/AP /N` to be an indirect Form XObject. The Content check then requires its bytes to
equal the pinned program, and the Font check requires a self-contained Helvetica WinAnsi resource. In the probe,
`NoAppearance` fails only K8 (measured), so it is the one clause that catches it. Its near relatives are also caught:

- `StaleAppearance` (the appearance carries another text) fails K11;
- `NoFontResource` (a viewer must substitute) fails K10;
- `MatrixDropped` and `Turn270As90` (a turned page draws sideways in another reader) fail K9.

**Still uncredited.** A reader that ignores a present `/AP` and redraws FreeText from `/DA` and `/RC` can still differ.
The row binds `/RC` and `/DS` to the pinned `rich_text` output but does not credit any other reader's redraw.
Font rasterisation of the standard 14 Helvetica in other readers is also uncredited.

### Probe (measured)

**Source.** `~/.cache/p18-1213/probe/src/main.rs`, 1,491 lines of dependency-free Rust with no comments, SHA-256
`19606cc42be694dd9466b9609bfde3098b404b5cc5c4a0d57cb3e249d5eed829`. It was built with
`TMPDIR=~/.cache/p18-1213/tmp CARGO_TARGET_DIR=~/.cache/p18-1213/target cargo build --release --offline -j 3` on
rustc 1.99.1. Its output is in `~/.cache/p18-1213/probe-out.txt`.

**What it models.** It writes real PDF bytes:

- original files with a classic xref table, or with an xref stream whose pages sit in an object stream;
- a toy standard-security cipher (XOR per object, standing in for RC4 or AES) with `/P`;
- a host session with add, Undo and incremental save, following the pinned writer's rules for reals, `/Prev`,
  section kind, `/ID` and `/ModDate`;
- the pinned text-box appearance program for one line in Helvetica.

The verifier parses the saved bytes on its own: `startxref`, the `/Prev` chain, tables and xref streams, object
streams, literal strings and streams. It then applies checks K1–K13 (K1 increment, K2 chain, K3 kind, K4 offsets,
K5 lists, K6 Rect, K7 fields, K8 appearance, K9 box and matrix, K10 font, K11 content, K12 refusal, K13 identity).
Streams are not Flate-compressed in the model (the pinned `form` uses `Stream::flate`; the runner decodes first).

**Fixed witnesses (measured).**

- C1 content: `54.5 72.5 89 19 re S`, `54 72 90 20 re W n`, `1 0 0 1 57 78.2 Tm (REVIEW-17) Tj`.
- C3 at 90°: `/Rect [532 66 552 156]`, `/BBox [0 0 90 20]`, `/Matrix [0 1 -1 0 552 66]`. At 270°: `[60 636 80 726]`
  with `[0 -1 1 0 60 726]`. At 180°: `[468 700 558 720]` with `[-1 0 0 -1 558 720]`.
- C4 ties: pinned `54.562`, `54.062`, `57.062`. Half-up: `54.563`, `54.063`, `57.063`.

**Held draws (measured).** Seeds `0x5018121300000000` to `…07`. Admission rejected 3, 12, 11, 4, 26, 69, 1 and 11
candidates before each admitted draw. Every drawn value is printed in `probe-out.txt`. For example, draw 0's 180° page
is crop [22.0033 28.1183 526.4454 574.7048], text REVIEW-98, offset (40.4486, 22.3855), size (134.4738, 19.9918),
s 9.56, giving `/Rect [351.5229999999999 532.3275 485.99679999999995 552.3193]`.

**Results.** A run is the fixed cases plus one held draw. "Held alone" is the held clause without the fixed cases.

| Wrong host | Runs failed | Held alone | Checks failed |
|---|---:|---:|---|
| Reference (control) | 0/8 | 0/8 | none |
| NoAppearance (the counterexample) | 8/8 | 8/8 | K8 |
| AbsoluteAnchor (ignores crop origin) | 8/8 | 8/8 | K6, K9, K11 |
| IgnoreRotationAnchor | 8/8 | 8/8 | K6, K9, K11 |
| FullRewrite (instead of increment) | 8/8 | 8/8 | K1, K2, K3 |
| MissingPrev | 8/8 | 8/8 | K2, K5 |
| PrevOffByOne | 8/8 | 8/8 | K2 |
| XrefOffsetShift | 8/8 | 8/8 | K4 |
| TableAfterStream (xref style mix) | 8/8 | 8/8 | K3 |
| HeaderRewrite (edits the original bytes) | 8/8 | 8/8 | K1 |
| ObjStmPageStale (page left in its object stream) | 8/8 | 8/8 | K5 |
| RectThreeDecimals | 8/8 | 8/8 | K6 |
| RectF32 | 8/8 | 8/8 | K6 (held only: the fixed values are exact in binary32) |
| ContentShortest | 8/8 | 8/8 | K11 |
| ContentHalfUp | 8/8 | **4/8** | K11 (C4 catches it in every run) |
| TfAfterText (operator order) | 8/8 | 8/8 | K11 |
| StaleAppearance | 8/8 | 8/8 | K11 |
| NoFontResource | 8/8 | 8/8 | K10 |
| NoPrintFlag | 8/8 | 8/8 | K7 |
| NotInAnnots | 8/8 | 8/8 | K5 |
| AlwaysFirstPage | 8/8 | 8/8 | K5 |
| MatrixDropped | 8/8 | 8/8 | K9 |
| Turn270As90 | 8/8 | 8/8 | K9 |
| IgnorePermissions | 8/8 | 0/8 | K12 (C5) |
| PlainOnEncrypted | 8/8 | 0/8 | K7, K11, K13 (C6) |
| RegenerateId | 8/8 | 8/8 | K13 |
| StaleSaveAfterUndo | 8/8 | 0/8 | K1, K2, K5 (C2) |

**Ablation (measured).** With only one check removed, these wrong hosts pass every run:

- K1: HeaderRewrite. K2: PrevOffByOne. K3: TableAfterStream. K4: XrefOffsetShift.
- K5: NotInAnnots, AlwaysFirstPage, ObjStmPageStale.
- K6: RectThreeDecimals, RectF32. K7: NoPrintFlag. K8: NoAppearance.
- K9: MatrixDropped, Turn270As90. K10: NoFontResource.
- K11: ContentShortest, ContentHalfUp, TfAfterText, StaleAppearance.
- K12: IgnorePermissions. K13: RegenerateId.

The brief's PDF classes map like this:

- incremental update versus full rewrite: FullRewrite, HeaderRewrite;
- object stream and xref consistency: ObjStmPageStale, TableAfterStream, XrefOffsetShift, PrevOffByOne;
- content stream operator order: TfAfterText;
- annotation appearance stream versus dictionary: NoAppearance, StaleAppearance;
- rotation: MatrixDropped, Turn270As90, IgnoreRotationAnchor;
- decimal precision: RectThreeDecimals, RectF32, ContentShortest, ContentHalfUp;
- encryption and permission flags on save: IgnorePermissions, PlainOnEncrypted, RegenerateId.

**Font subsetting and ToUnicode** have no mutant. The row draws standard-14 Helvetica with WinAnsi encoding and
embeds no font, so subsetting and ToUnicode do not arise. Text outside WinAnsi is uncredited. **User unit** has no
mutant either: no page has `/UserUnit`, and the row declares that uncredited.

### Validation (measured, 20:21–20:23 UTC)

All runs used a scratch copy under `~/.cache/p18-1213/val/`, with `docs/system/plan/joins` and `gates` copied, this
row and this manifest installed, and the xtask at `tools/xtask/target/debug/xtask`.

- **`joins docs <scratch>/joins`** exits 0. Its report differs from the installed one only in seam use counts:
  PD-16 goes from 13 to 14 and PD-26 from 5 to 4.
- **Structure check.** Renaming `held:` in the scratch row makes `joins` exit 1. Restoring it gives exit 0.
- **`seams <scratch>/joins ..`** reports `seams 780 verified`.
- **`--gates pdfcraft`** exits 1 without reviews (RB95 and RB96 missing). It exits 0 with two stand-ins whose only
  line is `Verdict PD034: accept f15b2a6d0148b0a2`, and prints `PG1/PD-R1 1`. With one stand-in on a stale hash it
  exits 1. All stand-ins were deleted afterwards.
- **`joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates`** prints `f15b2a6d0148b0a2`.

### PDF fault classes the checklist lacks

1. **Revision integrity.** The original bytes must survive as a prefix, with one new `%%EOF`, the `/Prev` chain,
   offsets that hit `n 0 obj`, and the section kind continued. Item 11 binds fields, not file structure.
2. **Object-stream residence.** An object redefined in an increment must leave its old object stream through a new
   type-1 entry. Otherwise readers keep the old version.
3. **Appearance stream versus dictionary.** A stored appearance must exist, match the dictionary it was drawn from,
   and be self-contained (resources and matrix). A viewer that redraws in memory hides its absence. This is a
   "display-only regeneration" class, close to MX1's "host label is not the operand", but for files.
4. **Two number writers per file.** Dictionary reals (shortest round-trip) and content operands (three decimals,
   ties to even) round differently. A row needs a witness for each, because one writer's witness says nothing about
   the other.
5. **Operator grammar and order in content streams.** `Tf` before text, the clip before `BT`, and `ET` closing. Pixel
   items have no notion of operator order.
6. **Permission bits and encryption on save.** Refusal under `/P`, new strings and streams encrypted under the file
   key, and `/ID[0]` kept because the key depends on it. Item 2's "refusal" is generic.
7. **File identity.** `/Root`, `/Info` and `/ID` must be stable across increments, and an `/Info` must exist so the
   writer only stamps `/ModDate`. A correct host would fail a row whose inputs lack them.
8. **Page rotation as a matrix, not pixels.** The appearance `/Matrix` and the swapped box sides are exact values.
   Item 8's "geometric witnesses" assume planes.
9. **Other readers' redraw policy.** Whether a reader honours `/AP` or redraws from `/DA` and `/RC` cannot be
   observed in the closed file. It needs an explicit uncredited line.

Items 3, 5, 8, 9 and 10 are written for pixel planes and cache walks. For a document format they mostly become
"not applicable" or "narrowed", which a writer must argue each time. A short PDF companion list (classes 1–9 above)
would make that mechanical.

**README recipe (adding an app).** The recipe worked without a new runner observable. The cost was the trace:
about 12 minutes of source reading across two repositories (PDFCraft and the craft-libs PDF layer). Without the
trace, the row would have missed the display-only appearance path, the two number writers and the `/Info` and `/ID`
requirement. The last of these was found only after the first hash, and changed the row once.

### Not verified (hypothesis unless marked)

- **The probe models the pinned code; it does not run it.** The appearance program assumes `AppearanceDrawing::new`
  adds nothing before the border at opacity 1 with no fill, and that `font_resources` writes exactly the four keys
  bound. The row voids itself if the pinned `appearance::build` disagrees on C1, but nobody has run that build.
- **Tie rounding.** Half-to-even was measured with rustc 1.99.1, not with PDFCraft's pinned toolchain.
- **Encryption.** The probe's cipher is a stand-in. A real RC4 or AES increment, and the pinned rule that changed
  encryption forces a full save (`writer.rs:285`), were not exercised. C6 keeps the same encryption, so the
  incremental path applies (source).
- **Undo and dangling objects.** After Undo the probe writes only the page and `/Info`. If the pinned
  `overlay_changes_from` also writes the orphaned comment objects as free entries, K5 still passes, because it
  counts only in-use objects. If it rewrites them in use, K5 would fail a correct host. Not checked.
- **`/RC` and `/DS`.** They are bound to the pinned `rich_text` output but are not in the probe.
- **No runner, guest or PDFCraft session ran.** The guest command, its document.read of crop and rotation, and the
  document.edit proposal are paper. The gate needs the X69 recorder before any credit.
- **Item marks are one writer's reading.** Blind reviews RB95 and RB96 have not been written.
