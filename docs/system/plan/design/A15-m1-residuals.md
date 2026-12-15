# A15 · M1 · Review text and closing amendments

Astra · 15 December 2026 · Design only · Opus countersignature pending.
EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f · PhotoCraft f488dbacd4bb.
V04–V06 govern. First release means one raster input evaluated once per request and delivered fresh.
No build, installed test, coverage promotion, chapter acceptance or owner authorization is implied.


Paths below are relative to plugins-home/docs/system/plan/design/packets. Line numbers include integrator notes.
All 59 assigned original SHA-256 prefixes match the index and the normalized bodies match the annotated working tree.
See hashes.txt for the original prefixes and full annotated hashes. FC and RASTER have only PK and RV.
The other 15 have r2 and RV2. No absent round was inferred. The original vote rows are quoted for comparison.
Review quotations retain their original numbering. The keyed replacement sentences below each set supersede them.
See sources.md for observed lines at the pins. Counterexamples and test outcomes are predictions.
The source samples ground each thread, not every implementation path. Remaining release checks stay open.

## VAL

VAL/PK-VAL-r2.md L355–367

```text
| Decision | Proposed | Alternative | Installed editor check owed |
|---|---|---|---|
| Timed media | Require observed PTS and row | Permit independent untimed witness | Reorder duplicates and remove callback time |
| History | Authorized in-session V only | Missing-build historical viewer | Revoke during scrub and capture |
| Models | Exact package and immutable model lease | First-load path verification | Swap same-name pack during inference |
| Adoption | Atomic checked native swap | Detach at file creation | Revoke before direct Keep and warm or cold Rasterize |
| Output | Private branded use plus guarded commit | Borrow at enqueue | Revoke during CLI .await before rename and before worker reply |
| Reserved handles and OPFS | Refuse affected work before reservation or dispatch | Stage then copy | Proxy sentinel and revoke on /opfs/x |
| GPU and audio | CI confines readback to output crate. Atomic epoch at fill, one buffer excluded | Disable display and mute affected audio | Revoke during fill, check next buffer and capture during hold |
| Reuse | Process-local exact execution | Portable and upgrade equivalence | Compare restart cost and inject mislabeled executable |
| Source | Signal-driven acquisition and background full checks, provisional live view | Rehash on every edit | Equal-stamp rewrite and growing-file export |
| Recovery | Save editable data without affected previews | Persist quarantined renditions | Crash restore and older reader behavior |
| Rollout | Split all H bundles | Land together as hardening | Run each no-plugin pair and check target, history and display |
```

VAL/RV2-PK-VAL.md L45–59

```text
| Opening (X:23–33) | accept | none |
| Which results qualify (X:35–54) | accept | none |
| Enforce at the exit (X:56–155) | revise | (a) S1 row: P gate at host.rs:182–202; queue WorkId plus leased bytes at :377, reissue per item before `host.files().write`; drop the separate hook guard. (b) X:87: "read the epoch with acquire before the final check and tag with it; never re-read at enqueue". (c) FC25 and X:320: name proxies.rs:883 beside :761 |
| Issue evidence (X:157–231) | accept | nit: state a cadence or I/O budget for the background full pass (X:215–216) |
| Native behavior (X:233–264) | accept | none |
| Paper replay (X:266–328) | revise | add rows B9 (web flush, expect F), B10 (producer held between check and enqueue, expect gap), ingest variant in B1 |
| RV-PK-VAL disposition (X:330–342) | accept with the ingest note | none beyond (c) |
| Vote sheet (X:344–358) | revise | Output row: add "revoke before web flush"; FC9/Output: name the CLI authority source (store generation under the store's file lock at rename, else affected CLI output disabled) |

## Residuals

1. Web hand-off gate on the wrong line (B9): host.rs:182–202. Owner: FilmCraft output owner; first release.
2. Audio epoch tag point unstated (B10). Owner: audio owner; first release. One sentence.
3. Ingest reservation caller unnamed (B12, M1-a). Owner: FilmCraft output owner. Text edit.
4. CLI revoke fixture tests an unused in-process hook (B11). Owner: PK-VAL author. Text edit.
```

**Observed at the pins**

- VAL · filmcraft 9a5b06ca4b9f apps/filmcraft-web/src/host.rs 
- VAL · filmcraft 9a5b06ca4b9f crates/engine/src/proxies.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V04.12+V06 | decided | Require observed PTS and the indexed occurrence for timed images. Clear affected views on failure or lost eligibility. Offer no history viewer. Check each use through final delivery, with reuse confined to the producing build and process. | D40,D47 |
| B9–12 | proposed | Bind each queued item to its original work and leased bytes. If web ever opens, recheck each item in Saves::flush immediately through host.files().write, never reread a path as proof. Revoke before flush must deliver nothing. Refuse affected CLI output and both proxy and ingest reservations before dispatch. | D40,D47,D48 |
| B10 | proposed | Read the stream epoch with acquire before final validation, tag the block with that value and compare at fill. Never refresh it at enqueue. Pause after validation, revoke and expect a gap after at most the in-flight buffer. | D40,D32 |
| Source | proposed | Use immutable captures and reacquire on change. For active live bindings schedule one coalesced full background pass per generation at a time, repeating after completion even on equal hints. Budget at most one active background traversal per source. Keep live display provisional and reacquire on each export. Confine readback to the output module, save editable recovery without affected previews and stage each hardening patch separately. | D40,D47 |
| Models | proposed | For later model use require the exact package, explicit grant, immutable whole-pack digest and qualified backend. Missing dependencies clear the view. Only a new undoable bypass may proceed. | D48 |

## STORE

STORE/PK-STORE-r2.md L333–341

```text
| Decision | Choose | Alternative | Installed editor check still owed |
|---|---|---|---|
| Storage | Native lanes, small stub and one Root | Parallel authored store | Missing pin, raw round trip, old reader refusal |
| Continuity | Journaled exclusive continuation | Fork on every open | Crash around switch, aliases, signed H1 reopen |
| Binding | Consumer-relative local target, fixed external capture | Reject repeated definitions | Distinct nested mattes on warm reads |
| Proof | Keep changed-owner seals historical | Refuse all Result-bearing forks | FC-1 sole page and fresh owner proof |
| Freshness | Scoped Change with serialized adoption and strict Result join | Whole-job veto on any edit | Independent B, revoke barrier and child failure |
| Transfer | Equal-clock authored subset only | Defer all timed copy | Last-target divergence, masks and positive control |
| PSD | Durable verified pair on qualified carrier | Pixel-only UI with no origin promise | Transparent RGB, composite, issuer swap and interrupted restart |
```

STORE/PK-STORE-r2.md L302–325

```text
| Row 17 | Open | B9 correction 7 lacks underlying claim |
| Remaining sample | Proposal retain | Rows 14, 16, 26 and 28 remain open |
| Gate split, row 22 | Proposal amend | G1 refusals, G2 records, G3 protected inputs |
| Installed evidence | Open | No measurements or qualified carriers |

## Exact residuals and owners

- Kit and format owners, G1. Freeze frame grammar, bounds, D08/D34 epoch and floor alignment.
  Resolve B9 correction 7 independently of sample row 7. See cur/D19-placement-record-r4.md:230–233.
  Keep new protected carriers fenced from old readers. No legacy composite or preview for protected work.
  Keep unsupported templates, interchange, collection and editable exports closed before writing.
- Editor owners, G1. Prove carrier identity, exclusive conditional replacement, crash-safe floor reservation
  and recovery reconciliation per filesystem. Without those, only disjoint forks or read-only access.
  Exercise every landing in cur/D19-placement-record-r4.md:157–182, including replay and nested refresh.
  Require zero invalid guest calls or cache accesses (count). Measure scans, elapsed time and peak memory.
  Reject uncovered writers. Validate native rounding, reversal and masks before offering those routes.
- Result owners, G2. Verify historical retention and re-ownership. R19d's positive FC-1 remains conditional.
  A valid old owner signature cannot prove a new owner. Keep required computed transfers unavailable pending
  schema, support and fresh proof tests. Recheck grants on restore. Never roll back issuer trust with history.
- Delivery owners, F7 and G3. Prove receipt trust, independent decode and D20 replay per dependency.
  Require G2 for Result inputs and G3 for protected footage. Test damaged declared full versus undeclared full
  and warm stale inputs per cur/D19-placement-record-r4.md:218–228. No positive delivery credit yet.
  These are proposals. No chapter, migration, editor performance or installed behavior is verified.

```

STORE/RV2-PK-STORE.md L55–75

```text
| Decision for both leads, X:31–45 | Accept | None |
| Continuity, X:47–97 | Accept | None. RV change 1 is answered with fixtures X:94–97, :264–265 |
| Checked content and freshness, X:99–142 | Accept | None for direction and arithmetic |
| RV change 2 and seams, X:144–164 | Revise | X:162: replace "validate again before :343 encode and :345 private cache insertion" with "validate before :343; redirect the :345 `cache_put` into the draft and install it at adoption". X:163: move the child gate ahead of `edit_with` (before execute.rs:336). X:159: ":63" → ":61" |
| Transfer and delivery, X:166–226 | Accept with one wording edit | After X:178 state whether keys in source media handles are qualified (offset rule) or a named refusal |
| Proposed replay outcomes, X:229–273 | Accept | Add M4-A and M4-B as rows to the PC child fixture X:267 |
| Grouped dispositions, X:275–296 | Accept | None; counts reconcile |
| Residuals and owners, X:298–320 | Revise | X:317: "2 closed, 1 closed in words only (PC seams)" until the X:162–163 edit lands |
| Vote sheet, X:322–332 | Accept | PSD row: the leads should note that the packet rule "prefer removing a feature to adding a mechanism" favours the alternative (pixel-only, no signing key); X's choice adds host signing and issuer trust |

## Residuals

1. PC seam placement for RV change 2 (owner PC editor, G1): the two edits above. Text-only; no new mechanism.
2. FC handle-key scope (owner FC editor, G1): one sentence.
3. PSD origin choice is a lead decision with a simplicity cost on X's side. Not a defect.
4. Unchanged from RV-PK-STORE: no installed writer, fault injection, signed Result reopen, decoder round trip or
   measurement. All release gates stay closed; storage vote only.

Observed: pin source lines quoted above. Inferred: the cache and history leaks follow from that code under X's
seam list. Proposed: the edits. Nothing was executed.

```

**Observed at the pins**

- STORE · photocraft f488dbacd4bb crates/engine-core/src/cmd/smart_cmds/placing.rs 
- STORE · effectcraft 212e73e0a0af crates/engine/src/session/edit.rs 
- STORE · photocraft f488dbacd4bb crates/engine-core/src/session/execute.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V06 | decided | Keep authored lanes, the small placement stub and one Root. Adopt checked changes atomically. Exclusive continuation, historical seals and strict Result joins apply only when durable Results enter. | D19,D20 |
| G1 | proposed | Check the child before edit_with records anything at execute.rs:336. Validate before encoding at placing.rs:343 and stage :345 cache_put with history until adoption. On failed parent adoption expect neither shared cache entry nor history change. Check EC before edit.rs:61. Record two prior closures and one partial until applied. | D19,D08 |
| Transfer | proposed | Resolve local targets relative to their consumer and external ones from fixed captures. Transfer only equal-clock authored data and refuse source-handle keys by name before mutation. | D19,D07 |
| PSD | owner | Choose refusal or a pixel bake with a plain origin note and no managed credit on reopen. Hold affected PSD export pending choice. Omit signatures. | D19,D08 |
| Evidence | proposed | Freeze grammar, bounds and epoch before G1. Permit only disjoint forks or read-only use without proven identity, exclusive replacement and crash recovery. Keep B9 correction 7 unattributed until the missing claim is supplied, separate from sample 7. Leave rows 14, 16, 26 and 28 open. Require G2 reownership and G3 protected-input evidence later. | D19,D20 |

## SOUND

SOUND/PK-SOUND-r2.md L319–331

```text
| Decision | Choose | Alternative | Installed editor must settle |
|---|---|---|---|
| Launch | Final stereo graph, 7 estimated patches | Native typed Change, 3 estimated patches | Does layer-only EQ suffice on mixed dialogue, and can both final paths qualify? |
| Controls | Host bounds and stereo refusal | Layout-aware processing | Stability and output levels at limits |
| Inert setting | Label dry and refuse export | Stop Program | Audible transition and label timing |
| Reset | Span start minus fixed H | Sequence-start history | Seek cost and audible truncation |
| Parity | Same seal, anchor and span | Continuous suffix equality | Independent pre-delivery words at every writer |
| Routing | Active placement only | Global rate change | Native byte identity without placement |
| Export | Native scheduling | Exclusive after Stop | Host overlap contention and cancellation |
| Live host | Qualify 48 kHz/128 first, mute on revoke | Omit Live | Physical onset, settling and final claim races |
| Audition | Defer | Admit bounded offline | Cold capacity, legal cuts and retirement |
| Live guests | Defer | Prepared blocks | Signed runner deadlines and fault handling |
| Sync and taps | Hold separately | Infer from matching renders | Delay, bypass and mapped stem parity after D24 |
```

SOUND/RV2-PK-SOUND.md L25–35

```text
1. **X's case against the native route in EffectCraft is overstated (observed).** X:66–67 says EC has no final slot
   and a layer EQ misses the second speaker. A precomp layer carries the inner comp's full mix and its layer effects
   run on it (plugins-effectcraft/crates/render/src/audio.rs:252–259, :293–313). Native EQ covers every speaker
   when the output comp has one audible precomp layer; refuse otherwise (B9).
2. **FC already refuses a full master (observed).** plugins-filmcraft/crates/engine/src/mixer.rs:865–866. N2 shrinks.
   Route the Change through that command; the render path silently drops slot 6+ (render/src/mixer.rs:392).
3. **X:130–131 conflicts with EC pre-roll (observed source, inferred effect).** EC re-renders up to 30 s of
   pre-roll on every call (render/src/audio.rs:43, :300–313); a 1 s delay at feedback 0.5 needs 10 s (arithmetic).
   Forbidding it changes upstream sound; allowing it breaks "the only reset anchor" wording (B10).
4. **Native covers FC 5.1 where the graph refuses (observed).** Master DSP is built at strip width
   (render/src/mixer.rs:567–569) (B12).
```

SOUND/RV2-PK-SOUND.md L45–61

```text
| M1 narrowing, limits, permissions | Accept | Say keys suffice for automation bounds with host dB interpolation (B11) |
| M1 launch choice (X:61–77) | Revise | Replace X:66–67 with "EC native = the single audible precomp layer, else refuse"; N2 reuses mixer.addInsert; note native keeps 5.1 |
| M2 observed paths and routing gate | Accept | — |
| M2 reset and comparison | Revise | X:130–131: forbid only state carried between calls; keep each editor's stateless per-call pre-roll; add EC delay to the X:171 fixture |
| M2 device owners, fixture table | Accept | — |
| M3 deferrals | Accept | — |
| M4 qualification arithmetic | Accept | — |
| Review replay | Accept | — |
| Vote sheet | Revise | Launch row: native 3 (2 M, 1 S/M) with layout refusal and 5.1 support, versus graph 7 (3 M, 4 L) with stereo-only |

## Residuals for the leads

- Launch route is a genuine choice, now tilted further to native: fewer, smaller patches, no audio-path change,
  5.1 works; cost is a layout refusal in EC and no shared final-pair guarantee across editors.
- If graph is chosen, X:130–131 must be reworded first (finding 3).

ready for vote, after the one-line X:130–131 rewording and the X:66–67 premise correction; the launch row is the
```

