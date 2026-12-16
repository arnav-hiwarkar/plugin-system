# Try the local Phase 1 plugins

These are development builds on the Mac. They have their own package format. Open a local file through the picker in the matching build. Do not copy files into an installed app or a plugin folder.

## Start with one layer

1. In the local EffectCraft build, open [TypeOff-1080.ecproj](../../../../../phase1-local/projects/TypeOff-1080.ecproj). Select the CUTLINE text layer.
2. Open **Effect → Plugin Package…** and choose [Cutline.craftplugin](../../../../../plugins-craft-extensions/examples/recipes/Cutline.craftplugin). Check the ID, digest, selected layer and permission. The package starts Off.
3. Enable for this layer. Adjust threshold, softness and gain. Compare with the original, then Cancel. Confirm the layer has no new effect. Import and enable again for Apply.
4. Apply once. Verify one Undo takes the effect away and Redo restores it. Save a copy, reopen it with the package absent and check that the effect remains and no permission carries over. Compare with [the saved result](../../../../../phase1-local/projects/Cutline-1080.ecproj) and [a reopened desktop frame](../../../../../phase1-local/frames/EffectCraft-reopened.png).

## Make a plugin

Open the [Studio build](../../../../../plugins-craft-extensions/studio/target/debug/craft-plugin-studio). Choose **Templates… → Browse and preview…** and search for Aureole. Change the package ID to one you own. Expand **Generate pass controls**, choose **Append passes and generate controls…**, and open [Porthole.json](../../../../../plugins-craft-extensions/examples/recipes/Porthole.json). Adjust the controls below the stack. Inspect the first pass, then return to **Full stack**. Choose **Save for editor…** to write the editable source and package together. A different editor can open the same file if it accepts the requested capabilities.

For the CLI, run the following from the plugin-system workspace root. The commands create a private output directory, generate an editable recipe and pack it with a destination check. Substitute a fresh ID for the example.

```sh
kit="$PWD/plugins-craft-extensions"
tool="$kit/target/debug/craft-ext"
looks="$kit/examples/recipes"
out="$(mktemp -d)" && cd "$out" || exit 1
"$tool" stack "$looks/Aureole.json" --then "$looks/Porthole.craftplugin" --id studio.local.first
"$tool" pack studio.local.first.json --for effectcraft
"$tool" verify studio.local.first.json studio.local.first.craftplugin --for photocraft
pwd
```

For separate RGB, motion, timing, microphone and brush work, see the [author guide](../../../../../plugins-craft-extensions/docs/plugin-author-path.md). Use **Edit blocks** for custom math. Author programs and sample fitting happen outside editors. Only reviewed data goes into a package.

## Choose a target

| Build | Where to start | What to check |
|---|---|---|
| [EffectCraft](../../../../../plugins-effectcraft/target/debug/effectcraft) | Effect → Plugin Package… on a visible unlocked layer | Beacon places a tracked light. Cascade targets short text. Try characters or words before enabling. For a 3D scene, use Formation in an Advanced 3D composition. Ricochet moves independent 2D layers. KeyWave moves selected keys. |
| [PhotoCraft](../../../../../plugins-photocraft/target/debug/photocraft) | Filter → Plugins → Plugin Package… with selected pixels | Start with Portrait on an RGB8 raster. For Trio, approve two distinct eligible reference layers separately. For gradient edges use TraceLight. Check selection holes, alpha, profile and unchanged reference layers after Apply. |
| [FilmCraft](../../../../../plugins-filmcraft/target/debug/filmcraft) | Clip → Color Grade Plugin… on one online clip under the playhead | NeonWeave uses spatial optics. Check keyed Strength in the trim. For Pulse, use a short SDR shot and approve neighbor measurements only when needed. A steady shot can correctly have no edit. |
| FilmCraft Dialogue | Clip → Multi-Camera → Dialogue… on a supported two-camera clip in a 48 kHz sequence | Approve each microphone. Inspect cuts and regions. Volume automation requires separate permission for an eligible audio target. Apply one operation per review. |

In each editor, Cancel or change the target before trying Apply. Stale work must not be adopted. Use another explicit grant for another edit. Keep the original project until save and reopen have been checked.

## Local files

[Editable templates and packages](../../../../../plugins-craft-extensions/examples/recipes) · [Reference packages](../../../../../plugins-craft-extensions/examples/reference) · [Additional author examples](../../../../../phase1-local/author) · [Native projects](../../../../../phase1-local/projects) · [Frames](../../../../../phase1-local/frames) · [Measurements](../../../../../phase1-local/measurements)

The phase1-local directory and debug builds are Mac working files outside the Git history. The examples in the kit are tracked on both hosts. [Build handoff](BUILD-10H.md) records commits and dependency resolution. [Verification record](LOCAL-VERIFY.md) separates native, website and local measurements. The engine fixtures use explicit fixture grants. No automation accepts human consent in the dialogs.

## What the dialogs look like

The Mac desktop captures show [EffectCraft](../../../../../phase1-local/frames/EffectCraft-package.png), [FilmCraft](../../../../../phase1-local/frames/FilmCraft-package.png) and [PhotoCraft](../../../../../phase1-local/frames/PhotoCraft-package.png) before a grant. Use the local [comparison](../../../../../phase1-local/results.html) to slide between title frames and change the measurement resolution. The [file guide](../../../../../phase1-local/README.md) lists the fixture projects and author sources.
