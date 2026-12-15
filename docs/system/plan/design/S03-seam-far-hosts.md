# SEAM-F: recheck of 173 seam rows whose files changed

> **Integrator note (Fable, 15 December 2026).** Task SEAM-F, returned by 08:12 UTC. Recheck of the 173 seam rows of
> the nine far hosts whose files changed: [S03-seam-far-hosts.tsv](S03-seam-far-hosts.tsv). 133 hold, 40 changed.
> Continues [S02](S02-seam-recheck.md). **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

Inputs confirmed 15 Dec 2026. The source table and refresh guide are from plugins-home `ed2af48`.
All nine HEADs match the supplied pins. Every recorded study revision resolves locally.
I compared Git blob IDs at the study revision and HEAD for every seam path in these nine hosts, counting each
row separately when paths repeat. The selected IDs match every host list in FOUNDATIONS.md exactly.

## Verdicts

| App | Study revision | HEAD | Rows | holds | changed | moved | gone | cannot tell |
|---|---|---|---:|---:|---:|---:|---:|---:|
| cadcraft | `8273ef22d617` | `377ba49718ae` | 8 | 8 | 0 | 0 | 0 | 0 |
| craft-anything | `b8be97a8ce47` | `d03b11f1a736` | 6 | 5 | 1 | 0 | 0 | 0 |
| deckcraft | `720c81d951b5` | `e330d6e5ea50` | 6 | 4 | 2 | 0 | 0 | 0 |
| gridcraft | `607466faeaf4` | `0a7149122223` | 5 | 4 | 1 | 0 | 0 | 0 |
| mailcraft | `fc280110faa7` | `1f3717f70739` | 18 | 14 | 4 | 0 | 0 | 0 |
| notecraft | `544156880190` | `930c6b3326ac` | 10 | 10 | 0 | 0 | 0 | 0 |
| pdfcraft | `80acbd07015b` | `4c05bfe64d66` | 26 | 20 | 6 | 0 | 0 | 0 |
| solidcraft | `fbbba21c490a` | `aea574c6b61f` | 90 | 65 | 25 | 0 | 0 | 0 |
| stencilcraft | `8d34572e4c9f` | `ccb972a600a2` | 4 | 3 | 1 | 0 | 0 | 0 |
| **Total** | | | 173 | 133 | 40 | 0 | 0 | 0 |

## Changed or gone seams and adapter implications