**Observed at the pins**

- SOUND · effectcraft 212e73e0a0af crates/render/src/audio.rs 
- SOUND · filmcraft 9a5b06ca4b9f crates/engine/src/mixer.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V06 | decided | Defer sound beyond P6. Qualify one host stereo master gain first, then EQ only after independent state and seek evidence. Withhold live guest audio, audition, sync and taps. | D32,D11 |
| B9–12 | proposed | For later EQ prefer native processing. EC covers the full mix only with one audible precomp layer, otherwise refuse. FC uses mixer.addInsert and refuses slot six. Native 5.1 is evidence only. Compare three estimated native patches with seven graph patches. | D32 |
| Reset | proposed | Route only active stereo placements under host bounds. Check dB interpolation at keys. Anchor each independent span at its start minus three seconds, never reset at a writer cut. Forbid state carried between independent renders, retain native per-call pre-roll and compare identical seals, spans and anchors with a one-second half-feedback delay over ten seconds. Use native scheduling, label invalid settings dry and refuse export. Mute on revoke. Qualify live host playback separately at 48 kHz and 128 frames. | D32 |

## FIRST

FIRST/PK-FIRST-r2.md L467–478

```text
| Decision | Choose | Alternative | Only an installed editor can settle |
|---|---|---|---|
| Default return | Visible AM1 integer finish, unchanged native words bypass, registered rounded changed float returns | Exact-only admission, with 151 of 214 exact-only refusals in the label proxy | Actual reload, clipping, signed zero, hidden paint and Undo |
| PhotoCraft colour source | Session document profile with exact registered pair, digest and revision check at Apply | Fixed sRGB assignment for untagged RGB | Adobe RGB refusal, stale after working-space change, tagged control |
| PhotoCraft first target | Background raster Apply under alpha equality; sample only by explicit Try when no raster exists | Refuse every locked target and stage a sample | One Apply on Background, unchanged stored alpha and layer count, correctly visible halo on contrast |
| EffectCraft finish | Registered integer finish replaces legacy quantize on the qualified route | Retain a second native quantize pass | Byte equality on changed levels and preservation on unchanged paths |
| FilmCraft half preview | Full canonical CPU source and charged area reduction | Qualify native reduced decode as a separate producer | Actual edge picture and producer costs at half/full demand |
| Signal and graph | AM1 Image, Halo with saved crop, clear border and exact graph/finish pins | Substitute native operations | Equal graph results at equal demand, reload from pinned revision, withdrawn revision refusal |
| Authoring templates | One Snapshot findings/proposal shape, plus Job and Session templates | Separate snapshot templates for findings and edits | Stale marks discarded, guarded proposals adopt once, cancellation and native Undo |
| Inspect | Four-line verdict and repair, expandable Binding details | Eight-line initial view | A fresh author reads the real profile, route and budget and completes the repair |
| Invert lesson | Label linear invert and show native difference | Label only “Invert” | Fresh author correctly predicts the 8-bit result |
| Readiness | Vote on the design, keep qualification and release on installed proof | Credit preview or proposal counts as delivery | Real output in each default editor and downstream sink, including negative fixtures |
```

FIRST/PK-FIRST-r2.md L446–446

```text
Count: 11 closed at design level, 2 open for installed or release evidence, 0 words-only.
```

Later supplement · PK-CHAIN-GLOW and V07 appeared during checking. Treat these as proposals only.

FIRST/PK-CHAIN-GLOW.md L30–45

```text
|---|---|---|
| 1 | **Block.** D04:471 and M2b:5–9 bind working space unconditionally, so a tagged sRGB preview goes stale when unrelated working RGB changes. FIRST:109–113,129,443 accepts that control. Color Settings at PC color_cmds.rs:2052–2058 persists session settings without a document revision. A revision-only check would miss the untagged case. RV2 W2. | Kit/PC before freeze, D04 and M2b replace comparator; FIRST use the same text: “Resolve the profile consumed by this target and bind its content digest, source (embedded or working), pixel format and registered recipe. Re-resolve that binding at each guard. A changed or invalid binding is stale. An embedded-profile binding does not consume the session working RGB. Keep ordinary target and revision guards.” Drop the separate document-profile revision requirement unless a specific native witness needs it. |
| 2 | **Block.** FIRST states the digest comparison at Apply/adoption and general downstream guards; D04 §2 H2/§4.3 and M2b explicitly require every transfer. A hit before a Color Settings change followed by successful adoption after it defeats lookup-only checking. No revision change is needed. | Kit/runtime and PC before freeze, FIRST add and D04/M2b cross-reference: “Recheck the live binding at lookup, before work and reusable insertion, and immediately at each preview, conversion and writer transfer. Compare and claim atomically at final adoption, including queued Apply and warm hits. Mark old preview and confirmation stale and require a fresh Try.” |
| 3 | **Block.** D04/M2b say to use session document_profile and refuse unknown/invalid profiles, but only FIRST:103–108 rules out working resolver fallback explicitly. The pinned session method can silently use working RGB for malformed tags and fallback sRGB for a failed working profile (PC color_cmds.rs:442–453,508–523,976–989). The free helper always uses mode fallback for untagged RGB. | PC before freeze, D04/M2b clarify and FIRST share: “Use the session’s profile selection rules with strict resolution: validate the embedded tag when present, otherwise resolve the configured working RGB without fallback. Refuse an unparseable, mismatched, missing or unregistered profile or an unregistered input/return pair.” |
| 4 | **Block.** D04:471 and M2b:10 name stored alpha only; FIRST:114–117 requires post-mask and stored equality. M2b:37 wants the stronger refusal but does not specify the sub-code case. For U8 alpha 0 → .001, .001×255=.255 rounds to code 0. Native extra_cmds.rs:141–143 replaces alpha instead of refusing. | PC before freeze, D04/M2b replace lock rule: “Under transparency lock, require every post-mask alpha to equal original alpha before serialization and every reloaded native alpha word to equal the original. Any difference rejects the whole Apply. Keep raster identity, position, extent, layer count and locks. A pixels or full lock blocks.” |
| 5 | **Block.** D04:498,662 keeps PC hidden red 200 when alpha was and remains stored zero. FIRST:82–88 keeps native ties but blackens changed pixels whose output alpha stores at zero. M2b’s opaque walk cannot decide. At 20 px axial distance from one white impulse with σ 24 the proposed float blur produces alpha about .00019624 (arithmetic), about .05004 of an 8-bit code. The canonical pixel changes and stored alpha stays zero. | Kit/PC before freeze, FIRST:88 replace and M2b reference F9: “Copy unchanged native words. For admitted PhotoCraft straight output, preserve original hidden RGB when both original and finished stored alpha are zero. Other changed pixels finishing at zero alpha store black.” Apply the lock guard first; use an unlocked raster for F9's hidden-paint arm. |
| 6 | **Revise.** D04/M2b use absence of any raster target as the sample condition; FIRST:69–76,118–119 adds the explicit artist action, repair for ineligible raster and atomic adoption. A regular Try on a missing target should not silently stage content. | Kit/editor owners before guide, D04/M2b add: “Stage a sample privately only on explicit Try Glow with sample and only where there is no raster target. Repair an existing ineligible target. Adopt the sample and effect together on explicit Apply in one native Undo.” |
| 7 | **Revise.** D04:463 caps eight lines and prints five, FIRST:142 caps four with a detail control, M2b has isolated screens and no factory block. D04 places EC gamma and PC profile/finish and charge directly in its example; FIRST omits EC gamma from the visible row and uses generic PC action text. Both omit the position lock in their PC short text. The 640×480 rectangles are fixture values, not factory document defaults (PC file_menu.rs:13–30; FC sequence.rs:40–56). | Kit guide before PK-GUIDE, unify: “Use at most four lines for verdict, action, target/crop and material binding or repair. Binding details shows actual profile provenance, recipe and revision, position and alpha locks where relevant, source extent, crop, grid, clamps, preview producer, costs and grants. Print 640×480 only on that fixture.” PC line 4: “Untagged RGB uses working sRGB D65. The PC255 finish clips and rounds RGB and preserves locked alpha.” Tagged sRGB line 4 (W3): “Embedded sRGB profile. RGB clips and alpha stays unchanged.” |
| 8 | **Revise.** D04 generically defines STALE. M2b and FIRST have working-RGB-specific literals but no literal for changed/invalid embedded tag. FIRST's obsolete BLOCKED display also needs W1 and W3 diagnostics. The configured Adobe profile has differing names in the reports; the pinned UI uses “Adobe RGB (1998) compatible” in PC crates/ui-egui/src/prefs/prefs_ui/fields.rs:382. | PC/kit before guide, use runtime reason and actual display name. “STALE — The Glow binding changed. Choose Try Glow again.” State the deciding profile fact in details. “BLOCKED — Glow cannot read the embedded RGB profile.” “BLOCKED — No Glow return is registered for this sRGB ICC file.” “When a shown BLOCKED answer’s inputs change, mark it stale and resolve again only on a fresh Try.” |
| 9 | **False at pin.** FIRST:197 implies Convert to Profile creates a copy. PC color_cmds.rs:1834–1876 edits the active document. M2b uses a generic supported-profile repair; D04 has no literal. | PC guide replace FIRST:197: “To keep the original, duplicate the document first. Convert the duplicate to a supported profile, then choose Try Glow again.” Glow has no conversion or document-copy authority. |
| 10 | **Revise.** M2b walks a conditional test-only Adobe RGB positive; FIRST permits only the proposed built-in sRGB U8 route at this cut and requires the reverse sRGB → unsupported Adobe RGB stale check. D04's registered-pair rule leaves registry scope implicit. M2b's “rounded 8-bit finish” omits visible clipping. | PC + kit before guide: “The initial U8 offer is the qualified built-in sRGB PC255 clipped/rounded pair. Adobe RGB (1998) compatible is blocked unless its exact input and return pair is explicitly qualified. A separate test registry may exercise the qualified Adobe RGB → sRGB stale direction.” Call PC255 a registered clipped, rounded finish, distinct from the Exact offer in FIRST:40. |
| 11 | **Revise.** FIRST:91–96,151–164 supports explicit EC interpretation but omits the visible 2.2/2.4 and gamma-specific stale cases of D04:472/M2b:14–17. Native settings.rs:235–269 shows 2.2/2.4 only selects particular curves and defaults to unmanaged Bpc8, 2.2. | EC/kit, P1 F4, FIRST add: “Show Working Gamma 2.2 next to the explicit sRGB D65 and EC255 offer for this unmanaged stage. At 2.4, refuse unless a matching interpretation and finish are registered. A gamma change stales an unmanaged binding before its next transfer.” |
| 12 | **Revise.** FC default direct and wide/HDR agree in substance. M2b glosses rounding in the clause and leaves full-source in the evidence note. FIRST and D04 identify proper preview production and the expanded ledger; D04 spells out the 2020 route in the display. Pinned FC render/src/lib.rs:615–617,648–652 can fetch reduced source instead. | FC/kit, P2 X14, link common clause: “The sequence supplies the binding independently of PhotoCraft. The qualified SDR 709 route returns direct Exact float. Wide or HDR uses the registered 2020 entry and rounded return. Half starts from the full canonical parent, area-reduces before Bright and charges the actual parent and reduction.” |
| 13 | **Revise.** D04 lists inferred 7/8 full/half CPU sweeps EC/PC, 5/6 direct FC, 0 guest copies and no extra grants. FIRST moves comparable counts into details and gives FC decoded byte arithmetic; M2b just promises cost. None may present these as measured cost or an implicit host file grant. | Kit/hosts before guide: “Print actual profile resolution, conversion, store/reload, copies, peak bytes, full-source work and grants. Count 7/8 EC/PC and 5/6 direct FC only for the stated fused CPU examples. Glow uses no guest copy or additional grant on that route. Enable and the artist’s scoped Apply still authorize their respective actions.” |
| 14 | **Revise.** FIRST:293–319 shows one edited file and no colour word/grant, but leaves metadata implicit (W4). D04:512 counts 18 concepts, FIRST:350 counts 19 with output validity called out. M2b specifies no extra author concept. | Kit before guide: “The scaffold takes the owned package ID and generates Craft.toml with identity and metadata, with no colour key and no extra grant. Edit src/lib.rs only. Count 19 concepts at the granularity that includes output validity, or 18 with that concept folded into the template.” |
| 15 | **Revise.** FIRST lists four installed actions with a first binding confirmation folded into Apply and then names repair/sample branches. D04:502 recommends confirmation once per document per named finish/binding pending owner choice; M2b shows re-confirmation after a changed binding. They do not settle later identical placement behavior. | Both leads before guide: “For this first walk, acceptance of the named interpretation and finish is part of Apply. A changed binding needs a fresh Try and confirmation. Repeated confirmation on an identical binding remains an owner decision.” Count brush prep, tool choice, repairs and real consent when present. |
```

FIRST/RV2-PK-FIRST.md L45–58

```text
| Signal and return | accept | — |
| PhotoCraft profile and locked Background | accept, words | W2: state the digest rule alone ("same profile digest and source at Apply"); drop "change invalidates" event wording |
| Selected placement inspect | revise, words | W1: profile change marks a shown BLOCKED stale too; W3: tagged PC CONFIRM line 4 literal ("Embedded sRGB profile. RGB clips and alpha stays unchanged."); literal BLOCKED for unparsable tag; (d) differing-sRGB-file wording |
| Authoring ladder | accept | — |
| Scaffold and linear invert | accept, words | W4: print generated Craft.toml or state it has no colour key and how `new` takes the owned ID |
| Mistakes and release tests | accept | — |
| Disposition and replays | accept | — |
| Vote sheet | accept | — |

## Residuals (all words, owner and phase)

- W1, W3, (d) text, unparsable-tag text: PhotoCraft adapter with kit lead, before PK-GUIDE.
- W2: PhotoCraft adapter, first freeze.
- W4: kit lead, before PK-GUIDE.
```

**Observed at the pins**

