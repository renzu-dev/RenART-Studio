# RenART workflow references

Use Canvas as the internal reference for every editor. Start with its skippable artwork, empty Home, recent projects, native menus and dialogs, readable graphite panels, adjustable values, shortcuts, undo and safe saves. Keep the launcher and executable icons identical. Give each app one accent and its own working surface. Keep compatible data and transformations in renart-core.

For every new app, reuse [the shared interaction code](INTERACTION.md) for continuous controls. Wire lightweight previews to the app's own renderer and commit the exact model value when the gesture ends.

Before starting each editor, verify the relevant workflow in public product documentation and record links here. Use the same original test project to compare the important steps, shortcuts, format exchange and error recovery. Implement the workflow independently. Test a compact laptop and a large desktop, direct launch and launcher launch, a fresh project, save and reopen, undo and export. Verify an actual exported file. Label unsupported features in the format guide.

## Current editors

- **Canvas** uses the layered thumbnail workflow. References include [ArtCraft PhotoCraft](https://getartcraft.com/apps/photocraft) and [Photoshop selection tools](https://helpx.adobe.com/photoshop/desktop/make-selections/get-started-selections/selection-tools-overview.html). See [contributing](../CONTRIBUTING.md).
- **Photo** takes its startup flow, paths, shortcuts, native text fields and grading controls from Canvas. The [Lightroom Classic Develop guide](https://helpx.adobe.com/lightroom-classic/desktop/process-and-develop-photos/develop-module-tools.html) informed Library and Develop navigation, comparison and sync. [Capture One export recipes](https://support.captureone.com/hc/en-us/articles/360021057158-Export-Recipes) informed the choice of several outputs in one job. RenART uses six fixed recipes, an original referenced catalog and a single-photo comparison divider.

- **Video** follows the [Premiere trim and split workflow](https://helpx.adobe.com/premiere/desktop/edit-projects/intro-to-editing/edit-video-in-premiere.html) and [DaVinci Resolve Edit](https://www.blackmagicdesign.com/products/davinciresolve/edit) for a media pool, program viewer, inspector and timeline. Compare a two-shot cut, timed overlay, shifted music, export and reopen. Use [OpenTimelineIO architecture](https://opentimelineio.readthedocs.io/en/latest/tutorials/architecture.html) for interchange.

- **Animation** uses [After Effects keyframe interpolation](https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/animation-keyframes/keyframe-interpolation.html) and [Harmony onion skin](https://docs.toonboom.com/help/harmony-24/essentials/paperless-animation/enable-onion-skin.html) as references. Test transform keys, holds, in-betweens, retiming and neighboring poses. Compare the PNG sequence with decoded animation frames and the [Lottie keyframe specification](https://lottie.github.io/lottie-spec/latest/specs/properties/).

- **Vector** uses the [Illustrator Pen workflow](https://helpx.adobe.com/illustrator/using/tool-techniques/pen-tool.html) and [Affinity Boolean operations](https://www.affinity.studio/help/object-control-join/) as references. Test curve handles, shape combinations, grouping and undo. Reopen the 25-object Ascent sample, inspect the SVG with a browser, render the PDF independently and compare both with the exported PNG.

- **Audio** uses the shared editor controls for arranging clips, recording and mixing. Reference workflows include [Audition multitrack editing](https://helpx.adobe.com/uk/audition/desktop/mixing-multitrack-sessions/arranging-editing-multitrack-clips.html) and [Audacity LOF](https://manual.audacityteam.org/man/lof_files.html). After Hours exercises track stems and mix export.
- **3D** uses the Canvas home and inspector pattern with a scene list and viewport. Study [Blender face extrusion](https://docs.blender.org/manual/en/latest/modeling/meshes/editing/face/extrude_faces.html), [simple and Catmull-Clark subdivision](https://docs.blender.org/manual/en/latest/modeling/modifiers/generate/subdivision_surface.html), [Maya material assignment](https://help.autodesk.com/view/MAYAUL/2026/ENU/?guid=GUID-D41AF807-F7CB-447E-BACC-7F0867C14E8D) and the [glTF 2.0 specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html). In Solstice 35 select several parts, store the view, adjust a material and recall the camera. Test shared vertex edits and both subdivision modes on a textured cube. Undo each change before exporting the model. Check vertex bounds, unit normals, UV counts and triangle totals independently.

## Planned studies

The pairs below are starting points for future research. Each workflow ends in a testable deliverable.

| App | Professional references to check | First test |
| --- | --- | --- |
| Layout | InDesign and Affinity Publisher | Link text frames, place artwork and export a multipage PDF. |
