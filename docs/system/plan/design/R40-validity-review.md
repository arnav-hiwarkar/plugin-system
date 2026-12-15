# R40 · Review of the validity rule

> **Integrator note (Fable, 15 December 2026).** Task R40, returned by 08:16 UTC. Independent attack on
> [D40](D40-validity-rule.md). 12 of 15 earlier cases closed; a saved result still becomes authored pixels through
> PhotoCraft Rasterize with no check; every editor upgrade would refuse every cached result. Answered on paper by [D40
> revision 2](D40-validity-rule-r2.md) and [D47](D47-output-routes.md). **Delivered, not accepted.** Findings are
> tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R40 · plugins-effectcraft `212e73e0a0af`, plugins-filmcraft `9a5b06ca4b9f`,
plugins-photocraft `f488dbacd4bb`, design branch `design/three-editor/medium-ed2af48` · Opus Medium independent
review; source reading and arithmetic only. I wrote no part of D40. Pins and all listed inputs were confirmed by
command before reading. Nothing was built or run. Committed chapters were read with `git show`, never the
plugins-home working tree. Labels: **(count)** counted by me, **(arith)** arithmetic on printed inputs,
**(est)** my estimate. Drafts are cited as `w4/<name>`, reviews as `w5/<name>`.

## 0. Answer

D40's equality is sound where it states a supplier. It closes 12 of R38's 15 cases (count). The failures are at the
edges of the tuple, not in it:

- **Mutable external bytes have no issuer.** `sources` and `resources` ask for content roots, but every native
  identity at the pins is a stamp. EC uses size and mtime, and FC uses size plus 2 MiB of head and tail.
  D40's cost line counts zero rehashed bytes "with trusted immutable identities", which is the case that does not
  exist for files on disk. S4, the same-size LUT and the same-path relink all pass through this gap.
- **"Attest" has no type.** Nothing stops a producer from reporting the request. Three pinned sites already do.
- **The reinstall claim holds at the four sinks D40 lists, but a two-step route breaks it.** Rasterize or Convert
  to Layers turns A's historical cache into authored pixels with no check. D40's own adoption sentence then lets
  every writer export them.
- **Valid results are refused on every editor update.** The editor build is a field of every D, including guest
  results whose inputs the build does not touch.

## 1. R38's fifteen cases against the 16 fields

"Closed" means the stale result is refused or the valid one accepted, and names the field or rule that decides it.

| # | Case | Result under D40 | Deciding field or rule, or what is missing |
|---|---|---|---|
| S1 | Same-id reinstall | Refused | `producer` (package content root including assets) plus the live authority generation, which D40 bumps "even on same-ID replacement" |
| S2 | LUT overwritten in place | Refused **only if** the bytes are reread | `resources` "actual file bytes". EC's LUT cache rereads only when size or mtime moves (`plugins-effectcraft/crates/effects/src/utility.rs:446`). A same-size rewrite within one mtime tick attests the old bytes. See §2 item 2 |
| S3 | Substituted font | Refused | `resources` face bytes and fallback chain. D40 names the capture sites (EC `fonts.rs:264`, FC `:301`, PC `:204`) |
| S4 | Source replaced under the same descriptor | **Open** | `sources` names a "source content root", but no pinned supplier issues one (§2 items 2–3). The register cites E4/F4/P4 sites that hold stamps or PTS only |
| S5 | Carried state, pooled instance | Refused | Closed profile: fresh isolated memory per invocation, plus `state` with explicit initial history |
| S6 | Tile order, growth, NaN bits, cancel | Refused | Closed profile fixes tile order, reservations, growth outcomes and aborts on interruption. NaN canonicalisation is only implied by "deterministic arithmetic". Name it |
| S7 | Job with an undeclared input | Refused | Profile: no guest host calls in plan or run, session reads disabled, "never read a recorded answer as today's answer". A Job result is never reusable |
| S8 | Two entries, different grants, same digest | Refused | Outside D: per-binding authority generation, compared live, plus "every reader needs its own authorized entry" |
| R1 | Edit inside the window, never read | Still refused | Inherent to a packet digest. D40 accepts this as zero incremental loss against D20. Correct |
| R2 | Unread span framed into every message | **Open** | `clock` hashes span "exposed", and D40's cost table admits 120/120 lost "if span is newly exposed". No rule says to frame only declared context. R38 fix 2 was not adopted |
| R3 | Raw range or time map in every chunk | Accepted | "Source-only chunks exclude placement mapping unless exposed", with the projection validated at the receiving cut |
| R4 | Error text per locale | Accepted | `messages` "canonical absence and error answers". Define canonical as a code, not text |
| R5 | One grant generation per package | Accepted | Authority generation "per binding" |
| R6 | PC digest stored in params | Accepted | PC split of authored projection from runtime metadata at `stack_cache.rs:54`, plus "writing a receipt leaves D unchanged" |
| R7 | Placement id framed | Accepted | Placement ID is outside D and hidden from guests |

