# RB95 · PDFCraft PD034 · round 1

13 December 2026 UTC · PG1/PD-R1 · [candidate line 33](P18-pdfcraft-gates/pdfcraft.tsv#L33). I reproduced the manifest hash with `xtask joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates`. Only the row binds the gate.

**Yes.** A host can check the wrong permission, reset the saved page rotation or attach another comment's appearance to the new one. Each passes C1–C6 and both files in every admitted draw under the decoded-string reading of C6, independently of the generator. The null still fails for a do-nothing guest. These faults affect the saved document or the stated refusal. None requires a claim about screen pixels.

## Evidence and scope

**Source.** App paths below are under PDFCraft `80acbd07015b`, `crates/`. Library paths are under craft-libs `9888a585552d`, `crates/pdf/src/`, pinned by PDFCraft `Cargo.toml:45`. I checked library blobs against that tree with `git hash-object`.

**Paper trace.** For an approved page, the [command](../../kinds.md#L277) reads effective boxes through `document.read` at PD-16, `engine/src/document.rs:786–788`, and rotation from `model/src/lib.rs:84–89`. PD-16 alone returns five boxes. The guest maps the label through `view_matrix_for` at lines 118–126. Under `document.edit`, PD-01 `Session::apply` at `engine/src/session/editing.rs:141–158` leads to `Edit::AddAnnotation` at `engine/src/edit/run.rs:666–668`. Creation draws and links the comment at `annot/src/create.rs:518–525`. PD-06 `engine/src/session/save.rs:14–39` supplies the file. Without the edit, C1 page 1 has no comment and fails Lists. A fresh unchanged input also fails Increment.

**Measured.** I wrote my findings in `~/.cache/rb95-1213/independent.md` before reading the writer's report or code. I then extended a scratch copy of P18's byte model (source SHA-256 beginning `19606cc42be694dd`). I changed C5 to use page 1 as written. P18's `probe/src/main.rs:1282–1286` uses page 0. The model control passed and all 26 original faults failed the combined test. All eight draws were feasible. See `~/.cache/rb95-1213/run.txt:1–40` for the seeds, values and rectangles, lines 41–84 for 26 original and 17 additional variations, and lines 85–100 for boundary checks. Pass below means the fault escapes. K numbers refer to P18's model.

## Escapes and deciding tests

**1. Permission and refusal.** Source and measured. The pin calls `annotate()` at `engine/src/edit/run.rs:53,77–82`. Replace it with `modify()`. C5 and C6 flip bits 3 through 6 together. H has no permission contrast. The wrong branch therefore passes, including the exact comments refusal. Extracted `crypt.rs:98–126` gave these user results.

| /P | bit 6, annotate | bit 4, modify |
|---|---|---|
| −64, C5 | deny | deny |
| −4, C6 | allow | allow |
| −36 | deny | allow |
| −32 | allow | deny |

Run the four combinations on the same placement. Pin the handler and use a distinct nonempty owner password so the empty password authenticates as user (`crypt.rs:216–245`). Checking restrictions only for a user is correct. An owner has all permissions. A host applying the mask to owners also passes these cases. Open the denied fixture as owner and require success or exclude that route explicitly.

**Paper.** A guest that omits the crop check and proposes every request passes because every request fits. Even the largest H extent is at most 200 × 100 pt in a crop of at least 400 × 400 pt. Test a flush edge and a 1/16 pt overrun on each side at each rotation. In F0 page 1 use x = 450 and 450.0625 pt for width 90 pt. The probe separated the right edge at all four rotations. Require zero proposals on overrun, unchanged state and identical save. Record the actual guest call and proposal via `obs.route_trace@1` and `obs.handoff@1`, with `obs.native_state@1` for refusal and history. Equal file bytes alone cannot distinguish guest refusal from host rejection. The installed join's bleed limit and unselected-page preservation at `joins/pdfcraft.tsv:33` also need an explicit scope decision. Crop and bleed are distinct boxes (`organize/src/boxes.rs:74–91`).

**2. Latest page.** Source and measured. Compute everything correctly, then set the redefined page's `/Rotate` to 0 while updating `/Annots`. The old prefix, offsets, lists, `/PCTextRotate`, form and regenerated program all agree with the original inputs. In C3 at 90° the first mapped corner is (552,66) pt. In the new view its offset is (516,18) pt instead of (18,24) pt. No renderer is needed. The pin edits the list at `annot/src/lookup.rs:137–156`. Compare the resolved before and after graphs by object identity and generation. Allow only the specified list edits, new comment and form objects, date stamp and revision bookkeeping. Preserve page order, inherited geometry, contents, resources, unrelated objects and existing comments. Specify clean fixtures with absent initial lists and no ancillary edits.

**3. Stored appearance.** Source and measured. Missing `/AP` fails Appearance. At `engine/src/document.rs:883–903` and `annot/src/draw.rs:392–437` the app builds a display copy only when needed. The skip test checks whether the appearance dictionary contains `N`. It does not validate the stream. K8 alone catches P18's omission because its K5 counts only encountered references and skips a missing stream. A Lists check requiring one distinct new stream per new comment would also catch that omission.

Keep the correct `/N` and give each subsequent comment in a multi-page batch a `/D` reference to the previous comment's normal stream. This passes even the model's exact font check. It adds no object. H makes the foreign text provably different on every draw. Removing `/AP` before rebuilding discards this evidence. The pin explicitly removes `/D`, `/R` and `/AS` at `annot/src/draw.rs:290–317`. The stored graph differs from the one the app builds even if no reader ever selects the down appearance.

Changing only the normal form's `/FormType` from 1 to 2 also passes K8–K11. The pinned builder writes 1 at `annot/src/appearance.rs:497–504`. This is a dictionary difference even when the decoded bytes match. A strict form validator could reject it. Independently, adding `/PCFillSign true` passes yet reclassifies the comment at `annot/src/lookup.rs:193–200` and `info.rs:248–249`. Require exact permitted keys and types recursively for the native comment, `/AP << /N … >>`, decoded form dictionary and resources, accounting separately for storage filters and length. Zero widths for codes 45–87 **fail** K10, which compares the complete font dictionary. Keep that exactness in the row. Extra widths would override the standard advances (`fonts/src/pdf.rs:1167–1169,1259–1275`).

**4. Rounding.** Measured. A writer rounding exact positive ties down passes every C4 tie because each lower thousandth is even. It also passed P18's eight draws. For positive binary64 operands, the exact three-place ties are odd multiples of 1/16. Down differs from even precisely when 16 times the value is an integer congruent to 3 modulo 4. I tested all 11 variable program operands per page. With P18's generator starting at seed `0x95cd000000000000` and incrementing by one per draw, 4,079 of 4,096 admitted draws and **496 of 512 eight-draw batches** escaped (96.875% of batches). This estimates that generator only. No admission decision used a fault. Cover both parities and their immediate binary64 neighbours. Changing C4 x0 to 36.1875 pt gives 54.1875 pt, pinned `54.188` versus `54.187`. The measured rate exceeds X70's 5% escape threshold even without relying on any other fault.

**5. Encryption.** Source and measured model. C6 lets a writer encrypt both required objects correctly and also append a plaintext PDF comment containing REVIEW-17 before the new objects. All offsets remain correct. The null claims plaintext fails, but neither checked payload contains that leak. Bind the whole appended region, including allowable syntax between objects and all new strings and streams. Compare ciphertext to the corresponding pre-encryption bytes, accounting for compression before encryption. Pin the handler, filters and object identities.

C6 also risks rejecting the pin. `cos/security.rs:328–334` forces the hex flag on encryption and retains it on decryption. `cos/writer.rs:118–148,210–215` therefore writes a hex string. The extracted serializer confirmed the flag selects angle brackets even for printable bytes. Require literal syntax on unencrypted fixtures and compare decrypted string bytes with T on F3. P18's literal-only toy representation hides the distinction.

## Remaining controls

| Fault | Outcome and deciding clause |
|---|---|
| Earlier xref offset, older `/Prev`, first ID string, stream length or header byte changed | **Fail**, Increment. Measured one changed byte at each location with an identical suffix. A full rewrite with that same suffix also fails. An identical whole prefix and suffix has no observable difference at this sink. |
| Wrong new `/Prev`, shifted offset, stale compressed page, wrong section kind | **Fail**, Chain, Offsets, Lists and Kind respectively. A stale S2 after Undo fails Increment. |
| Only 90° BBox wrong, 270° matrix copied from 90°, 270° MediaBox anchor, wrong DA, stale text | **Fail**, C3 and H exercise Box, Rect, Fields and Content. The DA fault also violates Fields on C1. |
| Same shortest writer everywhere, same three-decimal writer everywhere, half-up, omitted zero in `0.5`, exponent in content | **Fail**, C4 Content, C4 Rect, C4 Content, C3 Content and byte-exact Content respectively. Binary32 Rect fails H. |
| Exponent in Rect only | **Pass** in the model's permissive f64 parser. A strict PDF parser can reject it. Require the raw tokens from `cos/writer.rs:83–103` if claiming shortest syntax. No positive fractional dictionary coordinate below 1 is required on these inputs. |
| Narrow only above 2²⁴ | **Pass**, no such geometry is exercised. The extracted writer preserves 16,777,217, which binary32 changes. Bound the claimed numeric domain or add a translated crop in that range. |
| Encrypt stream only, leave Contents clear | **Fail**, C6 raw comparison and decrypted Fields. Forced wrong object key fails decrypted Fields in the toy model. A bug triggered only after deletion **passes** since C6 deletes nothing. Use a prior deletion and an object-dependent handler. Some AES-256 paths use the file key directly (`crypt.rs:418–436`). |
| S3 frees both removed numbers, omits both entries or rewrites them in use below S2 Size | All three **pass** Lists and Offsets in the model. This is feasible. The row does not specify orphan disposition. |

**Source, C2.** After each successful save call `mark_saved` with those bytes (`engine/src/session/save.rs:64–95`). Calling `save_bytes` alone does not rebase. Undo restores the snapshot (`session/editing.rs:455–463`). When rebased on S2, `save.rs:30–35` overlays it. Library `cos/document/objects.rs:1008–1020,1048–1051,985–988` frees missing numbers with generation incremented. `cos/writer.rs:304–318,727–738` emits free rows. Require that disposition only for exact pin parity. Distinguish it from never-saved unlinked additions. Also replace “above P's /Size” with “at or above”. The first new object can equal Size (`cos/document/open.rs:198`, `objects.rs:967–982`, measured 7 = 7). Specify generation-zero fixtures or check the actual generation.

## Reproduction and limits

Run in `~/.cache/rb95-1213` with `TMPDIR=$PWD/tmp` and `CARGO_TARGET_DIR=$PWD/target` exported. I ran `cargo run -j 3 --offline --bin rb95` (model) and `cargo run -j 3 --offline --bin pins` (extracted functions, output `pins.txt`). The model changes are at `src/main.rs:617–786,794–959,1635–1708,1859–2035`. The second probe uses the pinned number, matrix, permission and string functions with a local string carrier. Neither executes a real cipher. The byte model omits rich text, compression and the pinned rebuild. For the escaping mutations the rich-text inputs stay fixed (`annot/src/modify.rs:49–53,75–102`) and the regenerated content depends on the comment's stored rotation and rectangle (`appearance.rs:1461–1489`). That part is source reasoning. No app, guest, live runner, real encrypted save or display ran. Use RN2 `obs.file_fields@1` on the frozen destination for the closed-file checks. Keep display diagnostic.

Verdict PD034: reject f15b2a6d0148b0a2