- FIRST · photocraft f488dbacd4bb crates/engine-core/src/cmd/color_cmds.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V05–06 | decided | Ship one raster template. Start PhotoCraft on RGB U8 raster Apply, with host confirmation. The host offers rounding. Exact never downgrades. Other depths and families qualify separately. | D28,D08 |
| W1–3 | proposed | At every transfer including Apply require the same resolved profile digest and source alongside the original revision. A mismatch marks even a shown BLOCKED panel stale and requires Try again. Changing working RGB alone leaves a matching embedded profile valid. | D28,D08 |
| W3 | proposed | Print “Embedded sRGB profile. RGB clips and alpha stays unchanged.” For a changed binding print “STALE — The Glow binding changed. Choose Try Glow again.” For an unreadable tag print “BLOCKED — Glow cannot read the embedded RGB profile.” For a different sRGB file print “BLOCKED — No Glow return is registered for this sRGB ICC file.” | D28 |
| W4 | proposed | Pass the owned ID to new at creation. Generated Craft.toml records the ID and metadata without a colour key. Edit only src/lib.rs. Show a four-line verdict and repair with expandable binding details. Label the lesson Linear invert. | D28 |
| Picture | proposed | Use the registered integer finish instead of legacy quantization, preserve unchanged words and charge FC half preview for full canonical CPU input plus area reduction. Pin Image, graph, crop and finish. Allow a sample only by explicit Try. Planning confers no implementation approval. | D28,D06,D07 |
| Chain1–5 | proposed | Strictly resolve embedded or configured working profile without fallback at lookup, before work, insertion and every transfer including warm hits and queued Apply. Bind source, digest, format and recipe. Compare and adopt atomically. Strict resolution requires a native change. | D04,D08,D28 |
| Chain6–10 | proposed | Only Try Glow with sample on a missing raster may stage a sample. Adopt both in one Undo. Show actual profile name, position lock and clipped rounded PC255 for built-in sRGB U8 only. To keep the original, duplicate the document first. Convert the duplicate and try again. Glow cannot copy or convert. | D04,D28 |
| Chain11–16 | proposed | Show effective EC Gamma and refuse unmatched 2.4. FC SDR 709 uses direct float, wide or HDR needs registered rounded 2020. Label costs estimates, grant no file access and count 18 lifecycle concepts consistently. Confirm per placement on this walk pending owner choice. Run the same recipe at EC P1 F4, FC P2 X14/F4, PC P4 F4/F9 and P5 F7 including tagged twin, invalid tag and queued races. | D04,D28,D11 |

## FC

FC/PK-FC.md L145–153

```text
| Decision | Chosen | Alternative | Installed evidence that decides credit |
|---|---|---|---|
| P5 dependency | Advance K-11 centre with EC control; keep K-13 in P7 | Delay FilmCraft delivery and supported cutover until full temporal/GPU stack | Same digest CPU controls and decoded H.264 under valid and same-size wrong sample, including warm cache |
| P6 offer | Current-picture clip/nest with native parameters, software H.264 first | Broader palette with GPU, temporal or linked sound also claimed | PR071 at two strengths, end-to-end output, clear bind reason for each unsupported variant |
| Route authority | Gate real consumers and terminal publication, private staging with current owner | Guard ordinary CPU renderer and trust later substitutions | W45 poisoned plane, W36 early sidecar, late revoke, app capture before reply, unrelated destination sentinel |
| Unsupported entry paths | Session-scoped GPU/web/generic dispatch holds with destination check | Per-visible-sequence or UI-only switch | Inactive-sequence placement and warm/job/bridge cases have zero unsafe entries, clean controls still reach native behavior |
| Saved results | Disposable X6 before release; production X6 after K-16 | Use a fixture receipt to authorize old rendered bytes | Installed accept/accept/refuse replay with changed implicit input and same-stamp substitution |
| Sibling composites | Producer fence ahead of rollout, then positive FR after shared floor | Accept existing saved composite on clean FC project | Archived resave, warm derived invalidation, held detached original and qualified fresh composite |
| P0 first exit | Count route/arm obligations and independent native red evidence | Credit seam reach from the historical family counts | X7 actual owners on all three editors, PS1 archive/overwrite controls, and X5 red reproduced |
```

FC/PK-FC.md L123–139

```text
Bind refusal names the unmet requirement. Temporal: “This effect needs other frames. FilmCraft
plugins currently receive only the current picture.” Sound: “This effect needs linked sound.
FilmCraft does not yet support audio for plugin placements.” Unverified sample: “The requested picture
could not be verified for this effect.” Show reason in UI, CLI and MCP. An older picture must not stand
in for a current result when the candidate decoder never emitted the demanded picture. The centre
test needs same-size substitution and warm hits through the encoder; a timestamp receipt for the
request alone is insufficient. Strict centre leaves D24/N5b activation and linked PCM out of P6.

Load case IDs as a set: 300 overall and 100 PR (counts). PR071 is a converted paper writer case and
prioritizes two strengths and a poisoned plane in the installed EC/FC comparison. PR036 remains paper.
No case grades move. L-001/L-005/L-054 still owe terminal substitution and writer evidence. L-003/L-022/L-025
owe named failure, full route negatives and caller admission. L-008 owes D24 activation. L-031/L-035
owe saved-result replay and destination settlement. L-044/L-045/L-047 owe sibling provenance,
archived recovery and shared carrier evidence. The R07c A02 hold, D46 chronological-plus-direction
choice pending approval, and J1 private validated edit and generated-asset adoption remain carried.
Kit owners decide exact-digest admission. FilmCraft codec/cache owners and D13a decide emitted identity.
D04/D47 output owners decide destination and brand enforcement. PhotoCraft/craft-doc own the F3 floor.
```

FC/RV-PK-FC.md L51–73

```text
| Decision | Accept | None. Narrow scope, CPU software H.264 single file, no guest permissions. |
| Output and failure evidence | Revise | Replace "after rewind" with "a guard placed after render is bypassed by the prepared map". Mark the natural foreign-plane path as not found at the pin. Rename W44 to two-pass restart. |
| Placement switches | Revise | Add the latch exit rule (B2). State that CLI/MCP export and save are held in the first release (B3). Give the sibling reader predicate (B6). |
| Release edges and exits | Revise | Define X5 as an injection fixture and drop "X5 red reproduced" as a P0 exit, or show a natural red. Qualify inside `pipe.frame` before `prepare` (job.rs:130–137) and drop FC-N6 as a separate fence. Prefix all patches with `FC-`. Publish the topology edge list or drop the 63/98 count. Optional: drop X6-disposable as an FC-P8 predecessor. |
| Profile and residuals | Accept | Small: name stable machine reason codes beside the English keys for CLI/MCP. |
| Vote sheet | Revise | Add the three rows below. Change the P0 evidence cell from "X5 red reproduced" to "X5 injection refused at the qualified boundary". |

## Three required changes

1. **X5 and FC-N6.** Rewrite the W45 counterexample and X5 as fault injection. Move plugin qualification inside
   `pipe.frame`, before `prepare` (plugins-filmcraft/crates/export/src/job.rs:130–137). Otherwise pass
   `prepare = None` for affected jobs at :687. Remove the natural red from the P0 exit. Owner: FC export, with D11 X5.
2. **Latch and headless surface.** Specify when the session latch clears, such as when no placement is reachable
   from the project, history or jobs. State in the profile and user text that CLI/MCP export and generic commands
   are held in the first release. Drop the CLI/MCP fidelity claim, or admit typed `file.exportMedia` through the
   same FC-P8 gate. Owner: FC adapter and automation.
3. **Sibling predicate.** FilmCraft refuses only a `.pcraft` that records a plugin placement without a qualified
   rendition. Files with no plugin record stay native. The PhotoCraft producer fence covers new files. Use one
   fixture each way. Owner: FC media with PhotoCraft/craft-doc (F3).

**Ready for a two-lead vote: yes, on the restricted scope, with these three changes as amendments.** None needs
new evidence. They are text and fixture definitions. Chapter acceptance still needs installed-editor runs. Zero
ran (count).
```

FC/RV-PK-FC.md L80–83

```text
- `menus::route` (plugins-filmcraft/crates/ui-egui/src/menus.rs:701) may dispatch non-engine actions. A single
  `Session::execute` gate might therefore not cover every app ingress. I did not trace it.
- R47's "11 call sites" for exclusive create was not reproduced as production callers. Only 3 were found
  (count). X's handling is right, but R47's number should be corrected by its owner.
```

FC/RV-PK-FC.md L87–95

```text
| Decision | Chosen | Alternative | Only an installed editor run settles |
|---|---|---|---|
| Accept PK-FC's seven rows | Accept as amended below | Send back for a fourth revision | None for the vote; credit needs the runs PK-FC lists |
| X5 / FC-N6 | Qualify inside `pipe.frame` before `prepare`; X5 is an injection fixture | Keep FC-N6 fence and natural red as a P0 exit | Whether any encoder path delivers a foreign plane without injection |
| Latch exit | Clears when no placement is reachable from project, history or jobs | Latched for the whole session | Undo/redo and reopen cases reach native GPU, web and commands again |
| Headless export | CLI/MCP export and generic commands held in the first release | Admit typed `file.exportMedia` through the FC-P8 gate | Typed export refusal reason reaches CLI and MCP intact |
| Sibling predicate | Refuse only `.pcraft` with a plugin record and no qualified rendition; legacy stays native | Refuse every file without provenance | Legacy `.pcraft` imports are unchanged; recorded-but-unqualified files refuse |
| Saved-result gate on FC-P8 | Refusal test only; drop X6-disposable predecessor | Keep X6-disposable before FC-P8 | Saved-result export refuses with the m4 text |
| Disposable P2 | Internal builds only | User build with save and autosave paused | None |
```

**Observed at the pins**

- FC · filmcraft 9a5b06ca4b9f crates/export/src/job.rs 
- FC · filmcraft 9a5b06ca4b9f crates/export/src/encoders.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V06 | decided | Advance K-11 centre with EC control for current-picture clip or nest and native parameters. K-13 stays in P7. Stage privately and qualify actual consumers and terminal publication. Hold GPU, browser and generic dispatch for affected sessions. Tell users “A project that uses a plugin exports through software H.264.” | D07,D11 |
| X5 | proposed | Qualify inside pipe.frame before prepare. W44 restarts with a new encoder. Inject a foreign plane and require refusal there. Drop the natural failure claim, FC-N6 as a separate fence and the unpublished 63/98 count. Prefix patches FC- and record independent native failures per arm at P0. | D07,D11,R47 |
| B2–3 | proposed | Clear the hold only when project, history and jobs contain no reachable placement. Check destinations too. Refuse affected CLI/MCP save and export and generic commands with stable reasons PLUGIN_ROUTE_HELD or PLUGIN_DESTINATION_HELD. Disposable P2 is internal only. FC-P8 tests saved-result refusal without an X6 prerequisite. | D07,D47 |
| B6 | proposed | Fence the producer first. Keep a clean legacy .pcraft native. Refuse recorded placements without a qualified rendition and withhold protected use even with a picture. Test both clean and recorded files. Count three observed exclusive-create production callers pending a wider census. | D07,D34 |
| GPU | owner | May plugin projects lose GPU export until qualified? Hold public release without loss approval. | D07,D11 |
| Centre | proposed | Give named reasons TEMPORAL_UNAVAILABLE, LINKED_AUDIO_UNAVAILABLE and PICTURE_UNVERIFIED at bind. Test same-size substitutions and warmed encoder hits against emitted identity. Keep A02, linked PCM and D24 activation held. Run 82 groups × five arms = 410 minimum checks plus every independent handoff. | D07,D13a |

## PC

PC/PK-PC-r2.md L127–139

```text
| # | Decision | Chosen | Alternative | Only an installed-editor run can settle |
|---:|---|---|---|---|
| 1 | Integer return in first release | Host-offered `PC-RGB-sRGB-int r2` (AM1 C4, C5) | 32-bit-only scope | F-M2a…g on default U8 and U16 |
| 2 | Lock Transparency | Inside the single store, alpha word kept | Refuse locked targets (kills the default document) | F-M2h, F-M2j on a new default document |
| 3 | Tagged non-sRGB | Refuse, repair Convert to Profile | Assign Profile as repair | F-M2k on a P3-tagged file |
| 4 | Linked source freshness | Content capture at every checked Use, decode on hash change | First-use proof with `Current` reuse | F-M3′; read and decode cost on large nested files |
| 5 | Native-only linked closures | Today's output, byte-equal, after capture | No capture (stale plugin closures escape) | F-M3n output parity, reads per Use |
| 6 | Direct cache readers | Private field, compiler-found, migrated in VE | Hide only `Layer::surface` | F-V1, F-V2 |
| 7 | Async and streamed exits | Refuse for plugin closures in first release | Staged ownership with publish-time recheck | F-V3, F-V4 |
| 8 | First runtime landing | F0A (runtime + pin + legacy retirement) | F0 then A with a temporary pin | T-R through preview and OK |
| 9 | Legacy ID-only records | Inert, Use refuses, Remove only | Re-pick to the installed package | F-M1g |
| 10 | Install collisions | Twin rule; `replace` removed | `replace` default false | F-M1c′ |
| 11 | Coverage | 19 routed, unverified; credit per passing combination | Credit 19 at RGB 8/16/32 | Per-case XPS experiments, PC111 first |
```

PC/PK-PC-r2.md L143–147

```text

## 7. Limits

- Unverified: the decoder list for "layered" linked sources; the S63 proxy construction line; whether headless
  `write_render` (plugins-photocraft/crates/automation/src/headless.rs:538) is synchronous.
```

PC/RV2-PK-PC.md L25–55

```text
| 1. Deciding findings | Revise | Keep default Background, Q bounds, private cache. State local decode reuse only and serialize actual rename with revocation. |
| 2. Strongest examples | Revise | Retain the same-stamp second export. Add changed grandchild under an unchanged parent and a linked replacement while the read is open. Extend the lock fixture to stored zero alpha. |
| 3. Required changes | Revise | Write-back open, current Use and final handoff open, landing/coverage closed in design with named tests. Remove “rasterize with history” from the legacy error because M3 cuts that repair. |
| 4. Replay summary | Revise | Label walk 3 terminal outcome as refused. The writer's 2 same, 5 refused and 1 correct then account for eight prior walks. §5.3 latency stays open. |
| 5. D08 section verdicts | Revise | Carry locked-zero semantics into §8 and fresh transitive closure plus a commit gate into §§5.1 and 6–7. PC's native F32 is Straight and B5 uses divide/reload; replace writer M1's “direct P” label. |
| 6. Vote sheet | Revise | Update rows 2, 4 and 7 to specify the invariants below. Rows 1–2 retain their AM1 C4/C5 dependency. |
| 7. Limits | Accept with updated source anchors | Both Export As proxy calls and headless writer backends are located. Decoder inventory, latency, installed fixtures and import parity are open. |

## Three required changes for the first release

1. **PhotoCraft and signal owners, L-011/L-053/L-057.** For locked pixels whose original alpha code is zero,
   preserve all original words in the Image path. Keep F-M2h's normal opaque locked success. Add a raw
   sample to the same fixture at (255,0,0,0), guest blue at alpha .25, k=1, and demand unchanged bytes.
   Step 6 currently stores (0,0,255,0), a hidden RGB edit that AM1 B3 reserves for Straight. Anchor the
   default document at plugins-photocraft/crates/engine-core/src/cmd/table/store/file_menu.rs:34, :49 and
   plugins-photocraft/crates/doc/src/lib.rs:1204. Use encoded Q inputs in the bound fixture.
2. **PhotoCraft adapter owner, L-022/L-033/L-061.** Cache a decoded local node keyed by content and decoder
   context. Traverse its linked edges and derive the transitive verdict from every Use's own captures.
   A same-hash parent can point to a newly replaced grandchild. Keep the fixture that replaces an open child
   during export and verify handle/path identity through capture, with the prior target intact on refusal.
   Source precedents are plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:103–119, :384–387
   and D08 r3 lines 103–109. Gate S63 at both proxy callers and its protected result handoff, or defer the
   worker preview. Call sites are plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:955, :991, :1003.
3. **PhotoCraft sink owner, L-022/L-033/L-061.** Make the authority check and actual rename one ordered
   operation against revocation. Check each replacement attempt, including retry. Refuse protected output
   through any writer that cannot share that boundary. Extend F-V4 to force revocation after a final-epoch
   sample and after a failed replacement, with a pre-existing target and temp cleanup assertions. Check
   desktop and headless backends independently. Actual commit sites are
   plugins-photocraft/crates/format/src/atomic.rs:576–591 and
   plugins-photocraft/crates/automation/src/workspace.rs:249. Headless dispatch is
   plugins-photocraft/crates/automation/src/headless.rs:538–544.
```