**Count (count):** stale side, 7 of 8 refused (S1–S3 and S5–S8), with S2 conditional and S4 open. Valid side, 5 of
7 accepted (R3–R7), R1 still refused by design, R2 open. Overall 12 closed, 1 accepted cost, 2 open.

## 2. Ten attempts to get a stale result accepted

| # | Attempt | Trace | Result |
|---|---|---|---|
| 1 | PC nested smart object whose child changed | See below | **Undefined.** Accepted wrongly by the patch D40 names |
| 2 | EC precomp on disk, then proxy swapped | See below | New path: refused. Same path, size and mtime: **undefined** |
| 3 | FC segment after relink to a same name, size and time file | See below | Other path: refused, conservatively. Same path: **undefined** |
| 4 | Font updated by the OS | See below | Refused |
| 5 | GPU driver or device change | See below | **Undefined** |
| 6 | Preview-scale result promoted to full | `demand` carries quality, scale and physical resolution. EC frame keys already add `scale_milli` (`plugins-effectcraft/crates/render/src/disk_cache.rs:2150`) | Refused |
| 7 | Result made under a permission later revoked | Live authority generation at every named hand-off. Then Rasterize (`plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1085`) takes `sm.cache` with no check and makes it authored pixels | **Accepted wrongly** through Rasterize or Convert to Layers |
| 8 | Placement id reused after undo | See below | Results refused. Record ownership undefined |
| 9 | A second plugin's derived data this one read | `parents` folds the record's D, and every reader needs its own entry and binding. A reinstalled or changed producer changes its D | Refused |
| 10 | System clock or locale | The profile bans wall time, locale and ambient randomness. Error answers are canonical. The native stamps that use time are hints, not D | Refused |

**Count (count):** refused 5 (4, 6, 8, 9, 10), accepted wrongly 1 (7), undefined 4 (1, 2, 3, 5).

**1 · Nested PC child.** The outer stage key hashes the embedded child bytes
(`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:40`, folded at `rendering.rs:599`).
The child document is decoded and composited from its own layers' `sm.cache` through `Layer::surface`
(`plugins-photocraft/crates/doc/src/lib.rs:882`). That composite is cached by a hash of the outer bytes and name
(`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:384-386`). Suppose a grandchild is linked and
changes while the app is closed. The first look only records its stamp
(`plugins-photocraft/crates/engine-core/src/link_watch.rs:209-211`), so the embedded bytes do not change. D40 lists
the extension "embedded child roots", but the child root is unchanged here. The rule that catches the change is
"project the child's inputs, then bind its verified output". D40 does not say who decodes the child to project it,
or how often, and it omits the decoded-composite cache at `source.rs:384` from its PC list. The cheapest patch
that conforms to the listed sites still serves the stale child.

