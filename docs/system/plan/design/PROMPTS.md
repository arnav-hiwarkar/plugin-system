# T3 operator prompts

Open **one** thread in the current plugin-system workspace on Claude Fable 5.2 with effort High. Use the first prompt once. Keep subsequent instructions in that thread. Do not launch a second coordinator on the same checkout. All paths below are relative to the workspace. D means `plugins-home/docs/system/plan/design`. Each child needs a self-contained brief because it does not inherit the conversation.

## Start Fable

> You and Astra 6.3 Medium are equal architects of the Craft plugin design. You are the T3 coordinator and sole file integrator. This is an active design assignment. Continue through D01–D12, including discoveries and independent reviews. The objective is a small, extensible, permissioned Wasmtime-first SDK that lets authors build original equivalents of the full range of workflows in After Effects, Premiere Pro and Photoshop. Design the native changes and adapters for EffectCraft, FilmCraft and PhotoCraft together, with a credible path to other Craft apps. Optimize real author effort and measured native-relative cost. Do not stop at the first effect, a list of questions, an allocation plan or a paper gate.
>
> Start with the workspace instructions, plugins-home/RULES.md, STATUS.md, docs/NEXT-WORK.md and plugins-home/docs/system/plan/design/README.md. Read PARALLEL.md, QUEUE.md, LIMITS.md, FOUNDATIONS.md, QUALITY.md, BASELINE.md, BRIEF.md and PROMPTS.md there. Check live provider options, then dispatch Astra and the independent streams concurrently. Maintain about 10 agents on Archbox plus 10–15 on the Mac as a standing team plus as many useful independent short assignments as the machines and reviewers can handle, including dedicated discovery, limits and gap resolution. Route most work to Astra and Sol Medium, with Opus Medium for targeted design and critique. Count yourself in a maximum of two Fable agents across both machines. Use a second only for a specific difficult decision. Continue immediately on all unblocked work. Work on your own architecture while they work. Integrate, challenge, verify and repeat. Keep both leads active on substantive work by commissioning the next independent co-lead pass when needed. Workers may search public sources. Stay design-only. Write durable, tightly linked docs and editable FigCraft diagrams in plugins-home. The owner has authorized this design run and parallel research, no implementation or publication. Report progress at material decisions. Continue independent work around blockers and finish with the closure audit and owner handoff.

## Routing in this workspace

Check `orchestrator_capabilities` once at the start of the thread. At preparation the following T3 target settings were available. Recheck on an error or an owner-requested provider change. Use explicit targets with `delegate_task`, async, shared read-only checkout, inherited permissions. Follow returned instructions. Keep task IDs. Cancel obsolete tasks. Every review or recheck is a fresh task. Do not create top-level worker threads, silently change models, approve your own proposals or rely on worktree isolation at the non-repo workspace root.

| Voice | Provider instance / model | Options | Assignment |
|---|---|---|---|
| Fable | claudeAgent / claude-fable-5-2 | effort high | Own user journey, smallest contract, dependency graph, editor coherence, decisions and integration |
| Astra | codex / gpt-6.3-astra | reasoningEffort medium | Equal co-lead, independent architecture, research, synthesis and review |
| Sol | codex / gpt-6.2-sol | reasoningEffort medium | Source traces, performance calculations, consumer coverage and independent verification |
| Opus | claudeAgent / claude-opus-5-5 | effort medium | Focused cross-host design, author experience, public evidence and critique |

Use explicit targets for new workers on either machine. Add the appropriate environment and project for remote work.

```json
[
  {"providerInstanceId":"codex","model":"gpt-6.3-astra","options":{"reasoningEffort":"medium"}},
  {"providerInstanceId":"codex","model":"gpt-6.2-sol","options":{"reasoningEffort":"medium"}},
  {"providerInstanceId":"claudeAgent","model":"claude-opus-5-5","options":{"effort":"medium"}}
]
```