- **CA-02** (`crates/engine/src/workspace.rs:340`). CheckResult gains a persisted, one-based check number within the manifest, independent of the check round. Key individual saved results by workspace and check number and keep the round for screenshot grouping.
- **DK-04** (`crates/engine/src/lib.rs:819`). The session edit boundary now also accepts an explicit connector reroute target for off-screen edits while retaining the visible selection. Include connector geometry in the affected set for an off-screen shape edit.
- **DK-10** (`crates/engine/src/cmd/file.rs:764`). Single-slide picture export now adds the format extension when the requested path has no extension or an empty extension. Broker and review the actual resolved picture path.
- **GC-48** (`crates/engine/src/cmd/insert/links.rs:105`). A note or comment update clears preserved note text when the text or named author changes. Include preserved note text in the effect set of an annotation update.
- **MA-01** (`crates/model/src/message.rs:331`). Message now records sealed-parts state and the server-listed envelope fields separately. Represent undisclosed text, parts and envelope fields as unknown and key grants on native account and item identity.
- **MA-05** (`crates/engine/src/undo.rs:52`). Undo now records changed calendars as well as changed events and reconciles calendar server state on restoration. Include calendar records and affected read generations in calendar undo coverage.
- **MA-17** (`crates/engine/src/cmd/calendar.rs:501`). Calendar creation now checks destination writability before making an event unless an attendee meeting is explicitly kept locally. Resolve the actual writable destination and the local-only choice before approval.
- **MA-40** (`crates/model/src/search.rs:995`). A sealed message now fails both positive and negative attachment predicates when the attachment test is evaluated locally. Model unknown attachment presence separately from yes and no.
- **PD-01** (`crates/engine/src/session/editing.rs:152`). The checked edit path now prunes measurement-group references to removed annotations and aborts the edit if pruning fails. Include indirect measurement-group mutations and their failure in reviewed edit effects.
- **PD-02** (`crates/redact/src/lib.rs:566`). Redaction now uses a dedicated overlay stamp that wraps oversized remaining page content after removal, with excessive nesting still refused. Qualify exact redaction bytes for large pages and surface remaining refusal conditions.
- **PD-04** (`crates/engine/src/edit/run.rs:1158`). The session redaction path now prunes measurement-group references after the native report is captured and before the edit commits. Include measurement-group cleanup in the destructive action and retain exact-byte verification.
- **PD-14** (`crates/engine/src/session/save.rs:366`). Signing now refuses repaired PDFs flagged for unsettled object generations and can require saving and reviewing the rewritten file first. Bind approval to the reopened repaired bytes and surface native signing refusals.
- **PD-24** (`crates/engine/src/printcheck.rs:146`). Print readiness now reports overprint use and what could not be inspected. Carry overprint evidence and omissions together in the preflight projection.
- **PD-32** (`crates/engine/src/ocr.rs:883`). OCR preprocessing now divides raster DPI by the host's sheet-fit factor for oversized scanned pages. Derive recognition DPI using sheet fit and retain the inverse for placement on the original raster.
- **SO-01** (`crates/doc/src/document.rs:1329`). The persisted feature model adds component-pattern seeds, per-flange bend overrides and mid-surface tolerance, and extends revolve termination semantics. Carry the new optional fields and termination geometry in a typed feature projection.
- **SO-100** (`crates/engine/src/cmd/features.rs:4342`). Finger-joint clearance and edge-offset formula checks now use the document length unit the feature rebuild uses. Evaluate length formulas with host feature units before approving the cuts.
- **SO-101** (`crates/engine/src/cmd/features.rs:5330`). Rectangular component patterns can now keep a selected non-first root occurrence as a timeline seed. Bind each pattern seed to its occurrence path.
- **SO-102** (`crates/engine/src/cmd/features.rs:5828`). Circular component patterns can now keep a selected non-first root occurrence as a timeline seed. Bind each pattern seed to its occurrence path.
- **SO-104** (`crates/engine/src/cmd/features.rs:7220`). Hole depth, drill and clearance validation now uses the same design-unit interpretation as feature rebuild. Keep the formula and design unit in a reviewed hole proposal.
- **SO-107** (`crates/engine/src/cmd/features.rs:9250`). Scale now resolves a placed about-point on the picked body when that body can be identified. Bind a scale anchor to its source body and frame.
- **SO-110** (`crates/engine/src/cmd/features.rs:2758`). Revolve now accepts a planar face for To Object termination and solves to that face's plane. Carry the face witness and termination reference in the typed revolve plan.
- **SO-112** (`crates/engine/src/cmd/features.rs:1847`). Extrude extent parsing now rejects unsupported extent values instead of silently falling through to top-level distance and taper. Send a supported extent keyword or the host's explicit top-level distance and taper.
- **SO-114** (`crates/engine/src/cmd/mesh.rs:197`). Mesh section-stack plane resolution now includes the design's length unit in the evaluation values. Use host-resolved planes when comparing section sketches.
- **SO-17** (`crates/engine/src/cmd/features.rs:4217`). Combine now inserts a redefined operation after the suppressed slot and removes dependent pattern seeds when it separates a placement. Include occurrence dependencies and timeline position in the effect set of a combine.
- **SO-23** (`crates/engine/src/cmd/sketch_create.rs:555`). Sketch lettering now normalizes line breaks and removes selected invisible code points before it builds outlines. Preview and compare the normalized text when checking generated lettering.
- **SO-24** (`crates/engine/src/cmd/sketch_import.rs:1035`). Joined DXF now emits alternating nested profiles and gives islands inside holes the CUT layer when role layers are requested. Review nested contours and role layers from the emitted DXF.
- **SO-31** (`crates/doc/src/bom.rs:348`). BOM rows now count qualifying body-pattern and mirror copies of a whole part per placement. Use native row quantities and preserve the distinction between listed occurrences and counted parts.
- **SO-34** (`crates/doc/src/document.rs:6244`). Feature records now store separate split-piece names for joins that keep touching bodies separate. Project split-piece names independently of ordinary feature outputs.
- **SO-35** (`crates/doc/src/document.rs:7412`). Timeline folder IDs and parent references now use ObjectId while current allocation still emits numbered IDs. Keep folder IDs opaque and preserve support for existing numbered values.
- **SO-50** (`crates/engine/src/cmd/drawing_template_import.rs:56`). SVG sheet-template import now records skipped text after the first run in its import report. Expose skipped text in import review.
- **SO-52** (`crates/engine/src/cmd/file.rs:5472`). STEP export adds a products structure mode that cannot be combined with PMI or face-name options. Bind product structure to the approved export options and enforce the exclusions.
- **SO-53** (`crates/engine/src/cmd/file.rs:6322`). Mesh save now supports chord-only curved-face tessellation in addition to the existing shaped default. Capture curved-face mode in the approved mesh recipe.
- **SO-56** (`crates/engine/src/cmd/file.rs:4570`). Native save now recognizes alternate spellings of the active file when applying the same-file save path. Check destination identity before authorizing save-as.
- **SO-62** (`crates/engine/src/cmd/interference.rs:632`). Overlap measurement now treats an empty retry after an implausible intersection result as inconclusive unless disjointness is certified. Preserve unchecked pair outcomes in geometry-check findings.
- **SO-72** (`crates/engine/src/cmd/file.rs:5560`). STL export now accepts a chord-only curved-face tessellation mode. Specify the curved-face mode when exact export reproduction matters.
- **SO-76** (`crates/engine/src/cmd/features.rs:1345`). Feature insertion now validates and normalizes body names and renames conflicts with names assigned after a rolled-back history marker. Resolve stable output references from the adopted feature and the returned names.
- **SO-86** (`crates/engine/src/cmd/component_link.rs:7085`). Relink now reports removed joints and motion links as well as pose changes and can recover renamed joint faces. Review removed, recovered and displaced joint relationships as part of relink.
- **SO-98** (`crates/engine/src/cmd/file.rs:5658`). OBJ export now appends .mtl unless the destination ends in .obj, and accepts chord-only curved-face tessellation via mesh options. Resolve the companion destination and include both output paths and mesh options in approval.
- **SO-99** (`crates/engine/src/cmd/sketch_import.rs:1355`). Sketch SVG now draws alternating nesting levels so solid islands inside holes are retained. Validate nested outlines and holes against the native SVG.
- **ST-09** (`crates/engine/src/production.rs:51`). Production replacements now clean up removed operation memberships and assign slice pieces to their own source shape's operations. Carry source operation membership through replacement and review every resulting piece.

## Coverage and common foundation

Every selected file and named seam was found and rechecked. No rows were moved or gone.
The changed seams identify host-specific inputs, output evidence, identities, effect sets and refusals.
No selected row asserts a cross-host invariant, and the source recheck found no contradiction to sharing a common base.

## Method notes

Read-only Git tree, blob and diff checks, with direct callers or delegated helpers inspected where they bear on
the recorded claim. A line-number shift within the original file counts as holds when the claim and its behavior
still apply. Changed includes material differences in admitted input, recorded data, side effects or output evidence.
Related code changes can appear on holds rows when the named seam retains its recorded behavior.
These are static source findings. No builds, toolchain commands or runtime tests were run.