**2 · EC proxy.** The comp content key hashes each item's `proxy` record
(`plugins-effectcraft/crates/render/src/disk_cache.rs:2131`), so a proxy at a new path misses. Frame and layer entries
recheck their files by size and mtime only (`plugins-effectcraft/crates/render/src/disk_cache/entry_files.rs:98`).
A proxy regenerated in place with the same size passes when mtime is preserved (a copy that keeps times) or falls
in the same tick. Many exchange drives use exFAT, which stores mtime in 2 s steps. Constant-bitrate intermediates
make an equal size likely. D40's `sources` field says "content root ... original/proxy" without naming an issuer.

**3 · FC relink.** A relink writes the new path into `MediaRef`, and `hash_source` hashes `m.content()`
(`plugins-filmcraft/crates/render/src/preview.rs:331`). Relinking to another folder therefore misses every segment,
even when the bytes are identical. For the same path after an offline spell, identity is the size plus a
fingerprint of the first and last 1 MiB (`plugins-filmcraft/crates/engine/src/relink.rs:29`, `:55-78`). A
re-export that changes only middle shots at the same length keeps both. D40 again relies on an unissued content
root. With the native identity as supplier, the stale segment is accepted.

**4 · OS font update.** EC reads a face file once, lazily, and keeps its metadata
(`plugins-effectcraft/crates/text/src/fonts.rs:247-262`). D40 hashes face bytes. In a running session the old bytes
are the actual input, so the result is consistent with what was used. On relaunch the new face gives a new D.
Refused, correctly.

**5 · GPU.** `implementation` includes "device and driver class where relevant". Neither "class" nor "relevant" is
defined. EC's GPU chain key holds no device or driver
(`plugins-effectcraft/crates/gpu/src/deferred.rs:224-227`). FC's GPU path substitutes CPU pixels, or a 1×1
transparent frame, when a resident picture cannot be sampled
(`plugins-filmcraft/crates/gpu/src/lib.rs:670-674`). The backend actually used is therefore per frame. Without a
defined class and an attested backend, a driver update is accepted or refused depending on the implementer.

**8 · Placement id after undo.** EC undo swaps the whole project, including `next_id`
(`plugins-effectcraft/crates/engine/src/session/edit.rs:170`; see `w5/R19c` EC-2). D40 says "allocate outside history"
but names no mechanism. Results are safe because the placement ID is outside D, and the record's recipe and digest
are rechecked on read. The dead copy's adopted hand-edited lanes can still attach to the new copy under the
reused owner ID. That is an ownership leak, not a validity failure, and D40 leaves it to R19c's allocator.

## 3. Five attempts to get a valid result refused

| Workflow | What D40 does | What the artist sees | How often (est) |
|---|---|---|---|
| Reopen on another machine | A persistent candidate needs "trusted issuer or local provenance". There is no local provenance on the second machine. `implementation` also carries decoder and backend revisions | Every plugin result re-renders on open. With the plugin missing or unapproved, refusal instead of the saved look | Once per document per machine. Every hand-over between two artists, or a laptop and a workstation |
| Move the project folder | D holds no path, but the native lookup hints do: EC frame entries list paths, and FC hashes `MediaRef` | Previews and disk frames re-render once. This is not new with D40, which keeps native keys as hints | Once per move |
| Upgrade the editor, plugin unchanged | "A editor build" is in `implementation` for every D | Every cached and saved plugin result is refused once after each update. With the plugin missing, saved looks refuse | Each editor update. With nightly builds, daily |
| Change an unrelated layer | D is unchanged. Scope has an evaluation revision "advanced on edits" with no stated granularity | If the revision is per document, every in-flight preview render is discarded at commit on each brush stroke. If per placement, nothing | Undefined. Up to every edit in a painting session |
| Change preview quality and back | `demand` differs while at draft. Returning gives the earlier D, so the full-quality result hits | No refusal | Never |

The update row is the costly one. In a normal session of one editor build it never fires. Across a week of nightly
builds every reopened document recomputes all plugin output on its first open (est). The fix that reopens no case
is in §5.

## 4. The reinstall sequence, followed step by step

