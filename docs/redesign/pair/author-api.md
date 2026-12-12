# Craft extension SDK · author reference

Proposed Rust-like interfaces for [ADR 0002](../../decisions/0002-portable-plugin-kit.md). [SDK.md](../SDK.md) specifies the package format and turn ABI. [Contracts](../contracts.md) specifies the validation and publication boundary. This reference connects those contracts to everyday authoring. Host support is earned per operation and placement. The [pair queue](queue.md) starts with the spatial effect; the command, panel and text observer have separate proofs.

## Project, types and generated contracts

Use a standalone Cargo project with a locked `craft-plugin` dependency and a `Craft.toml` for package ID, version, display metadata and release targets. Put each contribution in a typed entry declaration, with ordinary Rust functions and library crates for reusable logic. Entry declarations identify required and optional operations, phases, maximum rights, semantic variants, parameter and state schemas, placement and message keys. Request only rights the contribution needs.

| Source | Generated output |
|---|---|
| Versioned operation description in the kit | Rust argument and result types, phase-specific SDK contexts, adapter registration and validators, wire schema, error reference, fixture requirements and documentation. |
| Author entry declaration and parameter/state derives | Statically inspectable descriptor, canonical manifest fragment, required and optional operation report, argument and parameter reference, localization inventory and test stubs. Docs show units, defaults, domains, legal phases, requested access, saved IDs and absence cases. |
| App adapter's registered and qualified operations | Versioned host offer and compatibility reference. Offers include scheduling, numeric, resource, UI and placement constraints. Keep live policy, selection and consent separate from the static offer. |

The package tool compares descriptors and actual module exports and imports. The same parser and contracts drive installation, compatibility checks and generated docs. Author prose adds examples and reasons; it cannot broaden the effects recorded by the contract. Author tooling reports public calls and package eligibility. The host checks every decoded request and result, including hand-authored modules and deliberately false declarations.

Package format, turn ABI, operation version, saved schema and execution semantics evolve independently. Operation revisions accept compatible minors within a major. Changes to units, effect scope or guarantees require a new major. Use stable entry, field and choice IDs, and localization keys for display copy. Give numeric fields finite hard ranges, optional soft ranges and explicit units; specify animatability, point/color space and clock domain where applicable. Store choice IDs and typed asset references, with relink performed by the host. An unknown saved choice survives intact and receives a diagnostic. The host generates inspectors, preset validation and parameter documentation from one schema. Controls may show mixed values without converting them into a write.

Contexts expose phase-legal operations only. A snapshot handle identifies a typed host object in an authorized projection. It expires with its turn or explicitly declared lease. A proposal's local result can name a prior creation inside that proposal only. A longer-lived bookmark needs a fresh authorized resolve. Keep opaque resource, target and time tokens out of persistent guest data. The host independently checks types, incarnation, generation, scope and revision before use.

```rust
type Turn<T> = Result<TurnStep<T>>;

enum TurnStep<T> {
    Complete(T),
    Yield(ServiceRequest),
}

enum Availability<T> {
    Ready(T),
    Unavailable(Reason),
}

enum Reason {
    Unsupported(OperationRequirement),
    PolicyBlocked,
    PermissionRequired(Right),
    NoSelection,
    AmbiguousSelection,
    MissingDependency(EntryKey),
    PinnedReleaseUnavailable,
    UnavailableHere(ContextReason),
}

fn optional<O: Operation>(&self, op: Optional<O>) -> Availability<Bound<'turn, O>>;
fn query<O: Operation>(&self, op: Bound<'turn, O>, input: O::Input) -> Turn<O::Output>;
```

A missing required operation makes its entry incompatible. A denied required right leaves it disabled. Optional operations with extra rights start off. A compatible operation may still be unavailable for the document, selection or placement at hand. For example, a missing mask is an input result; an unsupported mask operation is an offer result. Missing approval and revoked work are distinct. Surface the reason and choose a declared usable alternative, or disable just the dependent action. Persist the selected semantic variant when it changes document output. Scheduler pressure, device loss and revoked rights cannot select a different saved variant. The SDK exposes only the authority projection admitted for this call. Where revealing a resource's existence would reveal protected data, report the same scope refusal whether it exists or not.

## Contribution interfaces