**Observed at the pins**

- PC · photocraft f488dbacd4bb crates/format/src/atomic.rs 
- PC · photocraft f488dbacd4bb crates/automation/src/workspace.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V06 | decided | Default Image has no finish flag. Offer the registered host finish on RGB U8 first. Explicit Exact refuses loss. Keep each other depth unqualified until proved. | D08,D42 |
| F-M2h | proposed | Allow factory Background and keep locked alpha in the single store. Under transparency lock reject the whole Apply on any post-mask alpha difference before storage or on reload. Both 0→.001 and quarter-alpha blue over (255,0,0,0) at full coverage refuse unchanged. Test admitted zero-to-zero hidden paint separately on unlocked F9. Test opaque success too. Use encoded Q inputs and bounds 0.5 + 2^-16 and 0.5 + 2^-8 codes for U8 and U16. F32 is Straight with divide and reload. | D08,D42 |
| F-M3 | proposed | Cache only the local decode by content and decoder context. Capture and hash each linked edge anew per Use, verify open handle and path throughout and rebuild the closure even for unchanged parents. Require byte parity for native-only children, reject replacement during capture and defer S63 worker previews at both callers. | D08,D30 |
| F-V4 | proposed | Privatize caches and migrate every reader. Serialize authority with each actual replacement attempt, including retry, on desktop and headless writers. Refuse incapable, asynchronous and streamed protected exits. Revoke after sampling or failed rename and require intact old bytes and temp cleanup. | D08,D47 |
| Landing | proposed | Combine runtime, pin and legacy retirement in F0A. Leave ID-only records inert with Remove only. Apply the twin rule without replace. Refuse unsupported tags with Convert to Profile as repair. Mark walk 3 refused and 19 routes unverified pending per-combination proof. | D08 |
| S5 | owner | Choose built-in feather parity or linear associated mixing. Bind the selected rule even on float. Hold partial selection until chosen and tested on 8-bit and 32-bit. | D08,D42 |
| H2 | owner | Decide separately whether nested display needs proof before showing pixels, what to show while pending and whether unresolved closures require proof of plugin absence. Recommend a placeholder and refusal until proved. | D08,D30 |

## FOOT

FOOT/PK-FOOT-r2.md L216–224

```text
| Decision | Proposed vote | Alternative and cost | Only an installed editor can settle |
|---|---|---|---|
| EC/FC clean legacy footage | Keep full playback/export and supported EC layer import as ordinary media. Accept the stored picture, including a stale full. | Require PhotoCraft verification/re-save with trusted custody. Users lose legacy playback and export until verification. | Clean legacy bakes play, hidden legacy filters refuse and warm selectors use the intended backing. |
| PC Smart Object footage | Recompose qualified native children from the captured closure. Keep editable links on refusal. | Use persisted child surfaces as current pixels. | Stale child and equal-stamp grandchild fixtures, ICC conversion, Rasterize, Convert to Layers and Export As. |
| Reduced rendition and protected layers | EC reduced-only is source-details preview. Refuse a protected layer import as a unit. | Permit reduced timeline/export and partial layer import. | User sees the reason and affected link. A corrupt full refuses even with a good reduced entry. |
| Old readers | Permanent PC floor and omissions. FC fences only projects carrying a protected reference. Run the ordered cutover. | Global FC bump locks old editors out of plugin-free saves. A source-only fence leaves an old-readable parent able to emit a slate or stale proxy. | Cold TooNew, warm proxy and preview, old autosave matching, queue reopen and legacy-session quiescence. |
| Native final delivery | Immutable capture, private staging and atomic publication. | Require native live-at-commit coordination and lose ordinary linked-still export on uncoordinated platforms. | Publish the captured picture after replacement. Cancel or corrupt capture with no partial files and old output intact. |
| Export Frame | Refuse for any offline or refused contributor before file write or reimport. | Rely on pending alone and risk saving a slate or partial picture. | Source and Program with import enabled and a pre-existing target. |
| Managed routes | Defer protected footage, trusted producer binding and managed round trips. | Add producer verification, custody and live-at-commit coordination now. | Future approved producer and receiver fixtures reject missed effects, wrong frames and revocation before publication. |
```

FOOT/PK-FOOT-r2.md L210–212

```text
Ready for the two leads' design vote. Implementation and installed checks remain outstanding. Runtime
disable-versus-uninstall behavior, inventory coverage in old files, conversion fidelity, old-process
quiescence, capture cost and destination behavior on cancellation remain unverified.
```

FOOT/RV2-PK-FOOT.md L41–60

```text
| Actual pixels and signal | Accept | — |
| Cutover order | Accept | Step 5: name the folder-project decision below. |
| FilmCraft carrier | Revise | Add: "Split the constant: plain write 22, protected write 23, read max 23. `migrated` and the schema backup compare against the version this project would be written in." Add: "Folder projects (.fcmod) cannot hold a protected-source reference in release one; the link is refused there" (or: same selection in `envelope`, folder floor sticky). Replace "persisted queue projects" with "queue item snapshots (session-only at the pin, export_tools.rs:13)". Note 6120 is the dirty snapshot, not Save As. |
| Stable export commit | Accept | Say capture happens when each queue item starts encoding (N3). |
| Review disposition and replay | Revise | B4: add plain-project open/save/reopen in upgraded FC (no toast, no backup, bytes 22) and the .fcmod case. Drop "persisted queue output". |
| Owners and gates | Accept | FC format owner also owns the constant split and the folder writer. |
| Vote sheet | Revise | Add one row: "Folder projects with protected links: refuse in release one / sticky folder floor 23". |

## Residuals

1. FC constant split and folder-project rule (above). Owner: PK-FOOT writer (text), FC format owner (patch).
   Fixture: upgraded FC saves (a) plain .fcproj, (b) protected .fcproj, (c) plain .fcmod, (d) .fcmod with a protected
   link. Expected: (a) 22, opens in pinned FC, no toast or backup on reopen in upgraded FC; (b) 23, pinned TooNew;
   (c) 22, opens; (d) refused at link time (or sticky 23). Rejects: bare constant bump; wrapper-only selection.
2. Unverified: whether an old FC reader drops or rejects an unknown typed reference (serde shape); queue capture time.
3. Installed checks named in X remain outstanding; no execution claimed here.

Ready for vote: **not yet.** Exact residual for the leads: "PK-FOOT-r2 §FilmCraft carrier must split the FC schema
constant (write-plain 22 / write-protected 23 / read-max 23, migrated and backup per project) and either refuse
protected links in .fcmod folder projects in release one or give the folder writer the same selection with a
```

**Observed at the pins**

- FOOT · filmcraft 9a5b06ca4b9f crates/format/src/lib.rs 
- FOOT · filmcraft 9a5b06ca4b9f crates/format/src/project_folder/editor.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V06 | decided | Refuse protected footage. Write no protected reference and raise no first-release schema floor. Preserve ordinary legacy playback and export, including supported EC layer import. | D34,D07 |
| B4 | proposed | Keep plain .fcproj and .fcmod at 22 with no false upgrade toast or backup. Refuse either protected link before write. At a future protected cutover split plain write 22, protected write 23 and read maximum 23, compare migration and backup per project, require TooNew in the old reader and keep folder links refused. | D34,D07 |
| N3 | proposed | Queue snapshots are session-only. Capture immutable sources at each item's encoding start under its original authority, stage privately and publish atomically. Line 6120 concerns dirty snapshots. Refuse Export Frame before write or reimport on any offline or refused contributor. | D34,D47 |
| Media | proposed | Recompose only qualified native Smart Object children from the capture and keep links editable on refusal. EC reduced-only pictures are source details only. Refuse protected layer imports whole and defer managed round trips. | D34,D08 |
| F11 | proposed | Use full pixels when declared even if stale on ordinary native routes. A damaged declared full refuses without reduced fallback. An undeclared full allows EC reduced details only. FC requires full. Warm caches and invisible legacy plugin.run children never bypass inventory. | D34,D19 |

## FOUND

FOUND/PK-FOUND-r2.md L387–397

```text
| Decision | Choose | Alternative | Installed-editor evidence still needed |
|---|---|---|---|
| Kit leads, base | Shared gates with optional families | Universal media model | Omitted family loads no workers and unaffected native paths stay equivalent |
| Kit leads, binding | One complete variant per entry (count), joint validation and exact saved semantics | Independent axes and reopen reranking | Old-reader round trip under offer churn |
| Carrier owners, copy | Refuse all placement copies, duplicates and restore-as-copy | Implement per-editor remap | Source, undo and attachments unchanged with zero guest calls (count) |
| Runtime leads, L-024 | Named browser refusal | Separate web execution tier | Browser round trip and absence of guest execution |
| Audio owners, L-012 | Hold live, qualify offline independently | Per-block synchronous runner | Pending-buffer revocation, deadline misses and aligned replay |
| Change owners, P8 | Stage privately then adopt atomically | Group interleaved snapshot edits | Undo preserves unrelated edits and tracked authorship |
| Leads, release | Raster evaluation first, D04 r3 still under review | Freeze all candidate pairs | Native export parity, cancellation and cold recovery under load |
| Kit and PK-VAL, backend | Stamp actual backend and recompute on change | Prove equivalent implementations for reuse | GPU to CPU cold comparison and cache trace in each editor |
| Native owners, writer floor | Typed carrier on every path before writable placement | Keep placements read-only | Sibling edit, autosave and recovery preserve exact bytes after upgrade |
```

FOUND/RV2-PK-FOUND.md L24–29

```text
- Strongest counterexample (N1): an older FilmCraft build drops an unknown carrier field at decode
  (plugins-filmcraft/crates/project/src/effect.rs:129–145, no `deny_unknown_fields`). A sibling Blur edit then
  replaces the id-less effects array (plugins-filmcraft/crates/format/src/project_folder/overlay.rs:18–20). A clip
  rename keeps raw bytes (:13–15), so r2's "unrelated save in an older reader" fixture (r2-final:333) can pass
  while the loss path stays open. FilmCraft's only whole-file floor is `SCHEMA_VERSION` / `TooNew`
  (plugins-filmcraft/crates/format/src/lib.rs:9–12).
```

FOUND/RV2-PK-FOUND.md L36–55

```text
| Replacement for D35 §§1–3 (63–104) | Revise | Raster family: output words must not depend on tile size or worker count; one fixture; refuse entries that fail (N3) |
| Native routes and preflight (106–144) | Revise | (a) Name the floor: FilmCraft writes `SCHEMA_VERSION + 1` when any placement exists (N1); same check owed in EffectCraft and PhotoCraft. (b) Put the PhotoCraft stop inside `layer_copy` itself, covering artboard_cmds.rs:889, moves.rs:919, structure.rs:592 (N2) |
| Correct the denominator (146–170) | Accept | — |
| L-024 browser decision (172–193) | Accept | — |
| Mixer insert (195–240) | Accept | — |
| Contract register (242–281) | Accept with note | Derived record row (275): key shared or persisted records by input content digest, not allocator revision (N4) |
| Normative gates (283–315) | Accept with conditions | Binds only after the D04 r3 vote, as r2 says (285) |
| Release gates (317–346) | Revise | Older-reader leg edits a sibling effect, not an unrelated rename (N1). Add: open a document and its byte copy together, diverge to equal revision numbers, require a miss (N4) |
| Disposition and replay (348–375) | Accept | Its "zero wrong" covers B1–B8 only; N1, N3, N4 are new |
| Vote sheet (377–389) | Accept | Add the two rows below |

## Three required changes

1. **Name each editor's whole-file floor for placements.** FilmCraft: bump `SCHEMA_VERSION` when a placement exists,
   so older builds refuse with `TooNew`. Fixture: older build, sibling effect edit, save refused before open.
   Owner: native carrier owners. Release: before P1 writable placement.
2. **Key shared or persisted derived records by content, not allocator numbers.** Save As and OS copies keep the
   incarnation (D04-contract-r3.md:408). Owner: kit and PK-VAL.
3. **Partition-independent raster output.** One fixture with two tile sizes and worker counts, equal words, or the
   entry is refused. Owner: raster family owner. Release: first raster release.
```

FOUND/RV2-PK-FOUND.md L65–70

```text
| Decision | Choose | Alternative | What only an installed-editor run can settle |
|---|---|---|---|
| r2's 9 rows (r2:381–389) | Each "Choose" as written | Each "Alternative" as written | The evidence column as written |
| Older writers (new) | Whole-file floor bump when a placement exists | Additive field, trust older writers | Pin-build FilmCraft refuses a placement project; sibling-edit loss absent |
| Derived keys (new) | Input content digest for shared or persisted records | Allocator revision plus fresh incarnation on Save As | Byte-copied document pair gives a miss after divergent edits |
| Raster partition (new) | Require partition-independent words | Put partition in numeric mode | Same Glow, two worker counts, equal words in each editor |
```

**Observed at the pins**

- FOUND · filmcraft 9a5b06ca4b9f crates/format/src/project_folder/overlay.rs 
- FOUND · filmcraft 9a5b06ca4b9f crates/project/src/effect.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V04–06 | decided | Use shared gates with optional families, one complete jointly validated variant per entry and exact saved semantics. Refuse browser plugins by name. Hold live sound. Stage P8 changes privately for atomic adoption. | D35,D26 |
| Copy | proposed | An ordinary duplicate of a layer or clip with a placement succeeds with a new occurrence ID, the same pin and parameters. Refuse the whole copy before insertion if state or links cannot be remapped. Enforce inside layer_copy, including artboards, moves and structure. Check Undo, save and reopen. | D35,D19 |
| N1 | proposed | Require typed preservation on every writer before writable placements. With no first-release floor, withhold durable placement writes wherever an older reader can strip them. Test an older reader editing sibling Blur and saving, alongside a rename control, in each applicable carrier. | D35,D19,D11 |
| N1 | needs design | Which existing carrier, if any, preserves a writable placement through an old sibling edit without raising a reader floor? FC's additive field fails. Keep that path closed pending proof or a later protected-write decision. | D35,D19,D07 |
| N4 | proposed | Stamp the actual backend and recompute on change. Key shared or persisted derived work by input content digest. Diverge byte copies to equal revision numbers and require a miss. | D35,D40 |
| N3 | proposed | Demand identical output words at two tile sizes and two worker counts. Refuse partition-dependent entries. | D35,D45 |

