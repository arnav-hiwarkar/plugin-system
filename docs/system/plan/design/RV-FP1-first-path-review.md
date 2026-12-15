# RV-FP1 · Revise with exact text

15 December 2026 · Independent paper review · 7 blocking and 5 non-blocking findings.
Candidate: FP1-first-working-path.md SHA-256 24418803ccf476f37a53f70bd8b57261cb467785638a346921b51738b8321515.
Pins: EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb. Paths below are repo-relative.
Observed source and recomputed arithmetic are identified below. All replacement gates and fixtures are proposed.
The integration lead owns the revision. Editor owners own their proof. Both leads own the schema amendment.
Paper vote only. No installed evidence or release credit.

## Required replacement text

**B1 — FP1:14–15, 25–31, 147–148, 154, 158. Replace the scope and prerequisite wording with:**

> A proves one fresh private Try on an existing eligible raster per editor. Use one bounded host-only
> CPU invocation and one preview recipient. Keep every other result consumer closed. Qualify that fence
> before running; the full native P0 sequence and EC G inventory still gate opening their supported routes.
> Use one fixed partition and no reusable Glow result cache. Guard any native upstream lookup actually used.
> B is independent design. C first permits one explicitly qualified in-session Apply, then permits durability
> and release at their own gates. Before Apply, compare eligibility at the native action boundary and serialize
> the compare with the swap, history and cache publication. Refuse an intervening history restore. Until
> carrier and writer proof, isolate EC/FC placements from save, autosave, copy and other recipients.
> PC compares post-mask alpha and verifies native scratch readback before preview or adoption. File reopen
> is a separate durability check. Expose the exact registered finish before use. Offer it only under the
> approved policy and generated recipe opt-in. Confirm the named finish once per placement before Apply
> for this walk, subject to owner decisions. Apply adds one undo step; Cancel or refusal adds none.

**B2 — FP1:112–113. Replace the E1/E2 seam and pass text with:**

> For A use a plain raster layer. Freeze its declared source rectangle and grid independently of
> native buffer padding, effect controls, ROI and ink. Bind the input at the Glow slot before padding.
> At unit scale put a bright impulse at the offset layer's edge in a larger comp; check a positive
> in-frame tap, clear first outside, and invariant crop under a padded backing buffer. Require a full
> declared parent or refuse. Qualify adjustment separately using comp-below, with an ROI-edge twin.
> At the Glow slot require approved unmanaged Bpc8 with linearize and blend off, effective Gamma 2.2
> and the registered sRGB D65 pair. A 2.2-to-2.4 change stales a queued result; fresh 2.4 refuses.
> A stored 2.3 with unchanged effective 2.2 may retain eligibility. Observe encoded associated EC255
> immediately on the next read; 0.4995 at its encoded finish becomes 127/255, below 0.499. Count one
> finish and zero legacy effect-quantizer or GPU-effect calls at this slot. Native compositing is separate.

**B3 — FP1:121–122. Replace the F1/F2 change and pass text with:**

> At both fetch branches require the full non-proxy CPU plane and its verified source, observed PTS and
> indexed occurrence before canonical area reduction and before Motion placement. Hold interpolation
> until each contributing decode is independently bound and checked. On a half checker test, observe
> the adapter's full-scale request, original plane dimensions and alternating canonical parent words,
> then .5 at half and no bloom; reject a provider returning an already reduced checker. Inject an
> equal-size wrong plane with the same PTS and different occurrence/producer; withhold it.
> Use exact associated float for admitted plain SDR 709. On a bound return check .5 before display and
> refuse wide/HDR before running. Hold partial effect masks for A. When admitted, a k=.5, unequal
> endpoint fixture must return source+.5(effect−source), not source+.25(effect−source).

**B4 — FP1:129 and 137. Replace P1's profile rule and FP1-G first row with:**