A package can combine entries with independent authority and scheduling. Each entry declares a persistence class: transient, host-materialized edit, live instance or owned object with a fallback. Presets and other data contributions need no executable module.

| Contribution | Author entry point or declaration | Host-owned work and result |
|---|---|---|
| Preset, template, asset, style, settings or help | `Data<S> { schema, resources, placements }` | Validate schema, assets and localization statically. Apply a preset through the same edit validation as manual input. Settings are typed, scoped values. Help is inert host-rendered content. |
| Command or confirmed form | `invoke(cx: Command, input: Args) -> Turn<Proposed<Edit>>` | Bind menu, palette, context or shortcut placement to one action. A picker or form yields back to the host, then resumes with rechecked scope. Publish once on the document queue. Read-only commands return a bounded value. |
| Panel, inspector extension or custom content area | `reduce(cx: Surface, event: Event<Action>) -> Turn<SurfaceUpdate<Model, Action>>` | Manage placement, interaction and typed snapshot/patch delivery. A declared edit action can return a proposal or staged preview using the panel's own typed context. |
| Viewer tool, brush or overlay | `sample(cx: Tool, event: Gesture<Sample>) -> Turn<ToolUpdate>` | Own capture and coordinate mapping, with bounded samples and an accessible semantic equivalent. A passive overlay returns visuals. A tool may draft an edit of its declared family and request one commit on End. |
| Effect, transition, generator, geometry/graph operator, formula or replayable computation | `plan(cx: PlanContext<I>, request: OutputRequest<P>) -> Result<Plan<I>>`; custom work `run(inputs: Resolved<I>, out: Staged<O>) -> Result<()>` | Supply versioned typed inputs, plan dependencies, schedule bounded work, validate outputs, and publish them. Transitions bind both sources and progress. Generators receive their declared inputs. History, side inputs and clocks are explicit. |
| Audio processor or instrument | `prepare(spec: AudioSpec) -> Result<Prepared>`; `process(state: &mut Prepared, block: Block, events: Events, out: StagedAudio) -> BlockResult` | Negotiate format, block size, latency, tail and transport; own callback and worker handoff. Prepared work has preallocated buffers and bounded execution. An offline offer cannot satisfy a real-time requirement. |
| Observer, lint or analyzer | `observe(cx: Observe, change: Change<F>) -> Result<Findings<F>>` | Deliver bounded, scoped invalidations and authorized projections with a cursor. The result names anchored findings and proposed fixes. The host owns review and applies accepted fixes with fresh validation. |
| Background analysis, batch or asset preparation | `run(cx: Job, input: JobInput) -> Turn<JobResult>` | Assign budgets, permit queries through bounded turns, coalesce progress, and keep a terminal result. Findings or edits carry the input revisions. An action may start a job through its own declared operation; jobs cannot borrow the action's rights. The first proof can keep analysis in the same entry and off the UI lane. |
| Host event hook | `on_event(cx: Hook, event: HostEvent) -> Turn<HookResult>` | Register exactly the advertised event, phase, deadline and fail policy. Save/export preflight may report bounded findings or failure where the host advertises that behavior. It cannot acquire focus, prompt inside a save, or publish a hidden side edit. Post-event notifications observe committed results. |
| Importer, exporter or codec | `decode(input: ReadAsset, sink: StagedImport) -> Result<ImportSummary>`; `encode(input: ExportSnapshot, sink: StagedOutput) -> Result<ExportSummary>` | Supply named checked source or destination slots. Decode into a validated value or one destination proposal. Encode into private staging. Advertise publication granularity and report actual results per slot. |
| Document-owned widget, object or live field | `update(cx: Owned<SelfSchema>, event: OwnedEvent) -> Turn<OwnedUpdate<SelfSchema>>` | Bound authority to its own instance, state and allowed object changes. Save typed state and fallback; apply validated deltas in history and collaboration. Timer and focus requests go through the host. Other functions use the transform or replay profile above. |
| Pure state migration | `migrate(input: OldState<From>) -> Result<NewState<To>>` | Give the approved target digest a bounded copy in a fresh isolated invocation, validate schema and parameter/keyframe mappings, preview any change, and commit an explicit replacement. |