## REL

REL/PK-REL-r2.md L470–483

```text
|Decision|Choose|Alternative|Installed editor evidence still needed|
|---|---|---|---|
|First exit|Native P0 first|Start EC guest immediately|X7 real bypasses and uncontested recovery|
|Runtime|Owner OD-5. Leads require signed X1a in selected mode|Accept unsigned evidence|X1a trap containment, latency and peak footprint|
|Authority|Per-use check at terminal and per occurrence|Trust successful producer|Revoke after enqueue before actual submission|
|Compatibility|Split K19 and deploy refusing readers first|Single late compatibility suite|Old open Save, pruning and recovery after downgrade|
|FC delivery|Advance K11/K13, keep GPU picture off|Defer delivery and cutover|Correct decoded centre and plane after abandoned batch|
|PC default|Owner OD-31. Leads require approved Q before integer F|Withhold integer tests until later|Default blur, soft alpha and unchanged stored words|
|Saved result|Fresh delivery only through P6|Early saved output exception|Changed dependency and missing-build replay|
|Public scope|Owner OD-7/12/19. Leads require three desktop proofs plus loss approval|Separate evidence by host|Unseen author, legacy refusal, browser loss and rollback|
|P4 lane|Parallel PC after P3, P6 joins all writers|Strict P4 barrier|Actual PC qualification effort and contention|
|P7–P9|Remove 19 patches to backlog|Keep optional phases|None for scope, future routes need separate qualification|
|Unlike host|Require both disposable challenges before wire freeze|Freeze on EC and FC alone|AniCraft occurrence isolation and PC layout fidelity|
|Estimate|Reprice after native red records|Estimate from sizes now|Measured native repair effort|
```

REL/RV2-PK-REL.md L46–75

```text
|N1|P0 N5 switch plus Skip Existing, no plugins|wrong|P0 = PK-P0-EC N5a per-file temp plus rename at pipeline.rs:1006; set switch and Skip Existing refusal only for kit items (G, EC.P5)|
|N2|P0 N5 switch plus Use Storage Overflow, no plugins|wrong|Same N5a; refuse overflow at admission for kit items only|
|N3|Revoke then regrant same digest while a P1 preview is queued|wrong at P1, refused at P5|"Reissue only if enqueue epoch equals current, else refuse 'grant changed since queued'"; add leg to K.07|
|N4|P5 sequence into a folder holding other files|wrong (EC), refused (FC, not offered)|Sequences publish only into a new empty directory; existing folder refused at admission for kit items|

Counts: 4 attempts, 3 wrong, 1 wrong-at-P1/refused-at-P5, 0 same. Every fix removes or narrows; none adds a mechanism.

## Verdict per changed section

|R2 section|Verdict|Exact change|
|---|---|---|
|Inventory and ownership (R2:41–154)|revise|Split EC H rows per m3 (N1a, N2a, N4a, N5a, A-h, B-h; N3a dropped or label); refusal halves into EC.G, strict PTS into EC.P4. Cite RV2-PK-EC at R2:57–58. Counts 21/74 or 20/73 if N3a dropped; waves unchanged|
|Hardening without guest code (R2:156–258)|revise|Replace R2:249–254 by N5a for P0; add ledger legs: B-h unknown native ID renders unchanged with named warning; N5a seeded-bytes, Skip Existing and overflow fixtures (m2 N1, N2). Move admission refusals and new-empty-directory rule to G|
|Sequence and critical path (R2:260–374)|revise|R2:301 add the enqueue-epoch condition (N3). R2:354 add "a sequence switch only creates a new empty directory" (N4)|
|Author capabilities (R2:376–394)|accept|Optional: P5 row names the two refused settings and the new-folder rule for plugin items|
|Owner decisions (R2:396–427)|accept|—|
|Review disposition and replay (R2:429–455)|accept|Confirmed 3 of 3 closed; 8-break replay consistent|
|Vote sheet (R2:457–475)|revise|Add the three rows below marked new|

## Three required changes

1. **Split EC P0 per PK-P0-EC.** No-plugin halves only at P0; the set switch, Skip Existing and overflow refusals,
   unknown-ID stop and strict PTS apply only to kit-tagged items (G, P4/P5). Text and row edits; no new edge.
2. **Carry RV2-PK-EC's queue-time refusals** into EC.G and the P5 exit: refuse Skip Existing and Use Storage Overflow
   at admission for kit items; sequences only into a new empty directory (K1, K2, m2 N4).
3. **Bind dequeue to the enqueue epoch** at P1 with a same-digest revoke/regrant leg in K.07 (m2 N3).

**Ready for a two-lead vote: not as written.** Exact residual: changes 1–3, all text edits to R2's inventory,
R2:249–254, R2:301 and R2:354; plus RV2-PK-EC's own residuals (§3 source lines, depth counter K3, fixture K4) which
belong to D06 r4, not R2. Owner, author and sequencing sections can be voted now.
```

REL/RV2-PK-REL.md L79–87

```text
|Decision|Choose|Alternative|Only an installed-editor run settles|
|---|---|---|---|
|R2 replay and graph as baseline|accept|rebuild|none (paper check)|
|new: EC P0 patch shape|no-plugin half at P0, refusal half in G or later|D06 r3/r4 patches whole at P0|no-plugin fallout on real projects|
|new: P0 N5 publication|per-file temp plus atomic rename, settings unchanged|r4 set switch at P0|rename over open targets; fsync cost; peak disk|
|new: Skip Existing, overflow, existing folder with kit items|refuse at admission, before enqueue|merge old frames or stage per overflow root|how many users hit the refusal|
|Queued work after revoke and regrant|refuse unless enqueue epoch is current|reissue from current grant|revoke/regrant timing under real queue load|
|N3a|drop or label only|protect edited lanes|whether users rely on re-create overwrite|
|Other R2 rows (runtime, authority, compatibility, FC delivery, PC default, saved result, public scope, P4 lane, P7–P9, unlike host, estimate)|as R2|as R2|as R2|
```

**Observed at the pins**

- REL · effectcraft 212e73e0a0af crates/export/src/out.rs 
- REL · effectcraft 212e73e0a0af crates/export/src/lib.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V04–06 | decided | Use one raster input evaluated once per request and deliver fresh through P6. No saved Result namespace or temporal dependency is required. The signed interpreter exit demonstrates containment only. Make no speed claim before measurement. | D11 |
| P0 | proposed | Keep N1a, N2a, N4a, N5a, A-h and B-h at P0. Drop N3a. N5a stages and renames per file, retaining native skip and overflow. Warn and preserve unknown native IDs. Test seeded targets. Move kit stops to G, strict PTS to EC.P4 and set publication to EC.P5. Use the review's 20 P0 and 73 active patches only before graph reconciliation. | D11,D06 |
| K.07 | proposed | At P1 reissue only when enqueue and current epochs match. Revoke and regrant the same digest and require “grant changed since queued”. Apply EC K1–2 at admission and P5 exit. | D11,D06 |
| Order | proposed | A private EffectCraft proof milestone, not a release, comes first. Public scope is three desktop single-input routes after P5 and owner decisions. Require both unlike-host disposable challenges before wire freeze. Split K19 reader first. Start parallel PC after P3, gate integer F on Q and join writers at P6. Keep the 19 later patches in backlog and reprice after native failures. | D11 |
| Authority | owner | Obtain owner decisions on installed work, no-plugin behavior changes, public scope and losses, signing, entitlements and compiled placement before their respective gates. Require signed X1a and fresh digest approval even on reinstall or development. Show development approval visibly. | D11 |

## RASTER

RASTER/PK-RASTER.md L151–160

```text
| Decision | Chosen | Alternative | Installed editor deciding evidence |
|---|---|---|---|
| Reduction API | Closed typed reductions and independent named schedules | Author-defined tile fold | Retiled far masked statistic, stable tint and unchanged words under scheduling, with real consumption and measured cost |
| Spatial fit and crop | Consider later named typed operations with case-specific constraints | General fold for fixed accumulators | Masked world-coordinate slope and complete alpha outlier scan through actual native crop without exceeding temporal offer |
| PR051 | Named exact profile, qualify first at admitted resolution | Arbitrary pass graph or tile-local fill | Whole-grid odd resolution oracle, raw donor words, fence/peak trace and final-effect writer parity |
| PR041 cap | Inclusive fixed cap, refuse the shown UHD and 45 MP GPU schedules | Exclude shared taps or increase cap | Qualified changed lowering with exact search/gather sentinel and real ticket trace, including trim refusal |
| Adaptive plate | Sealed solve or existing explicit bounded observations | Implicit pixel discovery by reduction | Opposite-occlusion branch selects exact anchor, then stale observation prevents write |
| Compound freshness | Proof for demanded leaves, refuse unsupported descendants, guard actual consumers | Immediate recursive resolver | Flat success and warm nested refusal at both snapshots and derived reads, with cancellation after private encoding |
| Precision | Exact round trip for float-exact and separately named quantized edition | Implicit native conversion | Actual installed encoder and subsequent reader preserve admitted words or visibly refuse; deliberate U8/U16 matches pinned rule |
| Coverage | Credit zero delivered; publish 3 direct and 5 contingent candidates as scenarios | Credit all 58 primary-blocker rows | Independent installed successes through real sinks and negative controls for each advertised case |
```

RASTER/RV-PK-RASTER.md L58–76

```text
| Disposition and census | accept | none; keep "delivery credit zero" and the 3 + 4 + 1 scenario wording |
| Resource decision (ledgers) | accept with one revise | Add: "PR051 peak assumes push level i retires at pull level i's fence; a backend that keeps all levels peaks at about 337.50 MiB at UHD." Name the 45 MP admission threshold: declared 686.65 MiB new needs an adapter budget of at least 1373.3 MiB (arithmetic, limits.md:115) |
| Edit 1, D04/D28 cumulative boundary | revise | Add the B2 sentence to limits.md §5 so "repeated tap" and "shared work" cannot be read two ways |
| Edit 2, D04/D41 closed reductions | revise | First release offers masked min and max only. Move sum, mean, moments and histogram to "with a consumer profile and a pinned partition". Offer "mask > 0 counts" as a declared binding or refuse with that text (B3). Reject the custom fold (agree with X) |
| Edit 3, D07 plate selection | revise | Mark it outside this package; cite D38 §2/§8 and D39 §1 as proposals (R45 item still open); move the text to D07/D46 rather than this vote |
| Edit 4, D08 descendant proof | revise | Name the choke point: the proof check lives in plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:265 `encode` on a ticket-checked input, and the commit recheck in each file writer (`write_file`, `write_noreplace`, `save_unique_output`). The unique and no-ctx batch arms gain the checkpoint (B6) |
| Edit 5, exact vs quantized sinks | accept with owner note | Conflicts with D41:142 ("explicit bounded edition … outside this set"); D41's owner must accept the new edition in the shared amendment (L-057). Add for FilmCraft: a frame with a plugin placement is a CPU frame (plugins-filmcraft/crates/render/src/plan.rs:314) until the RGBA8 direct route is qualified (B8) |
| Eight fixture groups | revise | PR051: add the two-donor pair above with a no-contraction binary32 oracle. Merge/row: add a partial-alpha HDR sample. PC101: add the unique-name batch arm with revoke between encode and write |
| Vote sheet | revise | Collapse to the five rows below; PR033 and merge/row stress leave the vote |

## Three required changes

1. Put the descendant proof at one place per editor: the shared encoder entry and each file writer's commit,
   with a ticket-checked input type. Patch the PC unique and no-ctx batch arms; make plugin frames CPU frames
   on FilmCraft's direct RGBA8 route until qualified.
2. Cut the first-release reductions to masked min/max, with a fixed empty refusal and a declared binary mask
   rule. Every other kind waits for its consumer profile and a pinned partition.
3. Make the meters and fixtures able to fail: one sentence defining repeated taps against shared work, and
   a two-donor non-dyadic PR051 arm that rejects contraction.
```

RASTER/RV-PK-RASTER.md L85–91

```text
| Decision | Chosen | Alternative | Only an installed editor run can settle |
|---|---|---|---|
| First-release reductions | Masked min/max only, empty refuses, mask > 0 binding declared | X's closed set incl. sum/mean/moments/histogram | Retiled far extrema with a masked-out larger value; stable tint; refusal on empty mask |
| Custom tile fold | No | Author summarize/merge fold | Nothing: no direct row needs it (count 0) |
| Visit meter | Inclusive: every lane read is a tap; shared work = identical sub-request | Shared preload charged once | Real ticket trace with a tap sentinel refusing PR041 before submit |
| PR051 | Named host profile, credit zero until parity | Tile-local fill or open pass graph | Odd grid, raw donor words, two-donor no-contraction oracle, fence and peak trace, writer parity |
| PC descendant proof | Leaf and native-composite proof; refuse other compounds; check at `encode` and at every writer commit | Recursive resolver; batch-only gates | Revoke between encode and write on unique, formatted and nested outputs; destination unchanged |
```

**Observed at the pins**

- RASTER · photocraft f488dbacd4bb crates/engine-core/src/cmd/file_cmds/save.rs 
- RASTER · photocraft f488dbacd4bb crates/engine-core/src/cmd/file_cmds/batch_run.rs 
- RASTER · filmcraft 9a5b06ca4b9f crates/export/src/pipeline.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| B4 | proposed | Defer global reductions beyond the unary release. First qualify only masked min and max with mask > 0 included and empty input refused. No custom fold. Defer spatial fit and crop. Use a sealed adaptive solve or bounded observations. | D45,D04 |
| B1–2 | proposed | Count every lane read including repeated taps. Share only identical subrequests. Retain the 2^28 visit cap and refuse both shown PR041 schedules. Require per-step f32 PR051 donors 0.22876222431659698 and 0.9452707171440125 at 3:1 to yield 0.40788936614990234, rejecting fused 0.40788933634757996. | D45,D14,limits§5 |
| B6–8 | proposed | Require ticket-checked descendant evidence at shared encode and each commit including unique, formatted, nested and no-context paths. Refuse unsupported compounds. Force FC CPU frames until direct RGBA8 qualifies. Revoke after encode and require an unchanged destination. Separate float-exact and quantized profiles. Keep delivery credit zero. | D45,D47,D08,D07 |
| Budget | proposed | Retire each push level at its pull fence or count about 337.50 MiB UHD peak for retained levels. At 45 MP, 686.65 MiB new requires at least 1,373.3 MiB budget. Require shared amendment approval before any bounded edition. Keep PR033 and merge stress outside this vote and include a partial-alpha HDR control. | D45,D14,D41 |
| PC101 | proposed | Check save.rs:265 encode and each write_file, write_noreplace and save_unique_output including PC101. Leave plate selection to D07 and D46 with D38 and D39 as proposals. Keep sum, mean, moments and histogram closed pending consumer and partition proof. Count three direct, four contingent and one further contingent scenario. | D08,D07,D46 |

## EC

EC/PK-EC-r2.md L197–209

