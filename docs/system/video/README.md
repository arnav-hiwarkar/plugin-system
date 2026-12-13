# Can Craft authors build the major After Effects and Premiere plugins?

**Build one image processor interface, one typed edit interface and one optional editor surface.**
Add jobs for analysis that has to outlive a frame. Keep a cut, a layer stack and a timeline edit
native to their hosts. The most valuable missing piece across the Sapphire cases is a safe way to
refer to a second image. A shader alone cannot tell the editor which clip to read after a trim.

This investigation started 13 December 2026 against [API 4](../README.md) at `fe0fa21`.
It is a feasibility assessment and an implementation plan. **No plugin or host is qualified.**
The [review record](reviews.md) distinguishes initial findings from subsequent checks.

## Find a workflow

| Source and target | Inventory | Fits the named task on paper | Loses a capability | Defining operation blocked |
|---|---|---:|---:|---:|
| [After Effects → EffectCraft](ae.md) | [AE001–100](ae.tsv) | 41 | 54 | 5 |
| [Premiere Pro → FilmCraft](pr.md) | [PR001–100](pr.tsv) | 41 | 44 | 15 |

Each row gives a defining workflow, proposed SDK route, change or loss, authority or limit,
distinguishing test and public evidence. A **full** grade applies only to the scoped task. A
**partial** grade means the workflow would lose a capability even if the proposed design shipped.
A **blocked** grade means an essential operation is outside the design. These are engineering
judgments. Read the workflow and test together. Cross-host rows can describe different scopes.

- **[EffectCraft automation](ae-automation.md)** traces 50 tasks through selection, rigging,
  curve transfer, text layout, panel actions and versioned renders. It distinguishes the
  artist's accepted edit from later image capture and file delivery.
- **[FilmCraft editing](pr-editing.md)** traces 38 tasks through a private review and
  one undo. It checks which tracks move, which cue survives frame snapping and whether
  switching pictures changes the sound.
- **[Scene inputs](scene-inputs.md)** covers 30 cases involving particles, lights, titles,
  paths, tracking and keys. It separates what a plugin can keep privately from the
  information both editors must supply at the requested time.
- **[Media, inference and services](media.md)** checks 63 tasks including all 20 blocked
  workflows. Follow file bytes into decoder packets, model results into approved edits and
  actual picture and sound into a staged movie.
- **[Video performance](performance.md)** traces two host paths and five inventory cases.
  Check when one extra column breaks an 8K blur budget, when a cached sum changes
  the picture and how much work remains on an upload cache hit.