A `Turn<T>` can complete, fail, or yield a typed service request where the phase permits. The SDK's async helpers lower picker, form and job completion to authenticated continuations. The operation contract and host policy decide whether an admitted action can commit a scoped proposal directly or must pause for review of the exact effects. A gesture authorizes only its own input and target. A form describes its fields and validation keys; the submit turn receives typed input and the revalidated original target. A closed picker returns cancellation. Hooks and UI may subscribe only to advertised topics and field masks. Timers are host-scheduled, declared with bounded frequency, tied to a live scope, and suspended with hidden visual work. Reducers may also return `Unchanged` for an irrelevant event. A transform's resolved execution, audio blocks, owned-state migrations and deterministic replay have no interactive services. Portable media work uses a small validated plan, or bulk tile/block views where a custom kernel is required. The host owns buffers, allocation and scheduling. Use batch requests and bounded regions, and leave callback deadlines with the host. Report workload-specific latency and copy counts against the equivalent built-in using [the performance qualification](../performance.md). Engine, GPU tier and offline availability are properties of the binding. Desktop uses Wasmtime, browser work uses a wasmi worker, deterministic replay uses the pinned wasmi profile, and isolated native is offered only after the platform proof and explicit execution-class approval.

## Modules, lifetime and approvals

Cargo links shared algorithm libraries into the build. Multiple entries may name the same verified module bytes; share immutable code and read-only packaged assets by hash. Validate imports, exports, ABI feature profile and entry dispatch at link/activation. The portable turn ABI admits zero guest imports, start functions and shared memories. The linker provides neither WASI nor a symbol namespace for other contributions. Family services are typed turn requests. The service catalogue excludes guest networking and runtime code loading across packages. A declared data dependency uses an exact content hash and a reviewed schema, and cannot activate code.