```text
|Decision|Chosen|Alternative|Installed-editor check|
|---|---|---|---|
|G and revocation|One existing epoch ordered with every enabled exit|Check only at dequeue|Inject revoke on every return and measure delay.|
|N5|Private create and one atomic publish per item|Per-member finish|Verify replacement support, disk peak and old bytes under fault.|
|Clipboard|Close affected copies pending drain proof|Permit on enqueue|Trace actual platform recipient.|
|Web|Missing throughout release one|Qualify each route|Check stale worker replies and download list.|
|Integer signal|Host finish each integer step|Author override|Check intermediate codes across depths.|
|Peer depth|Named refusal on ninth placement|Empty optional input|Check nested error propagation.|
|B|Fail reached sample and layer|Synthetic black|Check memo and expression fallback behaviour.|
|H|Seven visible changes with regression notes|Treat as internal only|Measure no-plugin fallout on real projects.|
|Coverage|Canonical case lookup|Grade expanded ranked variants as cases|Runs test routes. Grading scope is a lead decision.|
|Contract|D04 r2 only, separate vote transfer|Conditional chapter|No run decides contract adoption.|
|Public S1|Owner hold|Authorize cutover now|Check healthy legacy projects and rollback before decision.|
```

EC/PK-EC-r2.md L89–97

```text
Correct §3 anchors. S9 is desktop disk insert at plugins-effectcraft/crates/ui-egui/src/frames.rs:2195.
S92 goes through plugins-effectcraft/crates/ui-egui/src/frames.rs:2222 to RAM insertion at :2252.
S15 reads at plugins-effectcraft/crates/engine/src/cmd/scene_detect.rs:41 and analyses at :54.
S28 filters at plugins-effectcraft/crates/export/src/lib.rs:388. S90 retains the overflow branch at
plugins-effectcraft/crates/export/src/pipeline.rs:1036. S58 opens at
plugins-effectcraft/crates/engine/src/cmd/watch_folder.rs:57-74. Move the early rendering status at :59
after classification. S93 writes at :53. S20 enqueues at plugins-effectcraft/crates/ui-egui/src/app/clipboard.rs:12.
S76 writes then prunes at plugins-effectcraft/crates/engine/src/settings/autosave.rs:183-185.
§8 parse failure is plugins-effectcraft/crates/engine/src/cmd/file.rs:65-66.
```

EC/RV2-PK-EC.md L37–48

```text
| 1 Bind at the real exit | closed in words only | Exit column has verbs, 0 file:line in 96 rows (count); N5, epoch and re-anchors closed |
| 2 Remove, don't add | closed | Depth fixture counter disagrees with native (K3); B3 numbers wrong (K4) |
| 3 Native fallbacks, labels, XAE | closed | XAE owner merge pending (local lookup only) |

## New breaks

| K | Attempt | Outcome | Minimum fix |
|---|---|---|---|
| K1 | Storage overflow to a second volume mid-sequence | refused (late; quota blind to staging) | Refuse Use Storage Overflow at admission when a kit placement is in the item |
| K2 | Skip Existing plus directory switch | wrong (silent loss) | Refuse Skip Existing at admission; sequences publish into a new empty directory only |
| K3 | Native depth starts at 0, shared with precomps; refusal at depth > 8 | wrong (L10 renders natively; r4 says L9 fails) | Define the counter as native renderer depth; fixture L10 ok, L10→L11 refused; 3-deep precomp leg |
| K4 | B3 arithmetic: per-step 129, final-only 128, 16 bpc leg identical | wrong as written | Thresholded fixture with ≥ 0.13 code margin (m2) |
```

EC/RV2-PK-EC.md L56–64

```text
| §3 exit column | revise | Add each S id's irreversible source line (text only, no new rule) |
| §6 publication and epoch | accept | — |
| §10 G | accept with §3 change | G = the lined table |
| §10 N5 | revise | Add: with a kit placement, refuse Skip Existing and Use Storage Overflow at admission; a sequence publishes only into a new empty directory (switch creates, never replaces). Fixture from K2 |
| §4 depth fixture | revise | Counter = native renderer depth from 0 (plugins-effectcraft/crates/render/src/pipeline.rs:193, :332, :441), refusal at first read with depth > 8 (fx_host.rs:72); legs per K3 |
| §5 integer finish | accept rule; revise fixture | Replace B3 values with K4's thresholded fixture at 8 and 16 bpc |
| §10 H, §11 regressions | accept | — |
| §12 coverage | accept | XAE owner merges PK-EC-r2-XAE.tsv before shared totals change |
| §14 removal and vote transfer | accept | — |
```

EC/RV2-PK-EC.md L76–85

```text
| Decision | Chosen | Alternative | Only an installed-editor run settles |
|---|---|---|---|
| N5 publication | private staging, one atomic publish per item | per-member rename | replacement support, staging peak, old bytes under fault |
| Skip Existing with kit items | refuse at admission | merge old frames into staging | none for the rule; how many users hit the refusal |
| Use Storage Overflow with kit items | refuse at admission | stage on every overflow root | none for the rule |
| Sequence target | new empty directory only | switch replaces existing directory | rename-into-place behaviour on each platform |
| Depth counter | native renderer depth, > 8 refused, precomps counted | separate kit peer counter | nested error propagation in real comps |
| Integer finish fixture | thresholded, wide margins | r4's half-step doubling | intermediate codes at 8 and 16 bpc |
| Exit column | one source line per S id | verbs per group | whether any writer was missed (fault probe on all 96) |
| Epoch, web, H, §14, XAE | as r4 | as PK-EC alternatives | as PK-EC-r2 vote sheet |
```

**Observed at the pins**

- EC · effectcraft 212e73e0a0af crates/export/src/lib.rs 
- EC · effectcraft 212e73e0a0af crates/render/src/fx_host.rs 
- EC · effectcraft 212e73e0a0af crates/render/src/pipeline.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V06 | decided | Order each enabled exit with revocation under the original epoch. Create privately and publish once per item. Close affected clipboard until drain proof. Browser plugins remain missing. Fail the reached sample and layer. Finish each integer step. | D06,D47 |
| K1–2 | proposed | Before enqueue refuse Skip Existing, Use Storage Overflow and existing sequence destinations for kit items. A sequence switch only creates a new directory at an absent target. Never replace a directory. Seed frames 1–50, request 1–100 and require zero writes on refusal. | D06,D11 |
| K3 | proposed | Measure native depth from zero including precomps and refuse a read at depth greater than eight. In the native control L10 renders and L10→L11 fails. Three precomps move failure to L7→L8. Apply the independent peer cap before native dispatch when enabled. | D06,D46 |
| K4 | proposed | Compare a first return of 0.4995 at 8 bpc or 0.50001 at 16 bpc against thresholds 0.499 or 0.500005 on the next read. Output unity at or above threshold, otherwise zero. Require stored zero in both legs and reject final-only codes 255 and 32768. | D06,D42 |
| G | proposed | Give every S1–S96 row its irreversible file and line or explicit earlier stop before opening G. Keep unverified exits closed. Keep the seven behavior notes with native regressions and merge the canonical XAE rows before changing totals. Transfer from D04 r2 only by separate vote. | D06,D47 |

## EDIT-R

EDIT-R/PK-EDIT-R-r2.md L193–202

```text
|Decision|Choose|Alternative|Installed editor check|
|---|---|---|---|
|D19 and D44|Scoped evidence and strict whole candidate together|Reject every serial mismatch|F1 landing frequency and preservation of B|
|History|One shared stamp on moves, replacement and invalidation|Discover touched objects on restore|F2 and cost of unrelated undo cancellations|
|Release scopes|Owner, selection and explicit occurrences with four scoped kinds|Retain broad selectors and extra stamps|First workflow needing a withheld scope|
|PC bytes|Four full tiled layers capped by host budget|Fixed cap and withdraw six high-depth rows|F8 peak storage and precision|
|Job adoption|Count limits only|Add a timed refusal|Owner thread stalls at 4,096 writes|
|FC source|Strict Bin keepSourceIn with native metadata|Preserve previous labels|F11 offsets and metadata after reopen|
|Scope escape|Specific anonymous reason|Generic invalid edit|User recovery without hidden details|
|Ledger|32 conditional routes including direct PC057 C|Move C to gap if Actions required|Configured clipping sequence and reopened stack|
```

EDIT-R/RV2-PK-EDIT-R.md L37–42

```text
|1. Revision vocabulary|Accept. Freeze scoped operation evidence on the original checked revision and build the whole candidate on the current checked head. Discard any superseded candidate. A consumed Result advances its dependency stamp. Carry both vocabularies in the same D04 amendment.|
|2. History and scopes|Revise. Define the shared stamp trigger as any state-changing history restore, including branch/tree jumps by ID or index, plus whole-document replacement and external invalidation. Put the rule in D19 and D44 and leave no-op navigation unstamped. Keep the four scoped kinds and restricted scopes.|
|3. Ceilings, replacement and refusal|Accept the design. Label F8's 402,653,184 bytes as output tiles and separately as available overhead at the full cap. Show 805,306,368 total accepted and 805,306,369 refused, or refusal with host cap 805,306,367. Cite the native tile formula separately from the proposed checked arithmetic. Preserve F11 offline, clamp and unauthorized-member controls alongside the new metadata checks.|
|Row ledger|Accept. Independently reproduced 300 case IDs, 75 assigned, 52 surviving, 22 routed, 10 extra native and 43 gaps. PC057 C is conditional on one configured direct invocation. If Actions are required, there are 9 native and 44 gaps.|
|Replay outcomes|Revise F2. Add ID/index history navigation crossing an unrelated edit with an unchanged owner witness and a current-node control. All other paper outcomes reviewed are consistent with the cited rules.|
|Handoff and vote sheet|Revise the history decision to cover all effective restores. The existing typed marker entry still takes three source lines and adds no author-side choices. Keep conditional row credit and all installed qualification gates.|
```

EDIT-R/RV2-PK-EDIT-R.md L54–60

```text
The leads can retain the shared history stamp and its deliberate cost of discarding pending jobs on history
moves. The branch-jump requirement adds no stamp kind. The adapter owners still owe complete writer coverage,
authority and cancellation races, F8 peak retained bytes, F11 durable metadata and offsets, and the direct PC057 C
check before enabling Release 1 profiles. No save or runtime result was established.

Residual for the leads: require one shared stamp update on every effective history restore in D19 and D44,
explicitly cover EC history-tree jumps, preserve current-node no-ops, and add the F2 jump and no-op controls.
```

**Observed at the pins**

- EDIT-R · photocraft f488dbacd4bb crates/raster/src/lib.rs 
- EDIT-R · effectcraft 212e73e0a0af crates/engine/src/history.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V06 | decided | At P8 freeze scoped evidence on the original revision, build one strict candidate on the current checked head and discard superseded work. Advance dependency evidence on consumed Results. Restrict four scoped kinds to owner, selection and explicit occurrences. Use count limits for adoption, native Bin keepSourceIn and specific anonymous refusal reasons. | D44,D19 |
| F2 | proposed | Advance the shared stamp on every effective history restore including branch, ID and index jumps, whole replacement or external invalidation. Keep it for current-node navigation. Jump over an unrelated edit with unchanged owner and refuse the pending job. Allow the no-op control. | D44,D19,D04 |
| F8–11 | proposed | Charge all retained bytes. Four tiled layers permit 805,306,368 B subject to the host limit, including 402,653,184 B output and at most as much overhead. Refuse one byte more. Preserve offline, clamp, unauthorized mate and metadata controls. Count 22 routes plus ten native only if PC057 C works directly, else nine native and 44 gaps. | D44 |

## PEER-R

PEER-R/PK-PEER-R-r2.md L273–284

```text
| Vote | Decision | Chosen | Alternative | Only an installed-editor run settles |
|---|---|---|---|---|
| V1 | Lost optional peer | Guest receives `None`; host shows repair badge | Host bypass | Preview/export fallback and badge on normal routes |
| V2 | Cycle from native edit | Land edit; break newest bindings until acyclic | Refuse edit | Drag, save/reopen and undo across actual native scopes |
| V3 | `sample = Exact` | Defer; launch with hold | Ship exact sampling witnesses and refusal | Whether witnessed cross-cadence cases require exactness |
| V4 | Shared demand cancel | Keep live leases, transfer charge; last cancel closes demand | Cancel with admitting ticket | F-B4 work count, authority and reclamation under scrubbing |
| V5 | Work key | Normalize to admitted producer granularity | Key by raw reader tile | F-B6 producer calls and frame lifetime at UHD |
| V6 | Hops | 8 image hops, record support separately charged (count) | 9 for EC parity, or include record edges | Policy is a vote; installed proof establishes actual enforcement |
| V7 | Demand cap | Keep 24 launch limit (count) pending a sufficient work reservation | Rely solely on the reservation | Fan-out reservation and peak work/bytes under load |
| V8 | Computing at export | Retain proposed 5 s preflight budget with recheck (estimate) | Immediate named refusal per D06 r3 | Retrack completion, cancellation and clean writer exit across hosts |
| V9 | Oversized PC peer | Refuse before isolated render | Forward native empty buffer | F-B7 diagnostics and zero native calls |
| V10 | r2 base | Later w5 writer copy with verified membership | Reviewed cur copy with fixes reapplied | Paper decision |
```

PEER-R/RV2-PK-PEER-R.md L22–38

```text
1. **Export wait should go (N4, wrong on determinism).** The 5 s wait (r3:211–214) makes the same document export or
   refuse depending on machine load. D06 r3 (:176–177), PK-CASES-AE (AE006, :303) and base D22 §4.8 (:309) all
   refuse at once. Recommend immediate named refusal plus a user-side "Export when ready" that re-runs preflight;
   fixture F-EXP in m3. This removes a timer and an in-export recapture.
2. **Backing reservation has no owner after the admitting root retires (N2, wrong).** r3:119–122 moves the *work
   charge* to the oldest joiner but not the reservation; a free-on-retire root lets the next root overcommit by m.
   Fix: move the reservation with the charge; with no live joiner, hold it on a host retiring account under the
   global cap until work retires. Fixture F-N2.
3. **Shared full-frame result dies with the plan that admitted it (N3, wrong on work).** r3:112–113 releases at plan
   retire; a second plan on the same key re-renders 132,710,400 B (arithmetic). Fix: live while any holding plan
   lives. Fixture F-N3 (producer calls = 1).
4. **Redo after repick is undefined (N1, wrong only if picks bypass native undo).** Add: "Pick, repick and Clear are
   native undoable edits; redo re-runs the repair." Fixture F-N1.
5. **Replay (count 3):** change 1 closed; change 2 closed for key and charge, open on reservation owner (= 2, 3);
   change 3 closed in words only: amendments drafted, none applied, no assembled D46 r3, copy (V10) unpicked.
6. **Paper checks:** 9 cites opened (count): 8 exact; B2's `color.rs:268` reads the track below (`idx - 1`), so
   "native lookup would recurse" is wrong in words. 17 numbers recomputed, all right (arithmetic, m2).
```

PEER-R/RV2-PK-PEER-R.md L43–61