Setup as D40 "Same ID, different bytes": A enabled and finished, saved; A removed; B installed under A's id and
granted; the document is pinned to A.

**PC, cache resident.** (1) The authority generation bumps on install. The registry replaces by id
(`plugins-photocraft/crates/plugins/src/registry.rs:22`). (2) A render looks up stages by `filter_key`, which hashes the
command and params but no pin (`stack_cache.rs:51-54`). D40 rejects that hit by comparing the pin, so B's install does
not reuse A's stage. (3) The ORA solo layer (`plugins-photocraft/crates/io/src/ora.rs:602`) and the merged image
(`:684`) read through the compositor. Refused only if the check sits where the compositor reads `sm.cache`
(`doc/src/lib.rs:882`). D40 says "check before reading that layer" but places no check in that accessor. (4) Native Save
keeps A, its inputs and the historical cache, and omits the thumbnail and composite
(`plugins-photocraft/crates/io/src/lib.rs:1439`). Confirmed in text. (5) PSD unmix (`psd_export.rs:1256`): refused, as
stated.

**PC, cache purged.** The stage cache is empty. `sm.cache` is still on the layer, so steps 3–5 repeat. In both arms,
if `sm.cache` is absent, a refresh reaches `apply_to_surface`, which looks the plugin up by id
(`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:167-169`). **B runs for A.** D40 states "B never runs
for A" but names no pin-bound lookup at that site.

**The break, both arms.** Layer › Rasterize takes `sm.cache` as authored raster pixels with no plugin or authority
check (`extra_cmds.rs:1080-1093`). Convert to Layers with retained filters does the same through `baked`
(`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:216-228`). When the cache is absent, both
refresh first, which runs B (above). The result is an ordinary raster layer. D40's sentence "an independent
destructive adoption already stored as authored pixels has no live A dependency" now applies. ORA, PSD, Save and
every R08b route export it. D40's claim fails in both cache states. It holds only for one-step sinks.

**EC export.** The disk short circuit (`plugins-effectcraft/crates/ui-egui/src/frames.rs:2156`) must resolve the pin
first, which D40 states. In the purged arm the render reaches the slot. The slot is chosen by id, so B runs. If
there is no slot, the layer passes through unchanged (`plugins-effectcraft/crates/effects/src/plugin.rs:707`). An
error returns the earlier buffer (`:727-728`). Under D40, B's run is sealed with B's root and misses A's pin. The
pass-through leaves no receipt for an expected placement, and "reject unknowns" refuses it. **Confirmed**, provided
both native paths become typed failures. D40 does not name `:707` or `:728`. R38 change 1 asked for exactly this.

**FC export.** The queued snapshot carries A, and D40 checks it before export, refuses captions too, and keeps direct
RGBA off. **Confirmed**, with the same proviso for the GPU-to-CPU fallback
(`plugins-filmcraft/crates/export/src/pipeline.rs:319`) and the transparent substitute (`gpu/src/lib.rs:674`).

**Result:** EC and FC confirmed with two unnamed native sites each. PC confirmed for ORA, Save and PSD as direct
sinks, and broken by Rasterize or Convert to Layers followed by any export. Separately, B runs for A when the cache
is absent.

## 5. Cost and simplicity

| Field | Who computes it | How often |
|---|---|---|
| domain | Kit | Constant per port |
| producer | Kit, from the installed package root | Once per install. Compared per lookup |
| implementation | Kit (engine), adapter (editor build), native (decoder, backend) | Per output if the backend varies per frame (FC `gpu/src/lib.rs:670`) |
| offer, demand, controls, state, program, clock, reads | Kit frames them. Adapter rebuilds from the snapshot | Per output sample or chunk |
| signal | Native | Per output |
| sources | Native content root | Per source change. No issuer exists (§2) |
| resources | Native, actual bytes | Per load. LUT and font are small. Models can be large |
| parents | Kit fold of parent D and output identity | Per output |
| composition | Adapter and native | Per output for native prefixes |
| messages | Kit, framed bytes | Per guest call |