Each binding has an isolated runtime and storage namespace. Store identity includes app, profile, installation, digest, entry, execution class and generation, plus invocation or surface ownership where relevant. Use fresh mutable memory for unrelated invocations; explicitly bounded panel sessions, parked turns and prepared streams retain only their own state. A structured model retained between turns is scoped to the exact authorization projection. A narrower or changed read set retires its store, model, continuations, queues and scratch namespace before fresh access, even in the same document. See [scope retirement](panels.md#narrowing-a-projection-is-a-revocation). For continuity across digests, copy only a schema-checked private state value after separate user authorization; clear leases and pending work. Compiled code caches never carry live state. The runtime authenticates every message's sender; guest payload fields cannot substitute another entry, invocation or grant.

Inspect and install run no guest code. A data-only entry uses the same activation and validation gates for applying its data. Approval is explicit in the trusted host UI for each app, installation, digest, entry, execution class and resolved rights. Changing the content digest always requires explicit approval, even when permissions and version strings match. Transport-only repacking keeps the same verified content identity. A changed binding that adds rights or switches execution class needs separate approval even at the same content digest. Enabling or switching is separate from permission compatibility. Files, document open, automation, debug tools, guest-drawn controls and synthetic input cannot give consent. Installing or building new bytes stages a candidate. The previous selected release stays in service when policy allows until the user approves and switches; a new release may become the default for new instances. Rebinding a saved instance is always explicit and undoable. An earlier approval for the exact old digest can be reused only if still valid and the user selects that release. Switching the default does not retire old pinned releases that remain enabled and approved.

Use three distinct identities: a stable package ID and entry ID for declarations, a stable host-assigned instance ID for a particular application, and the exact content digest plus semantic and state versions for the saved executable pin. The author-declared package ID is a claim. The host tracks local installation lineage separately, and copying a package ID gives no access to that lineage's private data or grants. Persist schema, parameters, animation, opaque state and optional fallback with the pin. Duplicate allocates a fresh instance ID; reorder preserves it. A missing or unsupported pin stays inspectable and survives a save without resolve-by-name, version substitution or loss. Restore the same approved digest, explicitly rebind with validated migration, or bake through a host-owned action. Preview may display a labeled placeholder or valid bake. The first pair blocks final output for affected unavailable instances. Undo restores the recorded document state and pin; it never restores consent.

A parked request releases the worker execution slot and holds no document lock. It retains a bounded lease. Replies match binding, generation, invocation, ticket and sequence, and are admitted only after current scope and revision checks. Busy admission, supersession, expiry, close, crash and revoke settle their work with a terminal status. Cancel is host-driven and may use cooperative checks during bulk work. A deadline or revoke also has enforced interruption and cleanup. Advancing the grant generation and checking permission at publication share an ordered boundary. Cancel affected requests, subscriptions, previews and publications; drain resources before reporting Stopped. Already committed document content remains in history. External publication with uncertain acknowledgement returns an outcome ID for reconciliation. Repeating the same operation ID with identical payload can return a retained receipt; an unknown outcome never authorizes a blind retry.

## Surfaces and composition

Declare panel placements with stable surface and slot IDs, required semantic controls and optional alternatives. Authors can offer a docked/floating surface, add content to an offered slot, or offer a replacement for an explicitly replaceable slot. Only a user can choose a replacement, scoped to the approved digest and workspace. The built-in panel remains callable through trusted workspace controls and safe mode. Fall back to it on missing, revoked, failed or incompatible replacement. Existing layout data cannot activate a replacement from a changed digest.

A surface returns bounded renderer-neutral snapshots or revisioned patches against an accepted base view, plus semantic actions. Keys survive reordering, localization and layout changes. The SDK offers an explicit reducer model owned by the surface. The host matches each reply to its view base, input sequence range and dependency revisions. It accepts the entire validated update or refreshes from a new snapshot, leaving newer unacknowledged input intact. Close, retirement and replacement retire old view and gesture IDs. Hidden surfaces can refresh on open and idle surfaces invoke no guest code. Edits go through a typed action bound to the authoritative target and accepted view. The host owns input origin, focus, capture, IME, localization, accessible action routing and the displayed draft. Custom content can return a bounded drawing list with scoped assets, hit regions and keyboard-operable semantics. Chrome, approval, publication and recovery are host surfaces. Use the common trusted Craft UI renderer through versioned app bindings, keeping the renderer abstract in the SDK. [Interaction](interaction.md) and [UI](../ui.md) provide the rendering and accessibility details. For plugin gestures this design uses staged preview and a single commit, and for reload it requires approval of each changed digest.

### A panel and its effect share document state

A typed `EntryRef<P>` is a declared dependency identifier. It is neither a call target nor a grant. The host resolves it only within that panel's approved installation and exact package digest, and checks the sibling is independently active for its own binding. It can return scoped availability and a typed projection of the selected object and its matching instance. The panel declares selection and effect-parameter read/write rights. The effect declares bound image input and plan rights. Preview and final rendering are scheduled under the effect's binding. The effect consumes validated typed parameters, and the panel receives only the projection, status or receipt its own operation allows. Any image preview shown to the author needs its own scoped output/preview operation; the simple panel uses the app viewer.

A panel cannot install, activate, run callbacks in, or access private state from the effect. Parameter writes carry values only. A parameter such as an asset reference can name a previously bound resource but cannot mint a lease or make the effect resolve a path. Resolve any parameter-driven dependencies against the effect's declared inputs and current authority. The host checks the panel's target, rights, action, expected value or revision and effect pin at preview and commit, under the same serialization as a change to either binding. Staged pixels go to the viewer for that gesture only and are discarded if either binding is invalidated. Panel cancellation leaves the previous renderable document state. Once a parameter is committed the effect uses it normally, even with the panel closed or disabled. In the other direction, an unavailable effect disables the panel's dependent action with a typed reason. Approval for a new panel digest cannot retarget an older pinned effect. The paired operation scopes to its own exact digest. A built-in inspector can still provide edits for a separately authorized older pin.

A menu command is a separate entry with its own edit operations. A panel button can perform a declared panel edit. An advertised host action invoked from a panel retains the panel's principal, with effects independently resolved and checked against the panel's rights. It cannot synthesize a command, relay a handle, forward a continuation, or adopt the command's authority. The example uses a panel edit only. Share helper code and schemas at build time. Share live data between entries through specifically authorized, visible host state. The first pair has no generic message bus.

## Example · Paper Light for EffectCraft and FilmCraft

This is one archive with three independent entries. The same image entry targets a supported EffectCraft layer and a FilmCraft clip or adjustment layer with a host-approved placement. With the selection absent or ambiguous, both interactive entries explain the condition. Names, localization keys and numeric defaults below are illustrative.

```rust
#[derive(Params)]
struct GlowParams {
    #[param(id = "strength", label = "glow.strength", default = 0.35, animate)]
    strength: UnitInterval,
}

#[craft::effect(
    id = "glow", params = GlowParams, state = 1,
    requires(image::BoundInput, image::Highlights, image::Blur, image::Add),
    rights(image::ReadBoundInput)
)]
fn glow(frame: Frame<'_>, p: GlowParams) -> Result<ImagePlan> {
    let light = frame.input().highlights(0.7)?.blur(Length::source_pixels(18))?;
    frame.input().add_scaled(light, p.strength)
}

#[craft::command(
    id = "add-glow", label = "command.add_glow", placement = Menu::Effects,
    requires(selection::SingleImageTarget, effects::Insert),
    needs_entry(Glow), rights(selection::ReadImageTarget, effects::InsertSelected)
)]
fn add_glow(cx: Command<'_>) -> Turn<Proposed<Edit>> {
    let target = cx.selection::<ImageTarget>().single()?;
    let effect = cx.ready_entry(Glow)?;
    cx.propose(msg!("undo.add_glow"), |edit| {
        edit.insert_effect(target, effect, GlowParams::defaults())?;
        Ok(())
    })
}

#[derive(UiActions)]
enum GlowAction {
    Strength(ParamGesture<UnitInterval>),
}

#[craft::panel(
    id = "glow-controls", label = "panel.glow", placement = Panel::Dockable,
    requires(selection::SingleImageTarget, effects::ReadParams,
             effects::EditParam, ui::ParamSlider),
    optional(effects::EditAtHostTime => effects::KeySelectedParams),
    needs_entry(Glow),
    rights(selection::ReadImageTarget, effects::ReadSelectedParams,
           effects::EditSelectedParams)
)]
fn glow_controls(cx: Surface<'_>, event: Event<GlowAction>) -> Turn<SurfaceUpdate> {
    match event {
        Event::View => {
            let target = match cx.selection::<ImageTarget>().single_status()? {
                Availability::Ready(target) => target,
                Availability::Unavailable(reason) => return cx.show(status(reason)),
            };
            let glow = match cx.entry_status(Glow) {
                Availability::Ready(glow) => glow,
                Availability::Unavailable(reason) => return cx.show(status(reason)),
            };
            match cx.params(target, glow).selected_or_only()? {
                Availability::Ready(instance) => {
                    let param = instance.param(GlowParams::STRENGTH);
                    cx.show(slider("strength", msg!("glow.strength"))
                        .bind(param, GlowAction::Strength)
                        .keyframe_mode(cx.optional(effects::EDIT_AT_HOST_TIME)))
                }
                Availability::Unavailable(reason) => cx.show(status(reason)),
            }
        }
        Event::Action(GlowAction::Strength(gesture)) => {
            cx.parameter_gesture(gesture, msg!("undo.glow_strength"))
        }
        _ => cx.unchanged(),
    }
}
```

The derive generates the `Glow` entry reference and typed `GlowParams::STRENGTH` key. `selected_or_only` resolves an explicitly focused matching instance, or the only match on the selected owner. For several unfocused matches the host asks the user to focus the intended instance. It never falls back to the topmost effect or a stack index. A missing effect yields a status and the user can run **Add Glow** through its normal command entry. If only the effect is approved the user can still use the built-in effect browser and inspector; the command and custom panel are optional contributions.

A bound slider carries the typed parameter address from the accepted view. Begin records the stable instance, original value, revisions, and host playhead token when applicable. Update modifies a private parameter layer for the viewer; repaint and programmatic value changes emit no guest edits. End carries the final accepted value and publishes one validated edit with one undo label. Escape, capture loss, undo during the draft, conflicting edits, removal or revoke discards the draft with zero history. An unchanged final value creates no history. The effect never sees a pending parameter as ordinary final-render state. A live animated parameter requires an offered and authorized edit at the captured host time; if unavailable, disable that action. An unanimated parameter can still use an ordinary value edit. An optional keyframe operation cannot silently convert an intended key edit into a global value edit. Turning off animation or deleting its keys remains a distinct host action.

EC's `project/src/props.rs::{PropGroup, GroupKind}` and FC's `project/src/effect.rs::EffectInstance` represent different instance models; FC `project/src/track.rs::effect_time_at` maps effect time through speed and holds. The adapter supplies instance and time tokens in those models. The author uses the same IDs, operations and bytes in both apps. See [the saved-format findings](formats.md), [EffectCraft](effect.md) and [FilmCraft](film.md).

## Example · a transferable text observer

A single observer matches a shared text projection in WordCraft and DesignCraft when both qualify it. It runs independently in each app. It observes committed visible paragraphs in chosen scopes and returns findings. The smallest useful rule below handles only repeated exact words with one ASCII space between them in a single editable run. It deliberately skips different capitalization, ambiguous boundaries, fields and non-editable text.

```rust
#[craft::observer(
    id = "repeated-word", family = text::VisibleParagraphs,
    requires(text::CommittedDirtyParagraphs, text::AnchoredFindings),
    rights(text::ObserveVisible, text::ReadVisibleDirty, text::ProposeFix)
)]
fn repeats(cx: Observe<'_>, change: TextChange<'_>) -> Result<Findings<Text>> {
    let mut out = cx.findings();
    for run in change.editable_runs() {
        for pair in run.words().adjacent_pairs() {
            if change.owns(pair.second()) && let Some(duplicate) = pair.exact_repeat_after_one_ascii_space() {
                out.suggest(
                    "repeated-word",
                    duplicate.anchor_including_space(),
                    duplicate.expected_including_space(),
                    "",
                    msg!("finding.repeated_word"),
                )?;
            }
        }
    }
    Ok(out)
}
```

The chunk owning the second word emits the finding. Both words and the intervening space must be visible within one authorized run. The host displays what will be removed, including the space. Acceptance uses a fresh check of anchor, expected bytes, scope, editability and review mode. The host records one edit and honors tracked changes when applicable. There is no observer write capability. Overlapping findings, an obsolete paragraph or an ambiguous anchor need fresh analysis. An observer refresh cannot approve its own proposal.

For a cross-app handoff, export a user-selected typed text fragment through the host and import it through the destination's own validated action. Map to new local identities and report any losses in review. The observer recomputes in the receiving app from fresh authorized paragraphs. A finding presented in a separate review report may carry a rule ID and inert explanation within the chosen transfer scope. Its anchor and acceptance authority stay in the source. A receiver cannot accept against the sender's document. The same pattern covers versioned color tokens, saved preset values and time-coded markers with explicit units. There is one destination transaction and one local undo after import. A multi-source command can declare a bounded additional read set; every source needs independent authorization and invalidation. [Transfer contract](../contracts.md#6-transfer-data-between-apps-without-transferring-authority) · [text implementation map](documents.md)

## Build, inspect, debug and prove

```text
craft-ext new paper-light --template image
craft-ext check --against offers/effectcraft.json --against offers/filmcraft.json
craft-ext docs
craft-ext test
craft-ext build
craft-ext pack --output paper-light.craftplugin
craft-ext inspect paper-light.craftplugin --against offers/filmcraft.json
craft-ext dev --app effectcraft --profile isolated
```

`check` reports missing required operations, optional alternatives, placement limits and rights changes per entry. `docs` emits entry/operation docs from the same generated descriptors that packaging and negotiation consume. `pack` creates a deterministic `.craftplugin` with manifest, indexed modules and named assets/locales, reopens it using the installer parser and reports content, transport and module digests. Use locked tools, fixed archive metadata and repeated builds from different paths. The manifest and verified member index bind all content. The archive rejects unindexed executable members, traversal, ambiguous file identities and implicit dependency activation. Inspection is static and works with a disabled file. Data-only packages omit executable members. Compatibility and template tests cannot claim a host proof.

`dev` stages immutable bytes in a private profile through the ordinary verifier. Surface approval in the app and bind only after user approval for the exact candidate. Switch the selected binding at an idle boundary, retire the surfaces superseded by the switch, and migrate only through the checked copy path. Keep the last viable release when a candidate fails or its consent is pending. A job keeps its admitted bytes and profile until completion or revocation. Headless harnesses may inject fixture policy in a test-only host using fixture data; an ordinary app build or isolated real profile has no author flag to mint consent.

Error results include a stable code, operation and phase, safe details and, where applicable, a step index, revision or receipt ID. Distinguish missing support, denied scope, stale target, malformed result, exhausted budget, cancel, timeout, worker/device loss and unknown publication. Surface a localized message and structured diagnostic. Keep diagnostics local, bounded and redacted; omit document contents, private paths, secrets, and live handle tokens. Correlate by opaque invocation, generation and entry identity. For source-level debugging use optional local symbols keyed to module digest and replay against recorded, redacted or synthetic fixtures in the test host. Do not attach a privileged host debugger through a guest API. Profiling breaks down compile/link, admission and queue, guest work, bytes and copies, host scheduling, output validation and publication. Report actual backend, peak memory and deadline misses; cold and warm runs have separate results. Debug profiling does not alter production rights, budgets or the saved execution profile.

| Fixture | Required observable failure or recovery |
|---|---|
| Descriptor or offer drift | Change an operation's schema or effects without updating its declared version, docs or adapter fixture; the contract and compatibility checks fail. An importer with an undeclared or invalid use of a typed service fails before publication. |
| Shared module, absent sibling and forged cross-entry request | Panel gets a reason for inactive effect; a stolen ticket, storage key or lease yields zero reads, edits and publications. Activating one entry instantiates only that entry. |
| Old pin A, same-rights digest B and staged dev reload | Build, document open and synthetic click cause zero B activation. Approving B still leaves A-pinned instances intact. An A preview in flight cannot publish after revoking A. B panel cannot edit A through the paired operation. |
| Two instances, reorder and stale tool or panel | A valid new action targets the stable selected instance. A stale gesture either still names its original instance under valid revision or is refused. It never retargets its neighbor. Final edit puts one change in history. |
| Escape, conflicting edit, grant change and late patch | Preview ends with zero plugin history and zero durable plugin changes. Preserve the other editor's change. A late acknowledgement cannot restore capture, stale pixels, draft values or replacement. |
| Optional timeline or replacement slot missing | Base image entry stays eligible. An unavailable animated edit cannot update its base value. Built-in panel remains reachable after guest failure and receives focus on recovery. |
| Source text changes after analysis, or transfer includes a forged anchor | Host refuses stale Accept; transfer rejects nonportable fields. No write occurs in the source app. Receiver may regenerate findings against imported content. |
| Trap after stage, receipt reservation fails, or publish acknowledgement is lost | Before publication, no history, events, peer deltas or output escape. After publication, retain/reconcile the receipt and avoid duplicate edits or writes. |
| Same artifact on both hosts, invalid render and no-plugin reopen | Verify actual dispatch, independent expected pixels, stable IDs, preserved missing-instance data, and fresh refused export when the affected pin is unavailable. |

Use fixture host tests for codecs, generated types, fake clocks, permission matrices, view convergence, budget/cancellation interleavings and portable algorithms. Each app adapter must run the same semantic fixture through its real edit, UI and output paths. Undo/redo and collaboration apply host deltas, including when the guest is unavailable. In-app checks remain pending. Freeze the first pair's artifact before testing FilmCraft; regenerate and requalify both if the SDK contract changes. [Proof queue](queue.md) · [adversarial fixtures](../contracts.md#8-tests-that-decide-whether-an-adapter-can-advertise-an-operation)

## Source basis

Read-only design against plugins-home `c3437947312d5ae13837ce10f7590c4c69a64649` plus the pair drafts, EffectCraft `c365cc90aa69966e73eee78e0e95263078dd5b40` and FilmCraft `05825bc05f5a007b2925fc7d830aa86eacabacdc`. Read the new framework at craft-libs `10b2df659eae8a3be83c52cd13114c821bfb8873` in `docs/craft-framework.md`, `docs/ui-docking.md`, `docs/suite-themes.md` and the named `StyleCx`, `UiTokens` and `DockArea` types. The apps' pinned `Cargo.lock` resolves `craft-ui` from `842aedc3b7fdd1500d095ba4fd62a7b60e8b04da` in EC and `51ae85bca957f42456c7759bb5f61da2787aabb4` in FC. The proposed shared renderer and app bindings are adoption work. All interface names and fixture outcomes here are specifications. No build, app run or benchmark was performed for this reference.