```text
|---|---|---|
| Closed 1 · One optional-input path (r3:68–93) | Accept with one line | Add N1 sentence after r3:85. |
| Launch sampling (r3:95–102) | Accept | |
| Closed 2 · Canonical work (r3:104–114) | Revise | r3:112–113: "release the result when the last admitted plan holding it retires." |
| Closed 2 · Settlement (r3:116–123) | Revise | r3:119–122: "transfer the work charge and the backing reservation to the oldest live joiner's root; with none, hold it on the host retiring account under the global cap until work retires." |
| Hops and caps (r3:125–140) | Accept | |
| Work rows (r3:142–146) | Accept | |
| Closed 3 · Sources and coverage (r3:148–181) | Accept | |
| Amendment text, D04 §1 / §§3.2–3.3 / D13br3 (r3:185–198, 219–222) | Accept as text | Leads apply; assemble one D46 r3 file. |
| Amendment text, D22 export (r3:211–217) | Revise | Replace with m3 rule (immediate refusal, "Export when ready"); keep r3:215–217 on §5/§6.1. |
| Export disagreement (r3:224–226) | Revise | Delete; settled by finding 1. |
| Replay table (r3:238–251) | Accept with one edit | B2: drop the `color.rs:268` recursion clause. |
| Vote sheet (r3:263–276) | Revise | V4 gains the reservation owner; V8 flips; add V11 (redo). |

## Three required changes

1. Export: immediate named refusal with "Export when ready" (m3 rule and F-EXP) in D46 and D22; D06 r3 already agrees.
2. Shared demand: reservation follows the charge (N2) and shared frame results live to the last holding plan (N3),
   with F-N2 and F-N3.
```

PEER-R/RV2-PK-PEER-R.md L69–81

```text
| # | Decision | Chosen | Alternative | Only an installed-editor run settles |
|---|---|---|---|---|
| V1 | Lost optional peer | Guest gets `None`, badge kept | Host bypass | Badge read in export |
| V2 | Cycle from native edit | Land edit; break newest binding until acyclic | Refuse edit | Frequency on real timelines |
| V3 | `sample = Exact` | Defer; hold only | Ship witnesses | Whether any case needs exactness |
| V4 | Shared demand on cancel | Charge **and reservation** to oldest live joiner; retiring account if none | Cancel with admitting ticket | F-N2 peak under scrubbing |
| V5 | Work key | Admitted producer granularity; result lives to last holding plan | Raw tile key; per-plan release | F-B6/F-N3 producer calls (expect 1) |
| V6 | Hops | 8 image hops; records not counted | 9 (EC parity) | None; policy |
| V7 | 24-demand cap | Keep until a work reservation bounds fan-out | Remove | Peak with 3-ary depth-8 graphs |
| V8 | Pending support at export | **Immediate named refusal + "Export when ready"** | 5 s wait then refuse | F-EXP wording and user acceptance |
| V9 | PC oversize peer | Refuse before `render_layer` | Native empty buffer | F-B7 zero native calls |
| V10 | Base copy | w5 D46 r2 + this delta, assembled | cur copy with fixes | None |
| V11 | Binding picks and undo | Native undoable edits; redo re-runs repair | Plugin-side store, replayed victim | F-N1 redo state |
```

**Observed at the pins**

- PEER-R · filmcraft 9a5b06ca4b9f crates/render/src/vfx/color.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V1–3 | proposed | After the peer gate, empty or cleared optional picks give guest None without a badge. Lost optional picks retain the pick and show repair with guest None in preview and export. Lost required picks refuse. Break the newest binding until acyclic after native edits. Offer Hold only. | D46,D22,D28 |
| V4–7 | proposed | Key by admitted producer granularity. Move charge and backing reservation to the oldest live joiner or hold both on the host retiring account under the global cap until retirement. Release shared results after the last holding plan. Keep eight image hops excluding records and 24 demands. Require one producer call across cancellation. | D46,D13b |
| V8–9 | proposed | Refuse export immediately on Computing or unavailable consumed support, naming placement, record and first affected support. Keep eligible ranges independent. Export when ready runs fresh preflight after commit. Refuse oversized PC peers before render_layer. | D46,D22,D28 |
| V10–11 | proposed | Assemble the reviewed worker D46 r2 plus delta and contract amendments. Pick, repick and Clear are native undoable edits. Redo reruns repair. B2 reads the track below at idx minus one. Remove the recursion claim and five-second wait. | D46,D04 |

## GEN-R

GEN-R/PK-GEN-R-r2.md L248–254

```text
| Decision | Choose | Alternative | Installed-editor check still owed |
|---|---|---|---|
| Adoption | Reuse the exact-pin D47 terminal for direct Keep first. | Qualify choice and cache-to-authored conversion in the same release. | Warm/miss revocation and pin swap; authorized native playback after uninstall. |
| Durable edit and retry | Resolve one T under a per-document recovery gate with edit and custody bound in the decision. | A generic journal with the same guarantees and wider editor integration. | Ambiguous sync, repeat Keep, racing Cancel/revoke and two restarts; one Undo or definite abort and reclaim. |
| Fixed route profiles | One reviewed clip profile in EC and FC, exact compatible PC still, conditional WAV, one submit call. | Widen signal and target modes in the first proof. | Native reference timing/color, alpha/sample accuracy, float impulse and independent peak resource checks. |
| Storage and portability | Project-adjacent clips and embedded PC still; preserve leases and exact Relink; defer Collect and managed deletion. | Qualify override roots, atomic Collect and closed-custody deletion at launch. | Normal and recovery modes, intact-tree move, absent originals, shared Save As, Undo and relink, reservation and cleanup failure. |
| Coverage | Zero full; retain original service denials and list offline hand-offs as proposed. | Expand the shortlist in a separate case audit. | Independent producer and native hand-off, full per-case checks and unchanged document on service refusal. |
```

GEN-R/RV2-PK-GEN-R.md L89–99

```text
Four new walks yield two same, two refused and zero wrong (counts). No further design change required
for this vote. Accept means the stated rule gives a deciding test. The leads still own acceptance.

| Delta lines | Verdict | First-release owner and remaining work |
|---|---|---|
| 24–52 scope, closure and adoption | Accept | Kit checks fresh direct authority on warm and missed reads and playback after uninstall. |
| 54–106 decision and custody | Accept | Runtime and editors must demonstrate authoritative durability, cross-process exclusion and charge retention. |
| 108–158 profiles and evidence | Accept | Editors must fix numeric codec tolerances before testing and qualify each admitted save mode and resource limit. |
| 160–185 author example | Accept | SDK owner checks the binding and late failure handling. Keep the tick qualifier separate from Bars. |
| 187–217 screen | Accept | Crosswalk owners retain L-017/018/019/050 gates. No offline substitution earns service credit. |
| 219–247 replay and votes | Accept for the requested changes | Keep r2:261 crash points alongside amended C during qualification, especially durable commit before swap. |
```

GEN-R/RV2-PK-GEN-R.md L103–108

```text
| Decision | Choose | Alternative | Installed-editor evidence owed |
|---|---|---|---|
| Retry | One durable T and document gate | Wider native transaction journal | Interrupt commit and abort sync, reopen twice and retry after Undo. |
| Route | Saved adjacent EC/FC clip or compatible embedded PC still | Add broader targets and Collect now | Decode ticks and color, move tree, reopen, relink, compare native alpha and qualify WAV separately. |
| SDK | One bounded direct submission | Expose placement and choice | Verify slice expiry, peak charges and no offer on late failure. |
| Credit | Zero full and distinct offline proposals | Expand the screen after complete checks | Observe service denial without edits and independently prove native custody. |
```

**Observed at the pins**

- GEN-R · photocraft f488dbacd4bb crates/engine-core/src/cmd/edit_cmds.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| Custody | proposed | After its separate gate use one bounded direct submission and exact authorized Keep. Reuse one durable transaction across every retry of the same Keep, including restart. Reserve backing, journal and recovery writes before the final fence. Unknown sync keeps the gate and charge across processes. Interrupt abort and commit before swap, reopen twice and require one edit and Undo on commit or none on confirmed absence. | D43,D47 |
| Profiles | proposed | Qualify project-adjacent EC and FC clips or compatible embedded PC straight RGBA8 without conversion. Verify digest, decoded marks, leases, exact Relink and reopen. Hold WAV until both readers pass mono float impulses. Defer Collect and managed deletion. Keep Bars separate from tick qualification. No Files or source Read for Bars and no service credit for offline proposals. | D43 |
| Codec | needs design | What numeric decoded-error tolerance qualifies the MOV profile on each reader? Withhold that profile until specified and measured. | D43 |
| Replay | proposed | Verify fresh destination authority on warm and cold adoption. After authorized Keep playback survives uninstall. Reject reordered pictures 0,2,1 with correct times and digest as well as an overlong slice despite spare storage. Retry after Undo must preserve Undo. | D43 |

## SIG-R

SIG-R/PK-SIG-R-r2.md L174–182

```text
| Decision | Choose | Alternative | Installed-editor check |
|---|---|---|---|
| Step 4 and B3 | Preserve hidden colour for stored zero → zero | Clear changed tails | PC reload and alpha reveal |
| Positive low alpha | Keep rounded result and inspect count | Suppress small edits by tolerance | Stored codes, count and visible impact |
| B2 and C4 | One matching document choice, reconfirm on copy or changed interpretation/finish | Per placement | Undo, copy, stale render and actual click burden |
| B6 | 0/214 conditional, 86 excluded | All-case denominator | Actual offers and refusals by route |
| S1 | Printed native rectangle, explicit mapping or refusal | Infer extent from ink | Run seam and padded transplant |
| G2 cost | Report peak by live planes and schedule | Sweeps alone | Trace actual overlap and staging |
| Snapshot and G1 | Correct locators, 18 concepts | Raw offsets and folded validity | No runtime check for locators, observe first-author errors |
```

SIG-R/RV2-PK-SIG-R.md L20–28

```text
All three required changes are **closed** in the r2 delta: 3 closed, 0 open, 0 closed in words only (count).
Every number recomputes: zero-alpha fixture alpha .00019624, S1 .15924113 / .09658463, all nine G2 peak rows,
the 214 / 86 / 151 counts with cases loaded as a set (300 unique ids), and 14/14 locators exact at the cur lines.
AM1 itself is unchanged (still 3eba7347...): the delta must be applied and re-digested before the vote.

## Strongest counterexample

A guest returns associated (.001,0,0,0) over hidden PC paint (200,0). "Invalid associated output" is undefined in
AM1 and D42. If it counts as valid, PC keeps (200,0) and drops the light while FC stores it: editors diverge.
```

SIG-R/RV2-PK-SIG-R.md L34–35

```text
| Step 4 and B3 (hidden paint) | **Accept with one sentence** | Add: "Associated output with alpha 0 and any nonzero colour channel is invalid." Fixture: refused in EC, FC, PC |
| B2 offer and C4 scope | **Accept with wording** | Print and key reconfirmation on effective EC Working Gamma ("2.2 (stored 2.3)"); define "source consent" as a copy source's acceptance |
```

SIG-R/RV2-PK-SIG-R.md L49–50

```text
**Ready for a two-lead vote** once the delta is applied to AM1 with the two wording residuals above. Neither adds a
mechanism. Exact residual if not applied: the undefined "invalid associated output" (break 1).
```

SIG-R/RV2-PK-SIG-R.md L54–61

```text
| Decision | Chosen | Alternative | Only an installed-editor run can settle |
|---|---|---|---|
| Hidden paint at zero alpha | Preserve when stored alpha 0 before and after | Store black | PC save, reopen, raise alpha |
| Light at zero alpha | Invalid, refuse | Valid, editor-dependent | none (rule) |
| Confirmation scope | Per document, reconfirm on copy or effective change | Per placement | real click burden |
| EC Gamma in offer | Effective value, stored value in brackets | Stored value | none |
| B6 | 0/214 by definition, 86 excluded | 0/300 | actual offers and refusals by route |
| S1 and G2 | Accept as printed | Ink-inferred extent; sweeps only | seam run; real allocation overlap |
```

**Observed at the pins**

- SIG-R · effectcraft 212e73e0a0af crates/project/src/settings.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| B2–3 | proposed | Use PhotoCraft’s resolved document profile. Print effective EC Gamma with the stored value when different, for example 2.2 (stored 2.3). Key binding on effective settings. Reject any nonzero associated colour at zero alpha before masks or shortcuts. Preserve native Image colour when stored alpha stays zero. Inspect positive low-alpha rounding separately. | D42,AM1 |
| C4 | owner | Choose confirmation per matching document finish or per placement. Recommend visible document reuse with fresh choice on effective signal or finish change. A copy never imports the source document's acceptance. | D42,AM1 |
| B6,S1,G2 | proposed | Count zero colour refusals only among 214 assumed eligible and accepted cases, excluding 86. Print native rectangle and mapping or refuse. Report peak live planes by schedule. Correct joint locators, count 18 lifecycle concepts and apply and rehash the merged amendment before vote. | D41,D42,AM1 |
| Identity | proposed | Copy all original words for canonical identity. Store black for newly transparent pixels. Reveal hidden red after reopen for (200,0) with the positive .001 tail and require black from (200,1). Keep hidden colour inaccessible to Image. Verify actual next reads before publication. | D42,AM1 |

## OWNER

OWNER/PK-OWNER-r2.md L155–166

```text
| Decision | Chosen | Alternative | Only a run in an installed editor could settle |
|---|---|---|---|
| Circulation | Send r2 to the owner after the two-lead vote | Hold for another review | — |
| OD-35 | One fixed baking rule; ask only about a badged view; default clear | Badged view while missing (b) | Warm and purged Rasterize, Convert to Layers and ORA export refuse after revocation |
| OD-31 | Interpretation first, host rounding, artist accepts once, no author opt-out | Keep author opt-out (R42) | 3 menu clicks + OK = 4 if the choice is in the OK dialog, 5 if separate; identity changes 0 words (target) |
| OD-5 | Keep guarded Wasmtime; placement after X1, editor proposed | Commit placement now | Signed macOS startup and recovery with the engine in each placement |
| OD-3 | Keep every shipped version and pinned revision; new placements bind newest | Fixed support window; defer | — |
| OD-20 | Local enabled consent on that machine and profile | Refuse all windowless runs | A project copied to a second profile refuses by name |
| OD-8, OD-24 | Licence row and cap row apart; separate files and fixed pool stated | One combined custody row | Load memory of the three default models; 2 GB/s hashing is an estimate, unmeasured (D48:333) |
| OD-32 | Whole D43 r2 trial or defer | Per-item choices | Profile round trips, out-of-space and floor behaviour |
| Unsafe shortcuts | Removed from options | Keep for completeness | — |
| Remove rather than add | No new row, mechanism or permission; author lines +0 | — | — |
```

OWNER/RV2-PK-OWNER.md L31–33

```text
cur/R40b-validity-r2-replay.md:214–217,232 and cur/D47-output-routes.md:66,70,72,316–318,365–366 agree.
OD-17(a) still clears the missing part regardless of OD-35(b). Give OD-35 sole control of that display.
Correct r2:82–83 to D47:66,70,72. An explicit undoable bypass must produce a new request.
```

