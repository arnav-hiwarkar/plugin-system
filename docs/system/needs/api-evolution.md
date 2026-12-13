13 December 2026

This is research for the design, not a plan of record. Start with [the spine](../00-spine.md).

# How a plugin survives a changing host

The expensive failure is a project that opens, plays and saves a different result. A missing control is easier to find.
Make three promises separately. Tell authors which sources still build. Tell users which installed bytes can run here.
Keep the work readable and safe to save after both promises end.

For 22 apps, keep the proof small. Freeze one example of each distinct published contract and its result.
Keep the original reader as well. Compare each release with those examples and the last offer for each target.
Spend app time on changed routes and shared boundaries. Never regenerate yesterday's expected result with today's code.

## Three gaps to close first

1. A regenerated offer does not prove what a released reader accepts. Keep old readers and date every promise.
2. A stable permission name can hide a wider effect after a host update. Keep the disclosure and the old scope.
3. Placement upgrades have a precise contract. Private indexes and licence rollover need equally clear outcomes
   when two releases share one installation.

## Evidence and limits

The first 17 cases concern hosts and their plugins. The last two concern shared formats and toolchains.
Each source line covers the case immediately above it. Dates on source lines are access dates.
A policy announced for a future release is a proposal by its publisher. A support page describes its stated scope.
Neither proves that every installed copy works. Unverified means the cited record did not establish the claim.
Where a publisher reports a correction or a lesson, it appears in the case. Other recommendations here are mine.

### 01. Chrome changed the extension manifest and the execution model

Chrome wanted to reduce exposure to unreviewed code and the cost of intercepting traffic. V3 excluded remote code
and moved ordinary blocking rules toward declarations. The team paused the transition after developer feedback.
It raised filtering limits and published revised dates. Warnings began on pre-release channels in June 2024.
By July 2025 ordinary users on 138 could no longer turn V2 back on. Policy could extend use through 138.
Chrome lists store removal on 31 August 2026. A surviving installation on an eligible old build could no longer
be updated or reinstalled from there. Store availability and execution ended at different times.