**Bytes per output, UHD five-frame case (arith).** RGBA at 2 B/channel: plane 66,355,200 B, five inputs
331,776,000 B (316.40625 MiB), plus output 398,131,200 B. At 4 B/channel: 663,552,000 and 796,262,400 B. With
issued identities: 5 × 32 + 2,048 (D40's estimate) = 2,208 B. These match D40. What D40 leaves out:

- The identities must come from somewhere. If decoded planes are hashed to make them, the sliding window costs
  66,355,200 B per new frame. At 24 fps that is 1,592,524,800 B/s (1.4832 GiB/s) of hashing during playback (arith).
  EC already hashes the whole input buffer in its GPU chain key (`deferred.rs:227`), so this cost has precedent.
- If file content roots are used instead, one pass per file change costs its size. A 100 GiB camera original is
  107,374,182,400 B per pass (arith). FC's fingerprint reads 2,097,152 B (arith) and is not a content root.
- PC "verify the saved output independently" on load: a 16384² RGBA16 rendition is 2,147,483,648 B per verify
  (arith).

**Author burden.** No field makes an author write anything: rule 1 holds. The cost to authors is the closed
profile. No host calls in run and no dynamic plan means a plugin that needs either is live-only.

**Fields that could go without reopening any case in §1–§2.**

1. For a guest D, `offer`, `demand`, `controls`, `state` (authored bytes), `program`, `clock` and `reads` are all inside
   `messages`. D40 already uses "typed reference to that occurrence". A guest D of `domain`, `producer`, kit
   `implementation`, `messages`, `sources`, `resources` and `parents` (7 fields) loses nothing. Keep the 16 only for
   native prefixes, which have no messages.
2. Drop the **editor build** from guest D. The host's contribution to a guest result is already in `parents`
   (pixel identities), `domain` (ABI, profile revision) and `messages`. This removes the §3 update refusal and
   reopens none of S1–S8.
3. `composition` and `signal` overlap for native prefixes. Merging them is cosmetic. Keep both.

## 6. "Attest": what stops a producer attesting the request

Nothing in D40. "Check expected selection against actual emission before accepting identity" is a sentence, with no
type, constructor rule or test named except the FC nested-swap fixture. At the pins three sites already report
the request as the result:

- FC exact cache hit builds `Taken { pts: want_pts, .. }` from the request
  (`plugins-filmcraft/crates/codecs/src/gop.rs:992`). The nearest-earlier fallback is at `:1097`.
- FC VideoToolbox carries the submitted PTS as refcon and ignores the callback PTS
  (`plugins-filmcraft/crates/platform/src/videotoolbox.rs:316-320`, per `w5/R13d` "Receipt custody").
- EC fills a missing PTS with 0 (`plugins-effectcraft/crates/media/src/craft_source.rs:2512`). It returns a stand-in
  frame through the fallback at `:2056` with no row token.

Also the LUT and font readers: "actual bytes" from a cache that refreshes on a stamp is the cached bytes, not the
file's (§1 S2).

**Missing check, to add.** An `Emitted<T>` evidence type whose constructor is private to the producing crate and is
called only at the emission site: the decoder callback with a decoder-correlated access-unit token, the reader that
returns the content root of the bytes it actually read, and the face loader. D takes `Emitted` values only. The
kit compares `expected` against `emitted` and refuses on any difference, so a value built from a request cannot
reach D by type. Negative fixtures: inject an older row, a transparent substitute and a stale cached LUT. Each must
refuse.

## 7. Verdicts

| Section | Verdict | Exact change or what is missing |
|---|---|---|
| The rule | Accept | Add to item 3 "attested only through emission evidence (§6)" |
| One equality | Revise | Define issuance of content roots for mutable files: full content pass on first use and whenever (device, inode, size, mtime, ctime) moves, and always at final hand-off. State its cost. Name NaN canonicalisation |
| Suppliers and tuple | Revise | Two shapes: guest D (7 fields, §5) and native-prefix D (16). Editor build only in native D, per native operation. Define "device and driver class" and attest the backend per output |
| What must be reproducible | Accept | — |
| What stays outside D | Revise | Evaluation revision per placement, not per document. Allocator outside undo needs a mechanism (R19c change 1). Adopt "frame only declared context" (R2) |
| Which cache must change, PC | Revise | Add `source.rs:384` decoded-composite cache, `plugin_cmds.rs:167` pin-bound lookup, Rasterize `extra_cmds.rs:1085`, `unpack.rs:216`, Export As (R08b row 4). Make `sm.cache` readable only through a checked borrow |
| Which cache must change, EC | Revise | Add `plugin.rs:707` and `:728` as typed failures, slot lookup by pin, and the proxy in-place case |
| Which cache must change, FC | Revise | Add `gpu/src/lib.rs:670-674` substitution and same-path relink identity |
| Sibling readers and records | Accept | — |
| Same ID, no refresh | Revise | Claim holds for one-step sinks only. Add the Rasterize and Convert to Layers rows and the B-for-A refresh |
| Cost and hand-off | Revise | Add identity issuance cost (§5). Keep the D21 receipt graph decision |
| Falsifiers | Revise | Add: Rasterize after swap, same-size LUT on 2 s mtime, injected older row and transparent substitute, editor upgrade with an unchanged plugin must hit |
| Literal replacements | Revise | D20 and D22 text must name the emission evidence type and the content-root issuer |
| Ownership and release | Accept | — |

**Three changes required.**

1. **Checked access as the only access.** Make materialised results (`SmartObject.cache`, EC disk entries, FC
   segments) readable only through a kit-issued checked borrow, so Rasterize, Convert to Layers and every Export
   route cannot read them unchecked. Plugin lookup by exact pin at `plugin_cmds.rs:167` and the EC slot table. Make
   `plugin.rs:707`, `plugin.rs:728`, `pipeline.rs:319` and `gpu/src/lib.rs:674` typed failures. Fixture: same-id
   swap, then Rasterize and ORA, in both cache states, refuses.
2. **Emission evidence and a content-root issuer.** Add `Emitted<T>` as in §6, and the issuance rule for mutable
   files as in the "One equality" row. S4, S2-conditional, §2 items 1–3 and the attest question close together.
3. **Split the tuple and scope the revision.** Guest D drops the editor build and the fields already inside
   `messages`. Frame only declared context. Evaluation revision per placement. Test: an editor upgrade with the
   plugin unchanged hits; R2's trim hits.

**Owner question: export a saved rendition without the original build?** I agree: block it initially. Risk of
blocking: an artist whose plugin vendor disappears cannot deliver any document using it. They can still open, edit
around it and see the historical badge. The way out is an explicit "adopt as pixels" made while A is present and
authorized. Risk of allowing: the delivery cannot be re-made or checked, may sit under a licence or security
revocation that removed A, and invites silent B-for-A confusion. The decision is moot until change 1 lands. Today
Rasterize already gives an unlabelled saved-rendition export with no build at all. Any later exception after X6
should also require that A's removal reason was not a revocation.

## 8. Limits

I read D40 and R38 in full, R13d's receipt custody section, R19c's EC-2 and PC sections, and R08b §0 and §4. From
the committed chapters I read only the D04, D20, D21 and D22 section headings and the D20 §1 "exposed" sentences.
Claims about D33, D23 and D11 come through D40. Not read: D38, D13a, A8-1, R06b, R20 and R22 beyond R38's
citations of them. All file:line citations in §2, §4 and §6 were read at the pins, except VideoToolbox's callback
lines past `:320`, which rely on R13d. The `craft_pcraft_format` version gate behind PC `store.rs:324` was not read.
Nothing ran. Frequencies in §3 are estimates. All byte figures are arithmetic on printed inputs.