> Resolve built-in sRGB directly when an untagged RGB U8 document selects it; resolve embedded bytes
> when a tag is present. Bind source, resolved digest, format, finish recipe and ordinary revision.
> A present invalid/mismatched tag, broken working lookup or unqualified profile refuses by name.
> An external working profile cannot cause an implicit file open. Gray remains unsupported.
> With otherwise identical tagged/untagged sRGB twins, pause the original queued Apply after work,
> change only working RGB to Adobe RGB, and release. Tagged publishes its checked raster exactly once
> under the original Try. Untagged returns STALE with zero writes or history changes and a fresh Try
> names the unqualified profile. Repeat at preview handoff and at any enabled warm transfer.
> Change embedded digest with ordinary revision held fixed in a seam test; require STALE. On a fresh
> Try, malformed tag and bad working lookup must each refuse before pixel access.

**B5 — FP1:130–131 and 138. Replace the lock/adoption pass text and FP1-G second row with:**

> Compare all post-mask float alpha against input under transparency lock before any scratch store,
> without repair. Inject 0 → .001 at full coverage; refuse before store although both U8 codes would
> be zero. At full coverage also refuse quarter-alpha blue over locked hidden red (255,0,0,0).
> Test the pre-store guard in both Try and qualified Apply. Pause a separate valid queued Apply before
> the action hook and invalidate it; assert zero hook calls, writes, damage/cache changes, dirty or
> undo changes. A successful factory Background Apply changes the expected RGB, keeps every alpha
> code 255 and both locks, creates one undo step and, when saving qualifies, reopens with those same
> layer bytes, dimensions and locks. Reuse the native atomic file write for qualified saves.

**B6 — FP1:139–144. Replace the hidden-colour row and its deciding observation with:**

> Use an unlocked 161×161 clear RGB U8 raster with opaque unit white at (80,80), hidden red 200 at
> (100,80), strength 1 and no mask. Require positive pre-finish tail alpha 0x394dc64e and stored
> native RGBA (200,0,0,0) at (100,80); read both native layer words and canonical clear on scratch
> reload. Repeat through file reopen in the qualified durable route. Separately inject native alpha
> code 1 with an effect result of canonical clear at the finish and require native black. Refuse
> nonblack associated input at alpha zero before an identity or mask shortcut.

**B7 — FP1:45, 59–66, 199–200 and A15 SURFACE Glow carry text. Countersign and use:**

> The first Glow uses one Inputs derive and saves dimensionless strength [0,1], default 1. Sigma is
> fixed at 24 stored px in the recipe. Crop Halo at the frozen frame, fill exterior clear, use the
> full denominator and preserve hidden native words after validation. Zero strength is exact identity.
> Positive strength scales light only; Halo coverage follows the same positive-strength rule.
> Keep saved-sigma Glow as a second rung in D28 with its own schema. Never reinterpret either saved
> value as the other. Keep the closed recipe and no silent fallback; carry other signed duties in their phases.

## Blocking findings