- **[Capability contracts](capabilities.md)** connect [all 498 cases](requirements.tsv) to SDK
  operations, work in each editor, access limits and refusal tests. Use [the lookup](capabilities.md#lookup)
  to start from a product ID or find every workflow that needs a specific capability.
- **[Implementation plan](changes.md)** covers author ergonomics, shared contracts, host modules,
  security, performance arithmetic and the order of proofs. Start with the last section for delivery.
- **[Sapphire census](sapphire.tsv)** covers 298 distinct entries in the
  [Adobe manual index](https://borisfx.com/documentation/sapphire/ae/name-index/). Every entry
  has a method, required or optional input labels, separate host assessments and a test.
  In the [route analysis](sapphire.md), **241 bounded operations** have a proposed route in both
  hosts. **43** need a FilmCraft input binding, including **3** with further gaps. **14** have
  other unresolved work in both hosts. Those three groups are disjoint. See the
  [host exceptions](sapphire-hosts.md) for tracking, differing controls and playback behavior.
  [SP001–112](sapphire-optics.md), [SP113–199](sapphire-synthesis.md),
  [SP200–229](sapphire-time.md) and [SP230–298](sapphire-cuts.md) add a second check
  and failure control per manual.
- **[Original paired study](../../redesign/pair/README.md)** remains useful for baselines and
  failure cases. Its EC and FC identifiers describe a different selection. The 200 AE/PR rows,
  the 298 SP rows and the suite's earlier inventory totals must stay separate. Sapphire is one
  suite per host here. The 298 are a breakdown of that suite, never 298 additional products.

## What I would build first

1. **A real test of the writer.** Start with one native operation and prove a skipped effect
   fails the test even when the application reports success. Do it on a layer, a clip and an
   adjustment. Verify open, cancel, undo, missing data, re-enable and actual exported frames.
2. **The same file in both apps.** Ship the candidate glow through the private
   [E and F proofs](../roadmap.md#first-dependency-graph). Put the image recipe in one package.
   Execute a host graph and a separately authored guarded Wasm kernel. Reuse the same bytes.
   Keep each host's consent separate. Only then compare newer execution routes.
3. **An asymmetric transition, a secondary plate and a tracked cutout.** Use SP232, SP109 and
   SP293 to separate ordinary two-sided rendering, external reads and analysis permission.
   Reject the wrong angle, source, side, timestamp or output. Include a closure over a stale job.
4. **A full editing workflow in each app.** In EffectCraft transfer selected easing without
   overwriting other keys. In FilmCraft analyze a recording and propose two ripple cuts with one
   undo. Make the custom panel optional. Keep the base project isolated from tentative edits.
5. **Promote reusable capabilities individually.** A deterministic trail, a designer with editable
   controls, a particle scene, an import or export codec and a local model each have their own
   dependencies. For each, use an inventory success and refusal before widening the offer.

## Why these products

The lists select major, representative and technically demanding add-ons. I found no comparable
cross-vendor install, sales or usage ranking. A top-100 market-share claim would be misleading.
I used public recommendations, studio use, host directories, product documentation and coverage
of distinct professional workflows. A specialist or historical product can be a useful stress case
with limited evidence of current prominence. The two study notes identify weaker evidence.
An opened source documents what someone offers or describes. The proposed implementation and
resource estimates are ours. No compatible plugin binary, copied underlying algorithm, vendor
asset pack, exact visual result or performance level is implied.

The [AE evidence ledger](ae-evidence.md) pairs every ID with its selection signal and a
documented operation. Studio choices, retailer positions, discussion frequency and directory
entries carry different weight. The [additional cases](ae-evidence.md#additional-cases)
stay outside the 100. The [Premiere ledger](pr-evidence.md) finds 15 repeated selections
across seven shortlists. Keep PR053, PR088 and PR094 as research controls. For examples
with Premiere host evidence, substitute [PX01–03](pr-evidence.md#additional-cases).
All 16 PX cases stay outside the grades. The [six initial changes](pr.md#six-changes-to-the-assessment),
[five editing revisions](pr.md#editing-revisions),
[crop correction](scene-inputs.md#crop-and-rolling-shutter) and [pack choice](media.md#four-grade-changes)
turn on the input, output or precision the named task requires.

### Same name, different question

| Product | Two entries | Why a shared package can still need different work |
|---|---|---|
| Sapphire | AE001, PR031 | The broad composition and transition builder requires parent ownership of temporal work. A narrower single published lane and one active child preview fit D129. |
| Magic Bullet Looks | AE032, PR035 | A display-only preview can show two predetermined orders. Computing plugin-visible statistics over an uncommitted draft is a different permission and output. |
| Neat Video | AE037, PR041 | A five-sample 1080p plan is a bounded first case. Nine 8K input pictures exceed the texel ceiling even at one read per picture per output pixel. |
| Lenscare | AE031, PR057 | EffectCraft can request an eligible auxiliary depth plane. FilmCraft needs a separately identified and calibrated picture. |
| Twixtor | AE038, PR046 | Interpolation can be shared. Clip duration, retime keys, linked sound and source handles belong to the editor. |
| AfterCodecs | AE095, PR085 | Encoding is only one step. Queue settings, source ranges, actual audio feeds and guarded publication still require host integration. |

## Search and verify

Run from the `plugins-home` root. The first command recounts both product tables and all joint
Sapphire outcomes. The next commands look up an exact ID and search all three tables. Search
checks the entire corpus before returning any matches.

```sh
cargo run --offline --quiet --manifest-path tools/xtask/Cargo.toml -- video docs/system/video
cargo run --offline --quiet --manifest-path tools/xtask/Cargo.toml -- video docs/system/video SP293
cargo run --offline --quiet --manifest-path tools/xtask/Cargo.toml -- video docs/system/video "Neat Video"
```

The Rust checker verifies schema, contiguous IDs, cell safety, names, distinct tests, grades and
source format, including each Sapphire manual slug. It cannot judge the evidence, prove speed,
verify network reachability, compare vendor output or grant an app capability.