Read 13 December 2026 · [Rationale](https://developer.chrome.com/docs/extensions/develop/migrate/what-is-mv3/) · [Pause and changes](https://developer.chrome.com/blog/resuming-the-transition-to-mv3) · [Timeline](https://developer.chrome.com/docs/extensions/develop/migrate/mv2-deprecation-timeline)

### 02. Firefox replaced legacy add-ons

Mozilla announced the move in 2015 to ease cross-browser development while changing to multiple processes.
Some authors had to rewrite their add-ons. Firefox 57 cut over. Extended Support Release 52 kept the old route.
An early post put the end in August 2018. The later notice put the end of supported use at 5 September 2018.
ESR 60 offered no override. Listings were to disappear in October. A port under the old listing could still
reach existing users as an update. An unchanged identity helped distribution even after the runtime changed.

Read 13 December 2026 · [Announcement](https://blog.mozilla.org/addons/2015/08/21/the-future-of-developing-firefox-add-ons/) · [Release channels](https://blog.mozilla.org/addons/2017/10/03/legacy-add-on-support-on-firefox-esr/) · [Later notice](https://blog.mozilla.org/addons/2018/08/21/timeline-for-disabling-legacy-firefox-add-ons/)

### 03. Firefox kept both manifest generations

Mozilla's February 2025 position kept V2 alongside V3 and both blocking and declarative filtering.
It wanted users to retain choices in content filtering. Its Firefox 128 developer update describes deliberately
bringing features back to V2 so authors could migrate in steps. It also describes the Android permission UI
that completed support there. The same manifest generation did not imply the same filtering tools in Chrome.
A Firefox V2 cutoff and a general loss of those blockers are unverified.

Read 13 December 2026 · [Policy](https://blog.mozilla.org/en/firefox/firefox-manifest-v3-adblockers/) · [Firefox 128 changes](https://blog.mozilla.org/addons/2024/07/10/manifest-v3-updates-landed-in-firefox-128/)

### 04. Office separated installation from feature use

Microsoft groups APIs into requirement sets because platforms and installed releases differ. Excel's table lists
web, desktop and iPad separately. For example, ExcelApiDesktop 1.1 is unavailable on the web. A runtime check can
guard extra work. A manifest condition can prevent installation or hide just one feature.
Microsoft documents a trap. Requiring both Outlook mail and Excel capabilities globally excludes every client.
Its remedy moves those checks to the relevant features. Earlier clients can use the subset they satisfy.
A universal support duration is unverified.

Read 13 December 2026 · [Version guidance](https://learn.microsoft.com/en-us/office/dev/add-ins/develop/office-versions-and-requirement-sets) · [Excel matrix](https://learn.microsoft.com/en-us/office/dev/add-ins/reference/requirement-sets/excel-api-requirement-sets) · [Cross-app example](https://learn.microsoft.com/en-us/office/dev/add-ins/develop/understand-requirement-configuration)

### 05. Outlook changed hosts on Windows

Microsoft cites reliability and a common extension model across platforms. Its migration guide says classic
Outlook still supports COM and VSTO. The new client supports neither. The boundary is the user's client choice.
The guide acknowledges remaining scenario gaps. Setup can install a web counterpart for selected COM add-ins.
Switching back removes counterparts installed by that transition. A user with no counterpart needs a port.
A universal retirement date for classic add-ins and automatic transfer of settings are unverified.

Read 13 December 2026 · [Developer guidance](https://learn.microsoft.com/en-us/office/dev/add-ins/outlook/one-outlook) · [Setup and reversal](https://learn.microsoft.com/en-au/microsoft-365-apps/outlook/get-started/install-web-add-ins)

### 06. Outlook lost a service while web add-ins remained supported

Microsoft withdrew Exchange Online identity and callback tokens for security reasons. An August 2024 update
revised the schedule. A December post warned of failures beginning in February 2025 and pointed administrators
to affected add-ins. The later FAQ reports the tokens off across Microsoft 365 tenants, with on-premises
Exchange still supported. Authors needing delegated access were directed to nested app authentication.
An installed add-in could lose sign-in or a dependent action. The last individual tenant's cutoff is unverified.

Read 13 December 2026 · [August revision](https://devblogs.microsoft.com/microsoft365dev/updates-on-deprecating-legacy-exchange-online-tokens-for-outlook-add-ins/) · [Channel notice](https://devblogs.microsoft.com/microsoft365dev/naa-and-deprecation-of-legacy-tokens/) · [Current FAQ](https://learn.microsoft.com/en-gb/office/dev/add-ins/outlook/faq-nested-app-auth-outlook-legacy-tokens)

### 07. Photoshop panels met an architecture boundary first

Adobe cites aging dependencies and system support in its CEP retirement announcement. It dates Photoshop's UXP
availability to 2020. Native Apple silicon Photoshop already fails to load CEP panels. Its support guide advises
using Rosetta where available or obtaining a UXP version. The announced Photoshop schedule closes new CEP
marketplace submissions in March 2027 and defaults CEP off in December 2027. Existing plugins may still get
updates. The wider retirement target is December 2029. None of those dates guarantees a usable translation layer.

Read 13 December 2026 · [Developer timeline](https://blog.developer.adobe.com/en/publish/2026/09/investing-in-the-future-of-creative-cloud-extensibility-uxp-comes-to-our-flagship-applications) · [Native mode](https://helpx.adobe.com/photoshop/desktop/troubleshoot/tool-feature-issues/photoshop-features-not-working-on-apple-silicon.html)

### 08. Premiere adopted the same panel platform later

Adobe took UXP out of beta in Premiere 25.6. It gave authors tool requirements and publication instructions.
Its transition post describes a different security model and hybrid options for difficult ports.
The announced Premiere dates are December 2027 for stopping new CEP submissions and December 2028 for default
disablement with a user override. Adobe plans removal around December 2029 and promises at least two years
from each app's public beta. The user guide warns that a later app can lose the panel entirely.
Actual removal and a precise boundary build are unverified. The announcement and help page differ on the month edge.

Read 13 December 2026 · [Launch](https://blog.developer.adobe.com/en/publish/2025/12/uxp-arrives-in-premiere-a-new-era-for-plugin-development) · [Schedule](https://blog.developer.adobe.com/en/publish/2026/09/investing-in-the-future-of-creative-cloud-extensibility-uxp-comes-to-our-flagship-applications) · [User guidance](https://helpx.adobe.com/creative-cloud/apps/integration-with-other-apps/manage-plugins/cep-uxp-plugin-transition.html)

### 09. After Effects changed scheduling

Adobe introduced multi-frame rendering to use CPU cores in parallel. Its July 2021 beta report describes an
export-first rollout and partner optimization during beta. Heavy plugin use kept some users from seeing the
expected speedup. Adobe published an effect list and put a yellow warning on unsupported effects.
The help page identifies bundled effects as optimized in After Effects 2022. It documents an off switch.
This is evidence of a performance gap. Universal serial execution of old effects and a cutoff date are unverified.

Read 13 December 2026 · [Partner experience](https://blog.adobe.com/en/publish/2021/07/20/a-faster-after-effects-is-now-available-for-testing-new-multi-frame-rendering-features-in-public-beta) · [Rendering guide](https://helpx.adobe.com/after-effects/desktop/render-and-export/multi-frame-rendering/multi-frame-rendering.html)

### 10. Final Cut Pro video plugins needed a new generation

The Final Cut Pro release history records FxPlug 3 with custom interfaces and dual GPU support.
Apple's compatibility notice directs users of Apple silicon Macs to FxPlug 4 and lists vendors to check.
It gives a target-specific floor. A user cannot count on an older video effect after moving machines.
The notice establishes the required update for compatibility. An Intel cutoff, automatic project conversion,
the detailed engineering rationale and a developer notice period are unverified.

Read 13 December 2026 · [Release history](https://support.apple.com/en-us/102825) · [Compatibility notice](https://support.apple.com/en-us/101831)

### 11. Logic Pro and Final Cut Pro retained two Audio Unit generations

On the same processor transition, Apple's audio guidance covers most v2 and v3 Audio Units.
Recognition of Intel builds requires Rosetta. Apple distinguishes installing it from running the whole editor
under it. The latter is needed for certain Logic Pro integrations and discouraged for Final Cut Pro.
The user symptom can be an absent plugin even with both API generations supported.
The page explains compatibility for users. A separate author deadline and an end date for v2 are unverified.

Read 13 December 2026 · [Audio and device compatibility](https://support.apple.com/en-us/102082)

### 12. Cubase and Nuendo phased down VST 2

Steinberg cited stability and use of VST 3 capabilities. Its discontinuation notice forecast a 24-month transition.
The product guide documents VST 2 off by default from version 14, beginning with Cubase in November 2024.
It still describes how to re-enable and rescan on eligible machines. The application can stop responding during
that scan. Native Apple silicon mode lacks the route. Users are directed to ask vendors about replacements.
The forecast alone cannot establish a final version. Actual removal across products is unverified.

Read 13 December 2026 · [Discontinuation notice](https://helpcenter.steinberg.de/hc/en-us/articles/4409561018258-VST-2-Discontinued) · [Version-specific guidance](https://helpcenter.steinberg.de/hc/en-us/articles/31858223176210-Using-VST-2-Plug-ins-in-Cubase-Nuendo-14-and-newer)

### 13. Ableton Live separated discovery from architecture support

From Live 11.1 the background VST scan can temporarily hide a plugin. On Apple silicon the native build needs
native VST2 and VST3 builds. Many Intel Audio Units can load via system translation. Ableton explains how to run
Live under Rosetta for older plugins where supported. Its transfer guide warns that collecting a project leaves
plugins outside it. It recommends rendering tracks if the same plugins cannot travel.
The articles give recovery steps. The life of the translation route and any author deadline are unverified.

Read 13 December 2026 · [Scan and architecture](https://help.ableton.com/hc/en-us/articles/4410323149074-Plug-ins-on-Mac-in-Live-11-1-and-later) · [Moving projects](https://help.ableton.com/hc/en-us/articles/209071909-Transferring-Projects-to-another-computer)

### 14. Pro Tools gave old sessions a separate host

Avid's version 11 FAQ explains the 64-bit move in terms of memory and audio engine changes.
RTAS and TDM stopped at the new host boundary. Even AAX plugins built for version 10 needed a 64-bit rebuild.
The FAQ directed users to a compatibility finder and described including a version 10 licence for co-installation.
That let users open sessions in the old host while vendors ported plugins. The supported lifetime of that
combination on newer operating systems is unverified.

Read 13 December 2026 · [Pro Tools 11 transition FAQ](https://kb.avid.com/pkb/articles/en_US/Knowledge/Pro-Tools-11-FAQ)

### 15. Kontakt projects could change players when an installation disappeared

Native Instruments introduced automatic migration with Kontakt 7 and retained it in 8 to recall older instruments.
On specified hosts a discoverable old plugin wins. Removing it can cause the newer one to take its place.
The support note warns against migrating active projects. A second boundary is the library itself.
Updates for newer instrument features raised player requirements. On some older systems the recommended repair
is a previous library version. A project can report failed recall even with a player installed.
The support matrix varies by host. Guaranteed identical sound and a blanket support term are unverified.

Read 13 December 2026 · [Automatic migration](https://support.native-instruments.com/support/solutions/articles/69000879725-notes-about-auto-migration-of-kontakt-versions-in-daw-projects) · [Library versions](https://support.native-instruments.com/support/solutions/articles/69000879718-kontakt-error-message-your-version-of-kontakt-is-too-old-to-load-this-file-) · [Recall failure](https://support.native-instruments.com/support/solutions/articles/69000879744-kontakt-error-message-kontakt-instances-cannot-be-recalled-correctly-)

### 16. Figma moved to loading pages on demand

Figma began changing large file loading in 2023. To preserve old assumptions it could load every page before
running a plugin, delaying startup. Its February 2024 update announced compatible APIs, deprecated older calls
and scheduled a manifest requirement for April for widgets and new plugins. The migration guide describes
TypeScript lint rules with partial automatic fixes. Authors still have to account for unloaded data.
Figma leaves API version changes to authors so they can test. A last execution date for existing plugins
without the new declaration is unverified.

Read 13 December 2026 · [Update 87](https://developers.figma.com/docs/plugins/updates/2024/02/21/version-1-update-87/) · [Migration guide](https://developers.figma.com/docs/plugins/migrating-to-dynamic-loading/) · [Manifest policy](https://developers.figma.com/docs/plugins/manifest/)

### 17. VS Code distinguishes stable extensions from API experiments

The publisher guide describes a host version range that controls when users can get an update.
A new minimum leaves users of an earlier release waiting. Builds before 1.57 ignored the date part of an
Insiders constraint. A new constraint can therefore fail precisely on the readers it seeks to exclude.
The proposed API guide explains why the team tests unstable features in Insiders and discourages publication.
It makes a best effort to preserve stable extensions. A guaranteed support term is unverified.

Read 13 December 2026 · [Version matching](https://code.visualstudio.com/api/working-with-extensions/publishing-extension) · [Proposals](https://code.visualstudio.com/api/advanced-topics/using-proposed-api)

### 18. OpenFX changed individual suites and saved choices

The 1.4 notes add a localized progress suite version, clarify rendering behavior and remove an analysis action.
The 1.5 notes describe new GPU routes and drawing overlays without depending on OpenGL.
They also describe keeping choices compatible when authors reorder options. A saved selection is at risk if
the host carries only a position. That risk is an inference. The notes establish the format changes.
Actual lost selections, support for a particular host's private suites and a host removal window are unverified.

Read 13 December 2026 · [1.4 notes](https://openfx.readthedocs.io/en/latest/ReleaseNotes/relnotes-1.4.html) · [1.5 notes](https://openfx.readthedocs.io/en/latest/ReleaseNotes/relnotes-1.5.html)

### 19. Rust separated a target rename from a new Wasm format

The Rust team says in hindsight it should have qualified the first target name from the start.
It announced a new name for WASI 0.1 in Rust 1.78, warnings in 1.81 and removal of the old spelling in 1.84.
That schedule concerned build commands. The later team post reports direct component output for WASI 0.2
in 1.82, replacing an extra conversion step for that path. Components have their own container and interfaces.
A retargeted build can therefore need a different loader. A date for existing core modules to stop running
and actual breakage in any editor are unverified.

Read 13 December 2026 · [Naming retrospective](https://blog.rust-lang.org/2024/04/09/updates-to-rusts-wasi-targets/) · [Component target](https://blog.rust-lang.org/2024/11/26/wasip2-tier-2/)

## What each mechanism buys and costs

Case numbers refer to the sources above. The costs and failure modes are engineering judgments.
Rows marked proposed are controls from the local design. The host studies do not prove those controls work.

| Mechanism | Cases or design | Host cost | Author cost | Failure to check |
|---|---|---|---|---|
| New manifest generation | 01 Chrome, 03 Firefox | Parallel parsers and policy | Repackage and retest | Same number, different operations |
| Remove a class of behavior | 01 Chrome | New rule evaluator and limits | Redesign workflows | Replacement cannot express old result |
| Preview channel with a feedback pause | 01 Chrome, 09 After Effects | Replan rollout and track gaps | Supply failing workloads | Calendar outruns parity |
| Early warnings in the host | 01 Chrome, 09 After Effects | Identify affected entries | Handle reports | Warning looks like total failure |
| Separate submission, update and execution dates | 01 Chrome, 07–08 Adobe | Maintain multiple cutoffs | Schedule multiple releases | Reinstall fails before work is archived |
| Disable by default with override | 01 Chrome, 12 Steinberg | Keep old route tested | Support users in both states | An override is mistaken for a durable promise |
| Supported old channel or parallel host | 02 Firefox, 14 Pro Tools | Maintain and distribute both hosts | Test both | Older OS or licence disappears |
| Port under previous listing | 02 Firefox | Preserve distribution identity | Reimplement under old ID | Continuity mistaken for state compatibility |
| Backport selected features | 03 Firefox | Test both generations | Remove temporary branches later | Assume peers made the same backport |
| Named requirements and client matrix | 04 Office | Publish minimums per target | Declare the true minimum | Overbroad intersection excludes all users |
| Feature-local runtime check | 04 Office | Report live availability | Test both paths | Missing feature changes a saved result |
| Counterpart mapping on host switch | 05 Outlook | Maintain pairings and reversal | Supply two products | Paired replacement lacks a workflow |
| Service withdrawal by environment | 06 Outlook | Track affected deployments | Replace dependent operation | Installed code outlives its service |
| Whole-app emulation | 07 Photoshop, 11 Logic, 13 Live | Qualify another process mode | Test dependencies in both | Translation ends before host support |
| Translation of one plugin format | 13 Live | Support a system bridge | Test each format | Sibling format remains invisible |
| Hybrid port | 08 Premiere | Maintain integration boundaries | Split implementation | Port needs unavailable facilities |
| Separate scheduling capability | 09 After Effects | Profile real compositions | Qualify concurrency | Loads successfully but misses speed target |
| Compatibility finder | 10 Final Cut, 14 Pro Tools | Keep list current | Report builds | Listed product misses one architecture |
| Support several plugin generations in one host | 11 Apple, 12 Steinberg | Multiple execution paths | Test oldest binding | One path lacks a required dependency |
| Asynchronous discovery and rescan | 12 Steinberg, 13 Live | Track readiness or block | Diagnose scan failures | Temporary absence treated as removal |
| Render a portable copy | 13 Live | Preserve output and provenance | Validate rendering | Editable original replaced |
| Require rebuild for architecture change | 14 Pro Tools | Verify ABI per target | Ship new binaries | Same format name hides incompatible width |
| Automatic instance substitution | 15 Kontakt | Coordinate host and provider | Maintain conversion routes | Scan result chooses the algorithm |
| Restore an older data pack | 15 Kontakt | Identify compatible revisions | Retain old content | Only newest package available |
| Pin API and opt into a new behavior | 16 Figma | Maintain old loading semantics | Change declarations and call sites | Old path silently loads too much |
| Migration linter and assisted fixes | 16 Figma | Maintain versioned transformations | Review missed sites | Syntactic fix misses timing assumptions |
| Minimum release, exact match or range | 17 VS Code | Match installer to client | Set and test floor | Old parser ignores a new constraint |
| Isolated experimental API | 17 VS Code | Maintain preview channel | Rework before publication | Experiment becomes a production dependency |
| Independent suite revisions and GPU support | 18 OpenFX | Qualify combinations | Probe required paths | API version overstates device support |
| Stable choice identity | 18 OpenFX | Preserve old choices | Keep IDs after reordering | Position selects another option |
| Compiler rename, overlap and warning | 19 Rust | Ship old and new targets | Update build configuration | Build fails though installed bytes still work |
| Build-time format shim | 19 Rust | Validate generated container | Pin conversion tools | Output requires a different loader |
| Permission warning on update | 01 Chrome, source below | Maintain warnings and decisions | Minimize requested access | Combined warnings conceal a change |
| Shared binder and generated lists | Proposed, adapter §6 | One registry and target exports | Name target commitments | Bundled list misread as local availability |
| Frozen fixtures and independent reader | Proposed, tooling §11 plus R18 | Archive readers, inputs and results | Submit migration witnesses | New decoder agrees with its own mistake |

Chrome disables an updated extension pending acceptance when added permissions trigger a warning.
Some combinations suppress individual warnings. Comparing visible strings is therefore a poor test of authority.

Read 13 December 2026 · [Chrome permission changes](https://developer.chrome.com/docs/extensions/develop/concepts/permission-warnings)

## Audit of the written design

Scope is [decisions D1–D196 and O1–O18](../decisions.md), with later decisions controlling each disputed point.
The [planning record](../plan/README.md) and [ledger](../plan/LEDGER.md) report open issues and proposed work.
In particular, the smaller first kit preserves the package-wide registry check. X42 discusses generating access
bounds and dispatch together. Neither an offer example nor an adapter level proves delivery.

### What a reader can know

**ABI and profile. Partial.** [Spine §4](../00-spine.md), [engine §§2.3, 5.2, 6.1 and 7.7](../engine.md)
and [limits §18](../limits.md) separate API 4, descriptor revision 1 and the closed core-module profile
`craft-wasm-1`. Check every present module statically. Only an admitted instance calls `craft_abi`.
A mismatch suspends the entry. A component, a later Wasm feature or an unknown revision fails validation.
Changing shared encoding or export meaning needs a new API. Engine §2.3 mentions changes to `CraftSpan` under
revision, while §7.7 allows appending only to `CraftCall`. Resolve this before a second layout ships.
The framing limits are fixed. A larger tool descriptor does not enlarge a runtime frame.

**Wire and kind versions. Partial.** [Kinds §§1, 3.2 and 8](../kinds.md), engine §§2.1–2.4 and 7.5,
[tooling §11](../tooling.md), D31 and D179 agree on a registry, a lock and equal majors with a sufficient
slot minor. `family.role@N` abbreviates the contract. Write `raster.effect@1.0` in manifests and offers.
Some registered kinds such as `command` have a single word. Operation names carry a major only.
The minor-field rule needs an explicit restriction to open records and a byte boundary for each addition.
A semantic change can leave a layout fingerprint unchanged.

**Manifest and description. Strong at install, partial across readers.** Engine §§3.1–3.4 and 7.1,
[SDK §§1–3](../sdk.md), tooling §§2–3 and D164/D173 define a deterministic archive. The author build alone
calls the optional Wasm descriptor with host calls forbidden. Static rows cover code without an export.
Pack merges declarations. Inspect reads the packed manifest without running the guest. A changed packed description
changes the content digest. Unknown ordinary JSON keys fail. The `x-` allowance needs a permanent inert meaning.
A defaulted binary field cannot make a new mandatory JSON key readable to an old installer.

**Offers and host lists. Good matching, incomplete historical proof.** [Adapter §§6–7](../adapter.md),
engine §2.4, SDK §§3.5–3.6, D95/D105/D159/D187/D196 separate app, target, slot and implementation.
One qualified candidate must cover every required route under a compatible profile. A static match can narrow
locally. Generated lists replace planning columns when files exist. A2 and C7 check regeneration and real routes.
Adapter §6.1's example fields do not suffice to reconstruct a historic installer. An API list alone cannot say
which descriptor revisions, registry floor, grammar or module profiles that binary actually reads.

**Author tools. Useful but not a release promise.** Tooling §§3 and 11 distinguish `check --previous`,
`inspect --offer`, `offers diff`, `offers table --check` and `pin --check`. The last checks resolved kit sources
and locks across consumers. It cannot prove that a release preserves an author's target list.
One eligible pair can keep `check --all-offers` green while a previously shipped entry loses every web slot.
Adapter §6.3 requires a reason and app version for a breaking offer. It does not enforce O2 dates on its own.

### What survives an upgrade

**Placement. Strong.** [Persistence §§1–7, 13–16](../persistence.md), [migration §§3, 7–10](../migration.md),
D168–170 and D177 separate the native carrier, placement grammar, kind major, entry state version,
typed data version, semantic profile and exact package pin. The digest identifies the release bytes.
A saved kind major alone cannot select a newer minor's implementation. Recover its declarations from the
exact verified package. Keep original bytes, dependencies and fallback while unavailable. Unsupported framing
or a writer that cannot preserve the owner must stop before damage. Old API 3 data remains inert.

**Conversion. Strong checks, scaling risk.** Persistence §3, SDK §4.5 and tooling §§2 and 6 require a direct
source row per supported digest and profile. Ownership proof is separate. The host maps whole animation lanes.
Only reviewed private channels may enter bounded converters. A new algorithm with unchanged schemas still
changes the pin. Years of repeated source layouts can exhaust `package.manifest`. Measure this before release.
Sharing identical schema descriptions must never expand the list of admitted source digests.

**Fallback. Strong if every writer participates.** Persistence §§4–8 and adapter §§5 and 7 distinguish a marked
preview from acceptable final output. A missing checker can leave text intact. A missing raster effect needs
a matching final rendition with acknowledgement or blocks the affected output. A selected missing exporter blocks.
C9, P1–P5 and D191 require evidence beyond the guest returning success. Keep tests against actual saved files.

**Presets. Mostly sufficient.** Persistence §9 and SDK §4.6 define a versioned payload with lanes, one optional
state channel and ordered stages. A verified self-bundled preset can omit the digest by using null.
Resolve it before extraction. Merge preserves omitted lanes and private state. Replace can reset defaults.
A missing target can leave a supported preset inspectable. Specify lossless custody for a future unknown grammar
separately from the right to parse or apply it.

**Private data. Gap.** [Permissions §§6 and 10](../permissions.md), SDK §8.5 and D65/D158 isolate partitions,
evictable cache and retained index. Recheck source restrictions before lookup. Settings copy needs explicit
validation. Typed values and paged bytes can coexist. No general transition rule here stops a previous digest
from interpreting a newer raw index or overwriting it after rollback.

**Licence. Gap at rollover.** Permissions §10, SDK §8.7, tooling §3 and D195 under O13 require offline signature
checks, exact feature names for both terms, optional installation binding and one selected file per installation.
Check it against each pin. The last UTC day counts. Selection changes invalidate dependent work.
The rules do not establish an evolution path for the signed grammar or feature meanings across publisher keys.
One valid replacement may leave an old placement with no entitlement.

**Model packs. Strong identity, incomplete retirement policy.** Engine §§2.4 and 3, [compute §§9–10](../compute.md),
tooling §3 and D123 under O11 pin a data-only graph, ordered tensor interface, profile, licence identity and content.
An additional operator after sealing needs a new profile. Required and optional dependencies differ.
A pack can still disappear. A version label cannot restore the weights. Include externally installed pins
and known local dependants in removal and archival reports. Do not promise to redistribute restricted data.

**Permissions. Strong comparison, missing historical semantics.** Permissions §§2–4, 7–8 and 10, D155 and D178
require known scopes, exact operation effects and proof of continuity. Preserve negative decisions.
Carry at most the approved intersection on an eligible update. A wider or ambiguous request needs review.
A host update alone can change what a name exposes while the package digest stays fixed. Preserve the original
meaning and the disclosure the person saw. A translated sentence is a poor key for either.

**Native helper. Partial.** [Native §§2–5, 7 and 13](../native.md), D162 and D185 separate the library ABI,
descriptor layout, transport framing and process generation. Ready checks the launch and revision after the
load barrier. Constructors can already have run by then. Check the trusted helper build and protocol pairing
before releasing that barrier. A stale child must never negotiate a weaker route.

**Conformance. Good cases, incomplete time dimension.** SDK §9, kinds §8.2, engine §17, adapter §7 and
tooling §§5–6 and 11 call for fake-host tests, real adapters and both directions of version testing.
Define exactly which released readers, producer bytes, offers and expected outputs are retained.
Without those inputs a freshly built pair can pass after both ends change in the same wrong way.

## Walk two releases past each other

These are hypothetical fixtures for API 4. Year numbers are labels. Both targets remain supported unless a row
says otherwise. The year-one host reads format 1, API 4 revision 1 and wire 4.0. The year-five host also reads
wire 4.3. Both have an effect slot. The later registry adds an optional operation. No product date is implied.

| Encounter | First decision | Observable result |
|---|---|---|
| Year-one plugin on year-five host | Old codec, profile and slot still qualified | Inspect and bind the original bytes. After approval the old input yields the archived result. No rebuild |
| Year-five rebuild using only year-one declarations | Emit the oldest sufficient floor. Verify the actual binary and archive with the old reader | An informational SDK version alone cannot block installation. A changed digest still cannot replace a pin |
| Year-five package adds an optional 4.3 operation in a sibling | Year-one registry lacks its schema | C1005 for the package before any slot match. Splitting into entries does not help. Keep an older compatible artifact or ship an independently verified package |
| Year-five web build knows 4.3 but lacks that operation | The entry declares it optional | Binding retains the index. The context reports absence and a direct call returns `Unavailable`. Exercise the branch without it |
| Same web build, required operation | No implementation covers this slot | Refuse that binding, report the operation and keep other qualified entries. Never substitute a desktop offer |
| App drops the only dialog slot | Compare releases for this app and target | Explain the missing page. Keep independent effect controls. Preserve its saved data and any unfilled UI location |
| App loses a mandatory final sink locally | Recompute each candidate before use | Withdraw an incomplete candidate. When none remains withdraw the slot, retire affected work and recompute the level |
| Year-five host has moved entirely to API 5 | Read package metadata without probing API 4 exports | Report unsupported API. Keep saved uses inert. Reject premature retirement under R09 |

### Four changes that can fool a version comparison

- **A field appears.** Add a defaulted visual hint to an open view record. The previous reader skips its entire
  suffix. The new reader gives old bytes the documented default. If the field changes approval, final output or required
  behavior, ignoring it is unsafe. A fixed tile request cannot grow this way at all.
- **Meaning changes.** Suppose a transition changes its endpoint convention. Under D98 progress at the last of
  four equal frames is 0.75. A replacement reaching 1 there changes visible output with identical input bytes.
  Give it a different major. Bind both independently. Never update a placement when saving.
- **A permission splits.** Suppose one reviewed text permission becomes separate selection and whole-document
  requests. An old selection grant must never cover the whole file. Retain the old selector on the old route.
  Permit narrowing only with a proven mapping and complete prior disclosure. Otherwise show a new choice.
- **An operation is unsafe.** Withdraw it from the affected build even inside a normal support window.
  Keep its schema readable. Disable dependent optional features and refuse required bindings. Stop pending
  results before delivery. If the broker already owns an admitted file set, finish guarded recovery under D192.
  Installed offline copies cannot learn a new withdrawal until a policy-bearing update reaches them.

### Open the same saved project four ways

Use a keyed raster effect followed by a second effect. Include a typed value, a blob and a marked fallback.
At open require zero guest calls in every run. Edit an unrelated title and save through normal and recovery paths.

| Installed locally | Before evaluation | After user action |
|---|---|---|
| Nothing | Missing, show matching saved image or marked source | Install exact bytes from file, approve separately, evaluate on demand |
| Older release only | Different release, display required version and digest | Restore the pin or require an explicit supported conversion to go backwards |
| Newer release only | Different release, no automatic change | Offer Upgrade only with a direct source route, continuity, review and target qualification |
| Both exact and newer | Resolve exact pin subject to its current grants and profile | Updating defaults for future placements leaves this one alone |

Repeat with the same release string and a different digest. Expect Different build. Repeat with an unknown but
well-framed placement. Preserve its original owner, order, payload and possible assets. Deny unsafe cleanup.
Corrupt the frame length separately. Refuse an editable path that could overwrite the original.
A successful save with a missing effect must never certify a final export.

## Eighteen rules to adopt before the first stable release

These are proposed amendments and tests. Keep the existing commands. Extend their inputs and release checks only
where named. Each case number below points to the public evidence above. No proposed test has been run.

### R01. Freeze behavior as well as identifiers

**Owner** · Engine §§2.1–2.3. **Evidence** · 09, 18.

Keep stable IDs, codes and layouts in the existing registry lock. Keep removed numbers occupied.
Associate each stable row with defaults, units, effects, failure behavior and an input with an expected result.
Compare against the released snapshot independently of the newly generated lock. Keep retirement as separate data.

**Cost** · One small example per distinct behavior and review of intentional changes.
**Test** · Registry conformance mutates only a default, then only the endpoint math, then reuses a retired code.
Each must fail even after regenerating today's files.

### R02. Keep module profile, ABI and descriptor revisions independent

**Owner** · Engine §§5.2 and 7.7. **Evidence** · 14, 19.

Freeze the accepted Wasm features by profile name. Check each declared revision exactly.
Permit only an appended call descriptor tail under an explicitly supported revision. Freeze span stride for API 4.
Changing that stride, shared meaning, encoding or import contract takes another API. Never probe unsupported exports.

**Cost** · Keep each advertised decoder and module validation profile.
**Test** · Install fixtures with the same API and an unknown revision, a component or a forbidden instruction.
Each fails before execution. A statically valid module returning a different ABI suspends before its first work call.

### R03. Give an open addition an unambiguous byte boundary

**Owner** · Engine §7.5. **Evidence** · 16, 17 and the local eight-byte alignment rule.

Only append ignorable fields to explicitly open records. Start each new suffix after the prior padded body,
including for variable-length predecessors. Freeze the default and check every intermediate suffix boundary.
Reject truncated known fields. Use a different contract for a change an old reader must understand.

**Cost** · Some padding and old/new byte vectors.
**Test** · End a body with one byte plus seven padding bytes. Append a boolean whose missing default is true.
An old record must decode as true. A new explicit false must round-trip. Old readers skip the complete new suffix.
Reject any update that places false in the old padding or changes a fixed compute request.

### R04. Pick the smallest contract that preserves meaning

**Owner** · Kinds §§1.8, 3.2 and 8.1. **Evidence** · 03, 04, 18.

Use an SDK helper for equivalent existing work. Use a minor for R03 additions. Use a versioned extension for
an optional capability. A different required result, unit, default or extension moved into core needs a kind major.
A changed operation effect needs its own new major. Host old and new contracts explicitly during overlap.

**Cost** · Retain old drivers and cases for real changes.
**Test** · Kind conformance runs the four-frame transition against both drivers. A shared changed endpoint under
the old ID fails. Remove an optional extension and require the unchanged core fixture to pass.

### R05. Quarantine experiments and qualify promotion

**Owner** · Tooling §11. **Evidence** · 03, 17 and D179.

Derive major-zero use through all references, including optional and nested declarations. Restrict it to
development. Preserve local IDs on promotion. Require the same behavior, refusal and recovery in both hosts for
shared names unless an explicit exception applies. Keep app-only extras local.

**Cost** · A second adapter fixture and temporary support for old names.
**Test** · Delete a transitive proposal tag and require release rejection. A valid developer package outside
development fails C1301. Make the second adapter accept a denied input and block shared promotion.

### R06. Make the oldest reader a package property

**Owner** · Engine §§2.3–2.4 and 3.2. **Evidence** · 04, 16, 17.

Compute the least sufficient registry over the whole declaration graph, including optional schemas.
Report which declaration raised it. Keep `x-` metadata inert. A new ordinary key needs a reader known to parse it.
Record the first grammar that accepts it. If old readers cannot safely reject it, change format before use.
Keep build description, packed bytes and execution indices consistent.
Test the old verifier itself. Feeding a past offer to today's parser tests only today's parsing rules.

**Cost** · Store introduction versions and maintain static reader fixtures.
**Test** · `craft-ext inspect` with the archived reader rejects the 4.3 sibling on 4.0, then rejects a forged
lower floor. With 4.3 remove an optional route and exercise the next index. It must still call the intended operation.

### R07. Publish exactly what one build can read and serve

**Owner** · Adapter §§6.1–6.4. **Evidence** · 03, 10–13.

Add reader facts to the generated offer for each target. Include package and offer grammars, API and descriptor
pairs, registry coverage and supported profiles. Archive it by build identity. Derive every host column from those
files. Narrow to installed evidence per candidate before use. Never combine partial routes.

**Cost** · Small release records and per-target qualification.
**Test** · `craft-ext offers table --check` rejects a web cell copied from desktop. A2 and C7 reject a wrong
reader revision. Remove only the native preview and Wasm final proofs. Neither candidate may qualify the pair.

### R08. Detect losses per promised entry and target

**Owner** · Tooling §3, `check` and `offers`. **Evidence** · 04, 05, 08.

Keep exploratory checks as designed. For a release, compare the previous and candidate package against both offer
generations. Record supported entry, target, slot and promised optional paths in release evidence.
Treat lost promised pairs as failures until a scoped retirement passes R09 or R11. Show other losses as diagnostics.

**Cost** · Four static comparisons per changed pairing. Pin checks remain separate.
**Test** · Drop a web slot while desktop and another entry stay green. The release check fails and names the
lost pair. Swap the previous package back in to distinguish a package regression from an adapter withdrawal.

### R09. Start support clocks from usable releases

**Owner** · Tooling §11. **Evidence** · 01, 02, 07, 08, 12 and O2.

Record deprecation date, replacement, migration example, target, first qualified stable successor and earliest
removal. Start SDK notice at the first stable release with the warning, example and usable replacement.
Keep the SDK item through two subsequent stable minors and at least 12 calendar months, then remove
only in a major. Retain old execution for at least 24 calendar months after a working successor ships on that
target and through any longer dependent promise. Observe API-major restrictions on operation removal.
Without a successor require an explicit owner decision. Data preservation has no sunset.
Emit C1300 with dates and a checked example. Show affected installed entries and recovery choices before removal.
For example, if an app ships a replacement on desktop in May and web in October, the desktop clock starts in May.
The earliest ordinary web retirement is in October two years later, even if the SDK has already moved on.

**Cost** · Overlap for supported readers, drivers and dependencies.
**Test** · Conformance advances a fixture calendar across each threshold independently. An early major, two
fast minors, a desktop-only successor for web or retiring the underlying ABI first must all fail.

### R10. Compare authority by meaning across host updates

**Owner** · Permissions §§3, 7 and 10. **Evidence** · 01, 06 and D155.

Freeze each operation's effects and scope semantics. Store the reviewed semantic revision and disclosure revision
with the decision. Compare on host changes too. Reuse only proven subsets under continuity with all necessary
disclosures. A split cannot turn a refusal into approval. A widening needs a new registered meaning and review.
Keep spelling and translation fixes separate from changes in what was disclosed.
For example, show “Previously allowed to read selected text” beside “Also wants to read the whole document”.
Declining keeps the wider route closed. Do not suggest that access to the selection covers the new request.

**Cost** · Versioned scope comparisons and review of consent text.
**Test** · Keep package bytes fixed. Split selection from full text. A prior selection grant cannot deliver a
whole paragraph outside it. A wording correction alone adds no prompt. An undisclosed recipient blocks delivery.

### R11. Withdraw unsafe behavior without deleting its schema

**Owner** · Permissions §8. **Evidence** · 06 and D192.

Ship an explicit withdrawal with affected operation, targets, reason, decision identity and recovery action.
It overrides ordinary notice. Retire dependent bindings, handles and pending delivery. Keep old indices reserved.
Apply even to pinned packages. Preserve recovery for work already handed off. Restoration requires a fresh
qualification and authority check. No guest network or user bypass.

**Cost** · A host policy check and regression fixtures for each withdrawal.
**Test** · Conformance withdraws between cache hit and delivery, then after broker handoff in a separate run.
The first writes nothing. The second reconciles only the admitted set. A separate unaffected entry still works.

### R12. Preserve the placement before promising execution

**Owner** · Persistence §§2, 4–7 and 13–16. **Evidence** · 13–15 and D168.

Keep pins, materialized defaults, owners, animation, raw unknowns and dependencies through every safe save.
Guard old readers, recovery and cleanup before allowing writes. Show the reason for absence and a safe repair.
Apply the kind's final-output policy independently of preview. Never run a plugin on open.

**Cost** · Storage for retained data and app-specific reader checks.
**Test** · C9 and P3 repeat the four opening cases above through autosave and recovery. Reorder two owners
and undo. Compare raw bytes per persistent ID. A stale saved image must fail final delivery.

### R13. Require an explicit direct conversion for each claimed source

**Owner** · Persistence §§3 and 9. **Evidence** · 15, 18 and D177.

Keep exact source rows and separate continuity evidence. Share identical schema fixtures by content in tooling.
Report encoded manifest size and sources no longer covered. Retain exact source checks even if a future format
deduplicates projections. Keep unknown preset versions as bounded inert files. Apply no partial stage changes.

**Cost** · Fixtures per supported source, bounded staging and author decisions on old releases.
**Test** · `craft-ext validate --previous` changes units on an animated lane, omits it from Merge, then fails a
second private conversion. Check keys and speeds on success, omission on Merge and zero writes on failure.
A same-version unknown digest and a source list beyond `package.manifest` must both fail a claimed migration.

### R14. Version retained store data independently

**Owner** · Permissions §6. **Evidence** · 15, 16 and D158.

After resolving the authorized partition, bind every retained collection, including raw pages, to a schema ID
and version. Require a declared reader and writer for that version. Stage an explicit conversion separately.
Switch by expected generation. Keep old data under its original restrictions until released or revoked.
Discard incompatible cache entries. Never auto-clear a retained index just because it is rebuildable.

**Cost** · Extra storage during conversion. Refuse if both generations cannot fit.
**Test** · C14 interrupts the switch, reopens with the old package and then races an old writer against a
successful switch. Require the intact predecessor, then a conflict. Revoke access and deny both generations.

### R15. Sign the licence grammar and freeze feature meanings

**Owner** · Permissions §10. **Evidence** · 06, 17 as analogies for withdrawal and old parsers, plus D195.

Include a fixed purpose and format version in the signed bytes from the first file. Never recycle feature names.
A changed publisher key needs a separately verified replacement. Before changing the single selected file,
show effects on known installed pins. Keep the prior selection on failure or cancellation. Never merge files.

**Cost** · Old verifier fixtures, offline reissue and a confirmation when an existing pin loses features.
**Test** · `craft-ext inspect` and host conformance test a changed version byte, a new key and two equal-date
trials with disjoint names. Unknown format grants nothing. A cancelled replacement leaves the original usable.

### R16. Qualify and retain model identities separately

**Owner** · Compute §§9–10. **Evidence** · 15, 18 and D123.

Freeze operator behavior per profile. Require new fixtures for a new profile. Inventory exact external pack pins,
ordered ports, licence identity and content in local dependency reports. Support parallel verified revisions.
Show affected known consumers before removal. Never look up substitute weights by display name.

**Cost** · Weight storage, leases and backend tests. The report cannot enumerate unknown offline projects.
**Test** · `craft-ext check` rejects swapped output ports. Remove only the old pack at use. A required consumer
stops, an optional feature disappears, and a consumer explicitly pinned to the new pack still runs.

### R17. Update the host and its trusted helper together

**Owner** · Native §§3–5 and 13. **Evidence** · 11, 14, 19.

Bind the trusted bootstrap image and transport revision to the host build before releasing the guest load barrier.
Keep the library descriptor revision distinct. Continue checking generation and revision on Ready and every frame.
If the pair disagrees, withhold native work. A separately qualified equivalent route needs its own authorization.

**Cost** · One verified helper pairing per supported target and coordinated replacement.
**Test** · Native conformance pairs a current app with a previous incompatible helper. A constructor tripwire
stays untouched. Inject a delayed Ready from a retired generation separately. It cannot register or release work.

### R18. Retain both ends of every published promise

**Owner** · Adapter §7. **Evidence** · 04, 09, 17 and D191.

Archive immutable synthetic packages, reader artifacts, offer bytes, permission decisions, documents, expected
results and refusal witnesses by released contract. Keep one case per distinct contract revision and every prior
failure. Run static checks across supported targets. On each affected route run both directions below.
Deduplicate identical inputs. A missing historical artifact marks the affected proof incomplete.

For a source release also compile unchanged public examples against the candidate SDK under its pinned toolchain.
Test deprecated uses, diagnostic IDs and compile failures for undeclared access. Limit automatic edits to the
reviewable scaffolding already allowed by tooling §3.

**Cost** · Archive maintenance and targeted host runs. Retired unsafe binaries remain inert.
**Test** · Compile an old example after removing a required method in a minor. The SDK release must fail.
Run a released guest on the candidate host and the candidate guest through supported released readers.
Compare accepted results at the real sink. On refusal assert zero guest work before admission and intact data.
Swap in the first effect's pixels after the second succeeds. A green result invalidates the test.

## Owner calls

These recommendations change what people can rely on. None is an approval. The remaining mechanics enforce
the chosen terms. They do not reopen the API 3 runtime, foreign loaders, catalogue or networking.

| Rules | Decision requested | Recommendation |
|---|---|---|
| R01–R05 | What can change inside a stable line | Freeze behavior, restrict minors to safe additions, keep proposals development-only and preserve old local IDs through promotion. Apply O17 to ordinary additions |
| R06–R08 | What authors can claim for older hosts | Keep D179 package-wide verification. Show the first incompatible declaration and every lost promised pair. Keep partial results useful during development |
| R09 | O2 duration and starting event | Adopt both SDK thresholds and major-only removal. Extend the 24-month target-specific overlap to required ABI, profile, operation and slot support. No automatic expiry without a replacement |
| R10 | Split permissions and O16 disclosures | Show old and new scope side by side on expansion. Carry only proved, fully disclosed subsets. Preserve refusals |
| R11 | Emergency exceptions | Let the host immediately withhold an unsafe route, show the reason and repair path, and record independent review before restoration. No override |
| R12–R13 | Old projects and preset repair | Preserve indefinitely wherever the carrier can be read safely. Refuse destructive saves. Offer explicit, undoable conversions only for declared sources. Show unsupported pins before updating |
| R14 | Storage during rollback | Keep retained generations within the existing quota. Let the user free space or decline conversion. Never discard work to finish an update |
| R15 | O13 key changes | Retain one selection. Preview lost features on older pins and require confirmation. Offer offline reissue without sharing installation details with plugins |
| R16 | O11 model replacement | Permit parallel verified packs within capacity. Report affected pins and require explicit removal. Never download automatically |
| R17–R18 | Claims after a helper or build change | Show which implementation is unavailable. Withhold qualification if the historic comparison is missing. Keep an independently proven alternative only where the saved profile allows it |

The first decisions to settle are the support clock, withdrawal authority and data custody.
They determine which fixtures, disclosures and signed fields must exist at the first release.
Adding those records later cannot reconstruct which bytes ran or what a person agreed to.