| ID | Evidence and observation that decides it |
|---|---|
| B1 | FP1:14–15, 81–90, 131, 153–160 mix disposable preview, actual Apply and durable release. A15:20,54–56,60,69,73,75 and V08:15–22 permit phase slicing while preserving holds. Invalidate a queued Apply with undo/redo to the same pixels; require no edit. Independently attempt every disabled trial exit; require no handoff. |
| B2 | E1 **partly**: EC crates/render/src/pipeline.rs:795–806 is rebase, :1464–1505 and :1646–1670 build the input; crates/render/src/layers.rs:780–792 can use an ROI. E2 **correct**: crates/project/src/settings.rs:235–269, crates/render/src/color.rs:46–64, crates/render/src/pipeline.rs:948–967 and crates/raster/src/lib.rs:45–53 establish effective gamma and native quantization. The offset impulse finds a wrong extent; tracing catches an idempotent second finish that pixel equality misses. Detach and compare clean native stack words/offsets and dispatch. |
| B3 | F1 **partly**: FC crates/render/src/lib.rs:615–681 and :714–778 expose early return, scaled fetch and interpolation fallback; crates/frame/src/lib.rs:128–137 exposes informational PTS. A box-reduced input already at .5 passes FP1's checker. F2 **correct**: crates/color/src/spaces.rs:415–424, crates/render/src/image.rs:1 and crates/render/src/mask.rs:189–201; a double mix passes a full mask. Restore and compare native scaled requests, fast path and masked paint. |
| B4 | P1 **correct fallback diagnosis**: PC crates/engine-core/src/cmd/color_cmds.rs:442–453,508–523,976–989,2052–2058 and crates/engine-core/src/cmd/adjust_cmds/replace_color_range.rs:111–116. V07:14–16. Observe original tagged queued success, stale untagged refusal and absent file open. Remove Glow sibling and verify native session working-profile behavior on a kit-free edit. |
| B5 | P2 **correct as legacy contrast**: PC crates/plugins/src/apply.rs:12–16,194–217,224–236, crates/doc/src/lib.rs:1200–1211, crates/engine-core/src/cmd/extra_cmds.rs:109–114,141–144. P3 **partly**: crates/engine-core/src/session/execute.rs:334–340 precedes :371–374 and :409–433; crates/engine-core/src/cmd/file_cmds/save.rs:315–326 uses crates/engine-core/src/cmd/file_cmds/paths.rs:41–46. A post-quantization compare passes .001; a repair preserves code 255; an unchanged raster can reopen at the same size. Observe exact refusal and expected RGB/history on success. Drop scratch on Cancel; Undo/original rolls back a bake. |
| B6 | FP1:139 and A15:85,88,99. The specified raw read discriminates a black-zero host; add a positive pre-finish check to also reject no-op. Binary32 expf, left fold −72…72 gives D=60.00752258300781; rounded x20 times y0 gives .00019624197739176452; scaled alpha ≈.05004 code. Glow cannot reach code 1→0; use the independent finish arm. |
| B7 | FP1:44–66 counts 13 nonblank lines, four authored under the nine-line scaffold. A15:97, V08:11,65–72 expose both the strength/sigma and Params/Inputs conflicts. Accept the provisional strength decision with one Inputs derive and separate schemas. Observe identical positive Halo alpha at strengths .5 and 1, halved light at .5, and exact source at zero. |

## Non-blocking findings

| ID | Evidence and observation |
|---|---|
| N1 | **E3 partly**: EC crates/engine/src/cmd/effect.rs:11–32 lists; :273–300 creates groups and :932–945 duplicates with new UIDs. Use those locators and crates/engine/src/history.rs:4–12. Duplicate two digests sharing ID/version; change one value and inspect exact pins after undo/redo/reopen. Disabling inserts contains affected files, and the original restores native behavior. |
| N2 | **E4 correct**: EC crates/export/src/encode.rs:424–425 → crates/export/src/pipeline.rs:1006–1024 → crates/export/src/out.rs:26. Seed old bytes and observe them even after staged open and partial writes, then one complete movie at commit. Holding the writer contains kit work; a separate clean native regression must preserve skip/overflow and check bytes. |
| N3 | **F3 correct**: FC crates/project/src/effect.rs:1–5,30–39,130–145 and crates/render/src/lib.rs:673, with crates/project/src/track.rs:234–236 also relevant. Exercise old sibling edit/save and compare pin/value; missing build must fail even on plain fast paths. Clean native originals recover today's behavior; preserve affected carriers inert. |
| N4 | FP1:38–40,195–220 and A15:30,34,58,87,97. Under FP1's inherited rubric steps 1–5 are 19 concepts, 17 bundling port and extent (3 setup + 11 edit/preview + 2 test + 1 enable + 2 package). Replace the count sentence with those numbers and retain broad 20/18 only as a comparator. Drop the unrelated “Linear invert” lesson label. Ask a fresh author to perform only steps 1–5. |
| N5 | FP1:197's swapped-hash warning is historical. Current V08:5–7 and both copies give M1 0add235ab0e9fe4d and M2 189b630a14733a8a. The ballot files differ at line 10 by link names only. Label the older reversal historical and retain the verified digests. |

All six safeguards survive. Remove reusable result storage, its warm-result path, variable partition/worker
machinery in the first trial, sample setup and filter/smart choice from the lesson, and release-wide writers
and reopen from the private-picture gate. Bound full input and tap work even with one worker; informational
sweep counts alone do not implement admission. Milestones M1–M4 carry the full row and mutation audit.