OWNER/RV2-PK-OWNER.md L41–43

```text
OD-5(c) explicitly reopens the engine decision. OD-36(b) should say scope reopening, never current authority.
r2:16,58,69 lists changes but omits that both model choices replace P9 deferral. Restore that phrase
from cur/OD2-decision-sheet-check.md:213,225. OD-13 and OD-20 do identify previously absent defaults.
```

OWNER/RV2-PK-OWNER.md L47–63

```text
r2:42,149. Accept refusal of M1 item 3.3 as a proposed simplification. R42 allows an opt-out.
w5/PK-EC/PK-EC-final.md:77 removes it. w5/PK-SIG-R/PK-SIG-R-final.md:77 rejects mandatory permission,
which alone does not settle an optional veto. Amend r2:19,124. No new author lines or permission.
cur/R42-signal-identity-review.md:62,214–217 and cur/R08c-d08r3-recheck.md:139–144,234–237 support
interpretation first and one visible acceptance. Count 3 menu clicks + OK = 4, plus a separate choice = 5.
Identity target 0 changed words. Bind mask mixing even on float routes in the signal contract.

r2:46,58,69,71. Defaults work. OD-3(b) names no duration, OD-8(b) admits code-only weights,
OD-26(b,c) skip the responsibility condition and local implementation lacks an answer.
See cur/R41-host-operations-review.md:183,193, cur/D48-model-custody.md:186–187,293–296,319–335
and cur/OD2-decision-sheet-check.md:43. Arithmetic 7 + 1 = 8 proposed IDs and 2 + 2 + 35 = 39 rows.
r2:73–76. Anchor acceptance to cur/D43-generated-media-r2.md:133–136,274–276, including qualified readers,
mono float PCM WAV, and staging across the pool and per volume. Job 4 GiB, document 3 × 4 = 12 GiB,
staging 4 × 4 = 16 GiB. Apply max(8 GiB, ceil(capacity bytes / 20)) after reservations on each volume.
r2:51,57,60–61,72. Web fallback and gated automation stated. Cite OD2:75–78 for OD-34.
Paper arithmetic 12 + 18 + 0 = 30 of 600. OD-30(c) still lacks the user cost flagged by OD2:47.
Phase labels are acceptable in the blocking column. Hashing speed remains an estimate.
```

OWNER/RV2-PK-OWNER.md L89–105

```text
| 36 | Revise | Line 39. Replace (b) with “reopen future download policy separately”. Local files only this run under every answer. |
| 31 | Accept row, revise attribution | Line 42. Keep host offer and artist choice. Credit only PK-EC with explicitly dropping the veto. |
| 5, 20 | Accept | Lines 43,66. Engine reopening is explicit. Local consent alone cannot enable a disabled build. |
| 17 | Revise | Line 44. “Stop by name. OD-35 governs missing-build display. Explicit undoable bypass creates a visibly marked new request.” |
| 35 | Accept conditional on OD-17 | Line 52. Keep clear as default. Only absence can qualify for badged history. |
| 3 | Revise | Line 46. Remove (b) or require a duration and hold P3 until supplied. Keep newest binding for new placements. |
| 34, 7, 12, 13 | Accept rows | Lines 51,57,60–61. Correct OD-34 source as above. |
| 8 | Revise | Line 58. Remove (b) or mark it as reopening policy with weights held pending an explicit grant. State prior deferral. |
| 24 | Accept row, revise summary | Line 69. State that a proposed file cap replaces P9 deferral without growing the pool. |
| 26 | Revise | Line 71. Put qualification and all responsibility checks before every choice. Add local implementation or drop it from the question. |
| 30 | Revise | Line 72. Runner adds a block of delay. In-editor work shares the audio deadline and risks dropouts. See cur/OD1-owner-decisions.md:382–391. |
| 32 | Revise | Lines 73–76. Say “trial to qualify, D43 r2 limits apply in full”. Require both readers for mono float PCM WAV. |

**Hold the two-lead vote.** RC1 delivery is closed, display precedence open. RC2 authority is closed,
provenance open. RC3 is closed in words only for nondefault answers. The refused veto is defensible.
The writer should apply the edits and replay attempts 1 and 4 before circulation. No new SDK concept needed.
This review establishes neither performance nor actual editor enforcement, licence sufficiency or owner approval.
```

OWNER/RV2-PK-OWNER.md L109–117

```text
| Decision | Recommend | Alternative | Installed editor check still owed |
|---|---|---|---|
| Circulation | Hold for edits | Vote now | None for text |
| PhotoCraft P2 and public S1 | OD-35 alone governs display, default clear | Remove historical view | Missing then revoked A, compare display, Rasterize, unpack and ORA |
| P0 and public S1 | X1 before placement, enabled local consent | Separate runner now, refuse all headless work | Signed recovery and disabled same-profile job |
| Integer return | Host offers, artist accepts, omit veto | Keep optional veto | Partial selection, identity words and click count |
| P3 | Retain pins and bind newest on creation | Defer pending a support term | Reopen old and new placements together |
| P9 models and codecs | Explicit weight grants and qualified directions under all answers | Defer | Pool admission and read-only codec refusing write |
| P9 media and audio | Qualify bounded profiles, offline audio | Defer media, qualify live runner | Reader round trips, reservation rollback and callback timing |
```

**Observed at the pins**

- OWNER · photocraft f488dbacd4bb crates/engine-core/src/cmd/extra_cmds.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| RC1 | proposed | OD-17 stops by name. Explicit undoable bypass creates a visibly marked new request. OD-35 alone describes missing-build display and must say clear under V06. Any historical option is a future reopening. Require authorized current exact adoption for baking and delivery, warm or cold. Cite D47 lines 66, 70 and 72. | OD1,OD2 |
| RC2 | proposed | Silence authorizes nothing. OD-36(b) may reopen future download policy separately. Keep local files only. Require local enablement and consent for otherwise eligible work. Cite OD2 lines 75–78 for OD-34. Delegate only O5, O6, O9, O10 and O17 by explicit request. O7 remains pending. | OD1,OD2 |
| RC3 | proposed | OD-31 shows interpretation before finish and binds selection even on float. Only PK-EC explicitly removed the author veto. OD-8 and OD-24 replace prior deferral as proposals only. Require explicit weight grants under every option, separate files and unchanged pool. Drop code-only grants. | OD1,OD2 |
| RC3 | proposed | For OD-26 qualify each platform and direction and assign implementation, licence, patent and bundling responsibilities before any choice of host, vetted vendor or local implementation. Otherwise withhold. OD-30 is future-only. A runner adds a block of delay and in-editor processing risks deadline dropouts. | OD1,OD2 |
| OD-32 | proposed | Offer a trial to qualify ProRes LT MOV and compatible embedded PC stills under all D43 bounds. Require both WAV readers. Limit job to 4 GiB, document to 12 GiB and staging pool to 16 GiB. After reservations retain at least max(8 GiB, ceil(volume bytes / 20)) per volume. Omit Collect and deletion from the trial. | OD1,D43 |
| OD-3 | owner | Retain shipped readers and pinned revisions, binding newest only on creation, or specify a support duration before P3. Hold P3 for any finite window without a term. A future protected format decision grants no first-release schema bump. | OD1,OD2 |
| Circulation | owner | Hold circulation for countersignature and corrected combined answers. Retain the other owner questions with their costs as choices only. Place guarded Wasmtime after signed X1 evidence. A different engine reopens policy. No live audio, web tier, automatic ID binding or partial publication enters this release through a default. | OD1,OD2 |

## SURFACE

SURFACE/PK-SURFACE-r2.md L173–185

```text
|Decision|Choose|Alternative|Installed-editor check|
|---|---|---|---|
|Glow|Save sigma only, crop, Halo, full denominator|D04 radius/3 with growth|Impulse, strip, tile seam, half preview and reload|
|Draft controls|Replace example outright|Add migration|None, unshipped draft|
|Hidden paint|Preserve stored zero → zero, reject invalid associated light|Identity-only bypass|PC reveal and control, invalid result across editors|
|Colour choice|Matching document and effective Gamma|Per placement and stored Gamma|Undo, copy, depth switch and clicks|
|Budget|10 introductory names, 18 lifecycle concepts or 20 split|Fold validity into Halo for 17|Blind author walk through installed use|
|Phases|P6 unary, P8 structured, others gated|Unphased page|None for schedule, exercise actual offered entries|
|Revocation|Denied with receipt cause|Outcome.Revoked|Revoke before handoff and inspect history and receipt|
|Lost peer|Typed refusal|D46 optional bypass or silent None|Delete, reorder, retime, re-pick and export|
|Graph and inputs|Closed recipe, explicit node or plan, one Inputs derive|Guest fallback and parallel Ports|Unsupported branch, peer stage and copy cost|
|Writes|Stateless proposal, separate Edit, host settles|Public commit ticket|PC121 conflict and one-step undo|
|Advanced work|Family templates|Universal callback|Split dabs, cues, audio reset and cancelled media adoption|
```

SURFACE/PK-SURFACE-r2.md L162–169

```text
Kit and guide owners replace the D04 example together and reconcile peer loss with D46 before that gate.
Signal owners apply and re-digest AM1 with both RV2 wording edits and check the O3 denominator.
Adapters verify actual next reads before P6. EC quantizes after apply at
plugins-effectcraft/crates/render/src/pipeline.rs:964–968. FC skips tiny alpha in straight mapping at
plugins-filmcraft/crates/render/src/image.rs:196–213. PC rounds at
plugins-photocraft/crates/raster/src/lib.rs:490–499.
These observations do not qualify routes. Placement, reload, clicks, performance and memory remain unverified.
Keep D28-O1 open for actual recipe witnesses. No editor or product coverage credit.
```

SURFACE/RV2-PK-SURFACE.md L51–67

```text
|One-page phase table and removals|Accept phase placement. Revise Read more.|Distinguish explicit empty after Clear, broken optional with guest None and a repair badge, and broken required with named refusal. Defer peer offers to their gate.|
|First picture, count, signal and hidden colour|Accept|Keep the AM1 example and both alpha-code controls. Exact operation words and installed write behavior still need fixtures.|
|M1 census and M2 collisions|Revise|Replace “never-bound” and hard refusal on optional loss with the same three states. Index Computing and the separate export refusal at the peer gate.|
|M3 minimum and release boundary|Accept|Keep one Inputs derive and native selection. No additional author spelling is needed for fallback or for preflight.|
|Naming and PC074 locator|Accept for vote|Preserve Denied plus receipt cause versus Outcome.Revoked. Keep PC074's tick limitation visible.|
|M4 and final peer fixture, replay row 5, and closure claim|Revise|Use the Clear, lost optional and lost required controls. Add the hold/preflight fixture or reference F-EXP and apply it to selected held support. Update the claimed closure and replay count after the new fixtures.|
|Handoff and vote sheet|Revise|Name the surface and D46/D22 owners for the same optional-loss and export rules. Replace the combined lost-peer row with the two decisions below.|

The deciding export text is: “Preflight immediately refuses if consumed record support is Computing or its
producer is unavailable. Name the placement, record and first affected support. Independently eligible support
can proceed. ‘Export when ready’ starts a fresh preflight after commit.” An otherwise live peer with an admission
failure retains its named failure. Optional fallback concerns empty or broken bindings. A change during evaluation
still invalidates the previous work.

No installed placement, writer, reload, undo or scheduler behavior was verified. The paper count describes the
guide. The binary32 denominator difference at revised final:109–111 stays with the signal owner before operation
freeze. It does not change this fixture's output alpha code. Keep D28-O1 open.
```

SURFACE/RV2-PK-SURFACE.md L71–82

```text
|Decision|Choose|Alternative|Installed-editor check|
|---|---|---|---|
|Glow and draft replacement|Saved sigma, cropped Halo, full denominator. Replace the draft source.|Radius divided by three, grown output, migration.|Impulse, strip, split tiles, half preview and next-read words.|
|Hidden paint|Stored zero to zero preserves native colour. Validate before shortcuts.|Identity-only preservation or mask before validation.|Reveal PC paint after reopen and refuse the invalid sample with zero mask.|
|Colour choice|One matching document choice keyed on effective Gamma and finish.|Per placement or reuse across copied documents.|Copy, undo, change Gamma and confirm displayed reuse.|
|Author budget|10 names for the first expression and Image, 18 lifecycle concepts, 20 with the two splits.|Combine Halo and validity for 17.|Blind author walk through installation.|
|Release phases|P6 unary raster, P8 structured edits, remaining families gated.|Unphased guide.|Compare offered entries with the intended release scope.|
|Revocation|Denied plus revocation cause in the receipt.|Outcome.Revoked.|Revoke before handoff and inspect receipt and history.|
|Optional and required peers|Clear gives None without a badge. Lost optional gives guest None in preview and export, with repair badge and retained pick. Lost required refuses.|Surface's hard refusal for optional loss, or D46 r2 host bypass.|Observe red fallback versus green bypass and stale blue. Check Clear, delete, reopen, and re-pick.|
|Pending or unavailable consumed support|Immediate named export refusal and fresh “Export when ready” preflight.|Wait in export, substitute stale support, or use optional fallback for Computing.|Latch producer, inspect zero writer admissions, export eligible range, retry and compare cold output.|
|Graph and writes|Closed recipe or explicit node/plan. One Inputs derive. Stateless proposals, separate Edit, host settlement.|Runtime guest fallback, parallel Ports, or guest commit ticket.|Inspect unsupported route and exercise PC121 conflict and one-step undo.|
|Advanced families|Qualified family templates.|Universal callback.|Exercise split dabs, cues, audio reset and cancelled media adoption.|
```

**Observed at the pins**

- SURFACE · photocraft f488dbacd4bb crates/raster/src/lib.rs 

| Line | State | Replacement or hold | Next revision |
|---|---|---|---|
| V04–06 | decided | Show Freeze, Bound, Run and Hand off over seven host gates. P6 is unary raster. P8 adds structured edits. Offer advanced family templates only at their gates. Derive six permission families and check scope at each use. | D28,D04 |
| Glow | proposed | Replace the draft outright with saved sigma, cropped Halo, clear exterior and full denominator. Preserve hidden words after validation. Count ten introductory names and 18 lifecycle concepts or 20 with splits. Use one Inputs derive, a closed recipe or explicit node or plan and no silent fallback. Keep proposals stateless, Edit separate and settlement native. Record Denied with a revocation cause. | D28,D41 |
| Peer | proposed | Update Read more, census, replay 5 and both vote rows to use V1 and V8 above. Expect red without badge after Clear, red with repair on optional loss, never green bypass or stale blue, and refusal on required loss. Hold sample 40 pending outside the query instant and expect zero writer admissions until fresh preflight matches cold output. Retain PC074's tick limit. Record the prior two wrong walks until rerun. | D28,D46,D22 |
| O3 | proposed | Fold 145 rounded weights from −72 to 72 in binary32 for sigma 24, normalizing before multiplication. Expect D = 60.00752258300781 and offset-20 alpha ≈ 0.0001962420. Keep D28-O1 open for independent recipe witnesses, including impulse, strip, split tiles, half preview and reload. | D28,D41 |