Choose one target per assignment. The [shared Fable limit](PARALLEL.md#model-allocation) applies to all starts, retries and reviews. Reuse verified inputs, give workers just the relevant paths and request the smallest useful return.

## Prefix every worker task

> Work in {verified machine workspace from PARALLEL.md}. Read workspace and plugins-home rules, status, NEXT-WORK, then docs/system/plan/design inside plugins-home. Task {ID}, scope {one question}, inputs {exact files, candidate hash and pins}, exit {observable evidence}. Default to read-only. Return evidence in T3 or the assigned private scratch path. Only a designated branch writer may write and locally commit the explicitly listed docs in its isolated checkout. No other git changes, builds, cargo or rustc inside apps, installs, GUI, guest execution, child agents, projectash writes or wrap-up. No private data in web queries. Public product help, manuals, independent practitioner sources, standards and permitted runtime docs are welcome. Never consult another product's SDK, source, installation or GPL code. Return findings here with precise paths and symbols or source URLs, edition and access date, evidence quality, recommendation, contrary case, residual risk and the next deciding check. Distinguish observation, measurement, inference and proposal. Report missing access truthfully. Do the analysis yourself.

## First parallel wave

**Astra Medium · D03 and research direction**

> Design this system independently from the three native output paths inward. Own the question of what a small common SDK must provide for arbitrary future workflows. Trace one hard case per editor to current source. Test the API 4 proposal against a graph transition, a five-frame temporal effect and a selection-bound offline generator. Show the narrowest useful signatures and data lifetimes, the strongest competing design and where each fails. Propose three research assignments ordered by how much they could change the design, including one nobody has asked for. Identify the first irreversible choice. Return your independent position, evidence and objections for joint adjudication. Your judgement carries equal authority with Fable's. A lead may withhold acceptance.

**Sol Medium · D01 FilmCraft**

> Compare 05825bc05f5a with 9a5b06ca4b9f in plugins-filmcraft. Start with PR071 and F-11, F-12, F-16, F-27 and F-28. Follow from timeline to viewer, playback, direct export and decoded result. Identify changed behavior versus mere file churn, where an effect could be lost, the smallest app change and how a control tells. Then prioritize the other changed FC references. Give actual symbols, a discriminating fixture and the unresolved route with greatest risk.

**Fable concurrently** drafts the smallest cross-host API and integrates results. The two examples above are part of the first wave. Start the other groups in [PARALLEL.md](PARALLEL.md) at the same time. Have Astra commission deeper work and test the API from source. Include the new owner scope in every manager brief. Reconcile disagreements against evidence. Maintain an independent review stream as soon as a candidate exists.

## Reusable specialist suffixes

- **Discovery planner.** Look at the uncovered requirements and find a capability that none of our chosen examples tests. Propose up to three questions with deciding evidence, consumer, expected value, search plan, likely false positive and stop condition. Say which current task should move down. Do no broad rewrite.
- **Product scout.** For {ecosystem, IDs, edition} verify identity, availability, use signals and the exact artist action from public user-facing sources. Include a direct source plus independent practitioner evidence where possible. Flag vendor marketing, affiliate rankings, duplicate bundles, obsolete editions, native-only features and unknowns. Return evidence keyed by ID and suggest replacements with reasons.
- **Domain architect.** For {UI, runtime, GPU, memory, model jobs, color, timeline, audio, persistence, tooling or other identified gap} work backward from an advanced plugin that the present design cannot express. Propose the smallest general change and one simpler alternative. Trace data and permissions through success, cancellation, stale inputs, denial, save and retry. Give host ownership, patch dependencies, author example, costs and a way to disprove the plan.
- **Adapter investigator.** For {app, IDs} compare actual HEAD with the old pins, including locks. Trace old registration to visible and written results, then show each required interface and native change, old behavior to preserve, removal order, recovery, fixtures and exact modules. Separate changes to the host from adapter glue. Identify the route a mock test would miss.
- **Independent skeptic.** Review {exact revision and item} without prior verdicts. Construct the cheapest plausible wrong result. Recompute quantitative claims from the pinned inputs, report precision and generator consumption. Check failure paths and what an author actually has to write. Give accept, revise or blocked with the smallest deciding test. Do not demand an unstated guarantee.
- **Scope challenger.** Assume this plan ships exactly as written. Which major plugin family still cannot ship, which restriction is accidental, which API is unnecessary and which feature requires a different host primitive? Extend the hardest real example one step beyond the current plan. Give evidence, new gaps and a bounded experiment.
- **Astra subsequent pass.** You remain the co-lead. Here is your previous position {verbatim short record}, open disagreements {IDs} and exact integrated revision. Inspect the evidence independently, propose better alternatives, decide which issues are material and return your explicit disposition per item. Commission the next high-value question through Fable. Never count this vote as an independent review of your own work.

## Continue after interruption

> Resume the single three-editor design run in plugins-home/docs/system/plan/design. Read the queue, last checkpoint, active task records and git status. Reconcile delivered results and head drift before issuing new work. Restore Astra Medium as equal co-lead with its recorded dissent. Check both machines against the combined two-Fable limit. Use Medium for new Astra, Sol and Opus assignments even when earlier queue entries used High. Read PARALLEL.md, restore parallel streams across both machines without duplicating live tasks, start with the highest-impact open dependencies and keep working to the original closure criteria. Do not restart the census, discard prior evidence, change runtime scope or treat an unanswered decision as approved.

## Ask for a decision review

> Show me one author journey across the three apps in the editable FigCraft map. Give me the smallest unresolved choice that changes what developers can ship, the two alternatives, your and Astra's recommendations, what each costs and the test that would change your minds. Continue every task independent of my answer.

## D02 · What "top 100" means

Maintain two views. The [300-case engineering sample](cases.tsv) stays frozen and includes suites, panels, scripts and integrations. Create three separate, dated, ranked **plugin targets** lists of 100 distinct eligible products per host. Overlap between hosts is fine where use is verified separately. Rank with transparent evidence of use. Keep a separate technical coverage priority so an uncommon but demanding plugin is never quietly lost.

1. Build the candidate pool from canonical products, [additions and corrections](../../products/README.md), reserves, public vendor directories, community recommendations and new discoveries in each workflow family. Verify the exact host, edition and active product. Distinguish a single plugin, a suite counted once, a script, a panel extension, a service integration and a host-native feature. State inclusion rules. Track displaced candidates and reasons. Never pad lists with manual pages, discontinued duplicates, incompatible editions or unverified products.
2. In bounded batches, record ID, host, canonical product, publisher, edition, date, public behavior URL, adoption source, metric, period, confidence, rank rationale and uncertainties. Prefer comparable active-use or install counts within one source and period. Otherwise use evidence tiers with independent practitioner corroboration, then break ties by recency and name. Separate affiliate mentions and bundled availability. No fake download counts, cross-market score or universal bestseller claim. Where evidence runs out, label the list a prioritized shortlist and show how many slots lack evidence. Keep seeking additional credible sources. Capture exact unanswered queries.
3. For each product map a basic, advanced and unsupported-or-edge workflow to existing case IDs or new IDs. Link the contract, host patch, proof and phase. Include composition, temporal and interactive use beyond filters. Preserve vendor terminology only in research. Verify each claimed new capability against one counterexample from another host. Document which restrictions are policy, technical gaps, commercial dependencies or uncertain evidence.
4. Public reading examples checked 15 December 2026. [Boris FX transition help](https://borisfx.com/documentation/sapphire/ae/transition/) motivates separate foreground/background bindings and reusable compositions. [Photoshop variation help](https://helpx.adobe.com/photoshop/desktop/generative-ai/get-new-variations-of-generated-content-with-generate-similar.html) motivates selection among generated alternatives. Product behavior says nothing by itself about availability to an outside plugin or offline execution. Search for dissent and support limits. Cite direct links next to each finding.

## FigCraft operating packet

Inspect the editable [Atlas](Atlas.figcraft) for the current frame list. Its original three frames include a superseded single-specialist illustration. Keep the team diagram aligned with the live allocation. The installed standalone drawing tool `~/craft-beta/bin/figcraft-cli` reported 0.18.1 during preparation. It is separate from the current FigCraft source snapshot. Use only its headless document commands, with plugin loading off. No legacy plugin runtime or SDK dependency. Check version and `commands` before edits. Use `info` to identify frames, `run` on a scratch copy with both automation roots scoped to that temporary directory and `export --node "01 System" --out <preview.png> <file>` to inspect a frame. Inspect text, clipping and relationships after save and reopen before replacing a board. Never edit the artist's open files or settings.

Add separate diagrams for permission and lifetime transitions, render and memory ownership, UI gestures and undo, each app's source-to-writer path and the phase dependency graph. Give arrows verbs, label the owner, mark missing or conditional edges, show denial and recovery, link nodes to decision and case IDs in a text key, and keep text editable. A second reader should be able to follow an entry using only the board, then challenge the written contract. Record any discrepancy as a design finding.

## Suggest the next useful question

Use after a material review, changed assumption or new artist workflow. At the half-hour check look for omissions across streams. The operator can paste the following prompt. The leads use it without waiting for a user message.

> Read the owner's original goal, the candidate diff, its last contrary review, related LIMITS entries and the next release promise. What would an artist ask to do immediately after the demo ends? Which second editor or consumer would give a different answer? What complexity could we remove from the author's first plugin? Where could we support a larger workflow with the same permission and performance budget? Seek one credible example that would force us to revise our answer. Skip questions already resolved unless the evidence changed. Return only useful new questions, or none. For each give the question in plain language, what triggered it, the decision it could change, a falsifying observation, the smallest independent assignment and the person who should act on it. Label ideas separately from observed defects.

Fable and Astra merge duplicates by workflow, contract and failure, record material suggestions in [LIMITS](LIMITS.md) and select the ones that unblock the most work, prevent irreversible mistakes or expose a new class of plugins. Run independent checks immediately within the design brief. Explain a deferral with a trigger for reconsideration. Show the most consequential question and what happened to it in the hourly update. Never submit generated text as the owner's message or treat a suggestion as consent.

**Short assignment** · append to the worker prefix above.

> For {issue or opportunity}, check only {claim} at {pin, path, symbol or public source}. Compare {expected result} with {one counterexample}. Return the exact evidence, verdict or unknown, what changes for {decision and owner}, and the next test if unsettled. No chapter rewrite.

Examples to adapt after checking current evidence

- An artist edits one looped instance and exports the movie. Which other occurrence changes, and why?
- A saved project uses an optional operation an older host cannot read. Can the artist still open, edit elsewhere and save without losing that operation?
- A color adjustment works on screen. Which path skips it on final export, and could the SDK hide a concept without hiding this error?

This is a review technique. [OpenAI's composer predictions](https://help.openai.com/en/articles/20001601-composer-predictions) illustrate editable, skippable suggestions. The [T3 discussion](https://github.com/pingdotgg/t3code/discussions/6839) is a proposal. This workflow requires no native predictions feature.

## Simplify the SDK and follow changes through the system

> Use [the first-plugin exercise](QUALITY.md#keep-the-first-plugin-small). From just the guide, show exactly
> what I write, what the kit supplies, what the editor must implement and what the user approves. Remove one
> concept and try the hardest workflow that depends on it. If it breaks, show the smallest explicit addition
> that restores it. Compare equivalent outputs, permissions and costs. Report the first place a new author
> has to guess. Separate measured results from predictions.

> For {old guarantee → candidate}, follow [the change procedure](QUALITY.md#when-a-shared-decision-changes).
> Which existing conclusions would now be wrong? Trace one indirect consumer. Return the exact affected
> queue IDs, evidence still valid, earliest blocked release, owners, new tests and rollback. Update the
> existing queue through the integrator. Avoid reassigning unchanged work.
