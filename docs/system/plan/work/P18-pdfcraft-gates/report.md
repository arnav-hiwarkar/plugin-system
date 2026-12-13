# P18 · PDFCraft PD034 converted with the MX3 checklist

**13 December 2026, 20:06–20:24 UTC · writer P18 (Opus Medium) · proposal only, not committed.** Only PD034 changed:
[pdfcraft.tsv](pdfcraft.tsv) differs from the installed join in one row (2 diff lines). [gates-pdfcraft.tsv](gates-pdfcraft.tsv)
proposes **PG1/PD-R1** at hash **`f15b2a6d0148b0a2`**, reviews RB95-pd-review.md and RB96-pd-review.md. App source is
PDFCraft `80acbd07015b` (read with `git --no-lazy-fetch show`, never built), and its PDF object layer is craft-libs
`9888a585552d` `crates/pdf/src/cos/` (`craft-pdf` pin, pdfcraft `Cargo.toml:45`). Tags: **source** = read at the pin,
**measured** = probe run, **paper** = reasoning only, **hypothesis** = not checked.

## Answer

- **Yes, on paper and in a model.** The probe's reference host passes the fixed cases and all eight held draws. Each
  of 26 wrong hosts fails all eight runs (measured). Each of the 13 checks has at least one wrong host that only that
  check catches, so removing any one check lets a named fault through (measured). No review round was needed to get
  there, but no review has run yet: RB95 and RB96 decide whether the first round holds.
- **What the checklist did.** Items 1, 2, 4, 6, 7 and 11 applied directly. Items 3, 5, 8, 9 and 10 are written for
  pixel planes and cache walks. For a saved PDF they apply only in a narrowed form, or not at all (table below).
- **What it lacks for PDF.** Nine PDF fault classes have no checklist item (list at the end). The four that changed
  the row were: incremental-revision integrity, appearance stream versus dictionary, the two different number
  writers (dictionary versus content stream), and permission and encryption on save.

## Choice

PD034 is the one row of the 34 without a `missing:` operation whose guest output the host stores in the PDF, draws
into an appearance stream, saves as an incremental revision and reopens, all checkable from the closed file. Its
original intent (a "REVIEW-17" label anchored to two different crop origins) maps onto a native text-box comment
whose position and appearance are deterministic functions of the guest's numbers, so every check can be exact.

**Changed cells.** Scopes, seams (PD-26, the image stamp seam, replaced by PD-16, the effective page boxes the guest
reads), compute (`wasm,host-kernel`: the guest computes the anchor), refusal, saved, comparison, acceptance, status
(`paper+converted`) and evidence. Operations (`command`) and UI did not change.

## Trace (item 1), PDFCraft `80acbd07015b` unless noted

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

## Checklist, item by item (MX3)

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

## Hard counterexample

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

## Probe (measured)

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

## Validation (measured, 20:21–20:23 UTC)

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

## PDF fault classes the checklist lacks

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

## Not verified (hypothesis unless marked)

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
