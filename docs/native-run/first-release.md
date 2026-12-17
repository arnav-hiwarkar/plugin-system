# First release proposal · Native plugins

[SDK roadmap through 1.2 and beyond](roadmap.md) · [Capability register](capabilities.tsv). These are proposed release gates. Runtime verification is pending.

Start with **12 featured packages**. Give each editor three shared starting points and three specialist tools. Put search, favorites, command aliases, review, progress and cancellation in the host. Keep additional examples in a separate developer gallery so artists can find useful tools immediately.

This is a proposed support boundary. The [source ledger](ledger.md) records what exists. None of the current changes have passed an executable release gate. Keep the featured set fixed during integration. Additional examples, demo projects and gallery work belong after the core gates.

## What artists get

| Audience | Package | First task | Result to check after save and reopen |
|---|---|---|---|
| All three | Aureole | Spread light from a bright point over a dark ramp | Saved glow, preserved alpha, no unintended clipping |
| All three | Chromapath | Move color controls on a grade | Same look in the final output, with only the approved target changed |
| All three | GuestCard | Bind a headline and badge to an existing template | Editable local text and visibility, unchanged master |
| EffectCraft | GlideKeys | Adjust easing on selected keys | Native key handles and timing |
| EffectCraft | PinFollow | Correct a drifting four-point track | Corner Pin keys and an option to save a reusable track separately |
| EffectCraft | Crosswind | Emit particles from a line and scrub backward | One shape layer with editable animation and event markers |
| FilmCraft | WindowSweep | Review a wipe with handles on both shots | A transition that plays and exports across the cut |
| FilmCraft | PodcastPace | Choose camera cuts from approved microphones | Editable cuts with the approved timing |
| FilmCraft | VoiceLift | Clean a dialogue clip and compare the mix | Saved processing in playback and export |
| PhotoCraft | BrightPlate | Select highlights from a layer | An editable mask |
| PhotoCraft | ToneSplit | Paint a local tone and texture correction | A separate correction layer with editable coverage |
| PhotoCraft | MintIslands | Make a repeating tile and its material maps | Editable native output without the source package, protected regeneration |

The SDK [examples](https://github.com/arnav-hiwarkar/plugin-system-sdk/tree/feature/native-entries-1217/examples) contain editable sources and packages. Use recipes for the two looks, GlideKeys and PodcastPace, cards for GuestCard, and tools for the rest. Try a copy of a project, choose the package in the relevant editor, inspect its inputs, enable that review, preview and apply. The host may refuse an unsupported layer, format or range. Include a prepared tiny project and a known result with every featured package before general release.

**Second shelf for developers.** Pair ReachArm with BlockFall to teach a constraint and a physics bake. Show shot boundaries with HalfStep, linked cuts with SilenceLift, timed text with HarborTitles, brush dynamics with SoftWeave, channel arithmetic and ordered masked adjustments with ProtectSkies, exposure alignment with DayWindow, and separate source and destination approvals with RibbonTransfer. Keep hardware-specific and resource-intensive paths opt-in until their limits are measured.

## The contract to stabilize

1. **Discover one package and choose one entry.** Package identity and release version, file schema, individual capability versions and saved state version have different jobs. Check them independently. Report the exact missing operation or minimum version, permitted fallback, input types, cost limits and requested access in Studio, the CLI and the editor. Recheck the chosen bytes before execution. A sibling entry receives no access.
2. **Use a small set of authoring building blocks.** A typed value, group, curve or handle controls a bounded graph or native operation. The host supplies its theme, window, inspector, keyboard support, progress and cancellation. An authored graph can combine existing operations. Introducing a new operation still requires a reviewed implementation and a host adapter. Keep app internals private.
3. **Separate rendering from editing.** A renderer declares color space, alpha, requested tiles and neighbors, time range, deterministic seed, scratch memory and a reference result. A command proposes a bounded set of reads and writes. Reject conflicts, locked objects, stale input and half-finished output. Preview privately. Commit one native undo for a document edit. A file write needs its own reviewed destination and receipt.
4. **Make the project own its result.** Preserve ordinary native layers, curves, masks, keys and clip settings. For regenerative objects, store stable origin and instance identity, state schema, parameters and a fingerprint of generated output. Reopen from that output without executing a package. Preserve unknown state on save. With missing or incompatible packages, explain which features remain editable. Require a separate reversible review to relink, migrate or regenerate. A manually changed output must survive.
5. **Bound each job.** Scope immutable plans and caches to input identity, settings, renderer, resolution, color and permitted range. Avoid rescanning on repaint. Cancel superseded work and release transient buffers. Keep decoding and expensive analysis away from the UI and audio callback. Keep GPU data resident when stages agree. Require explicit correctness checks before changing final-output policy.

## Close and recovery contract

Use the [host lifecycle guide](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/integration/native-1217/docs/host-lifecycle.md) to reproduce the cases below. They are acceptance criteria. Some readers have narrower preservation limits, listed in the [roadmap](roadmap.md#saved-results-and-their-limits).

| Event | Expected behavior |
|---|---|
| Cancel a save or quit prompt | Keep the current project and edits usable. |
| Switch documents, replace a package, revoke access or confirm close | Retire pending proposals, request worker cancellation, stop owned auditions and clear overlays. Ignore late wakes and discard private stages. Workers can retain a slot and handles until they return. |
| Quit while writing | Protect existing destinations. Never publish an unapproved or incomplete result. Handle already committed export jobs through the application's normal export policy. |
| Save, autosave or recover after a crash | Persist accepted native output only. Store no preview pixels as approval, no live grants and no worker handles. Treat temporary data as disposable. |
| Reopen after uninstall or upgrade | Show the native result. Explain stale bindings. Offer a fresh, explicit review for compatible regeneration. Preserve unsupported state when saving again. |
| Undo or redo | Restore the whole edit and invalidate obsolete requests. Never restore old permissions. |

## Release sequence

- **Developer preview.** Ship matched host revisions, SDK, Studio and CLI together for local authoring. Publish the compatibility table, schemas, budgets, refusal examples and one minimal working recipe per host after verification. Mark experimental operations individually.
- **Artist beta.** Require each featured package to pass authoring, import, grant denial, preview, cancellation, apply, undo, redo, save, close, reopen without the package and final output. Test the previous release's packages and unsupported future versions. Include interrupted publication, malformed input, stale media, low memory and missing GPU cases.
- **1.0.** Freeze only documented contracts with a migration policy, versioned fixtures and rollback instructions. A clean installation must load a new third-party example built from the published SDK without an editor change. Review distribution, provenance and signing separately before public delivery. Keep unverified examples outside the supported set.

Measure cold discovery, first preview, warm parameter edits, cancellation and close latency, peak CPU/GPU memory, frame time, audio underruns and final export time. Record device, build, data and actual backend. Compare identical work against native controls with median and tail latency. Include sparse HDR highlights, transparent edges, mixed clips and long seeks. Reject improvements that alter output, lose edits or exceed the published budget.

See [30 reference workflows](conformance.md) for the independent author boundary. Network access, foreign plugin engines, unrestricted executable extensions and model inference are outside this release.
