# RenART 3D · 0.9.0

Open **3D** in RenART Launcher or start **Apps/3D/RenART-3D.exe** directly. Click or press a key to skip the splash. Home offers a blank scene, a file picker, recent R3D projects and an optional example.

## Refinish the camera

1. Choose **Open example**. Solstice 35 is an original 46-part model. The first object is the yellow enamel shell.
2. In **Material**, pick a swatch or click the hex color. Try metallic 0.7 and roughness 0.25. Click a number to type it. Hold Shift to drag with finer control. Double-click a slider to reset it.
3. In **Studio**, change the light’s azimuth and elevation. Adjust ambient light to lift dark surfaces. Use **Floor** for a ground shadow or **Alpha** to remove the background and floor on export.
4. Choose a resolution in Studio and turn on **Camera frame** to check the exact crop. Orbit, pan and zoom change the active camera. The full working viewport can have a different aspect ratio from the output.
5. Use **Ctrl+S** to keep an editable R3D project. Use **Ctrl+E → PNG** for a still, **PSD** for a single raster layer or **GLB** for a static model. JPEG always uses the background. Wait for the export confirmation in the status bar.

## Model a small enclosure

Choose **New → Cube**. Press **1** to face the front. Press **Tab**, then click the front face. Set **Fraction** to 0.18 and press **I**. Set **Depth** to −0.22 and press **E** to create a recess. Select a dark swatch and click **Apply color**. Orbit to inspect the rim. Press **Tab** again to edit the whole object.

**Extrude** connects the new face with side walls. **Push / pull** moves the shared vertices without creating new walls. **Inset** scales a polygon around its center. Depth uses local mesh units before object scaling. Flip reverses winding and the direction of future extrusions. Faces render on both sides. Delete face leaves an opening. Use object mode to delete the last face with its object.

## Controls

| Action | Gesture |
| --- | --- |
| Select or rename | Click in the viewport or scene list. Double-click a name or press F2 to rename. |
| Navigate | Q to orbit, Shift-drag in Orbit or H to pan. Wheel zooms. |
| Frame selection or everything | F or A |
| Front, right, top, angled view | 1, 2, 3, 4 |
| Toggle orthographic or wire overlay | P or W |
| Move, rotate, scale | G, R, S then drag. Use a colored handle or hold X, Y or Z. Ctrl snaps move and rotation. |
| Duplicate or delete object | Ctrl+D or Delete in object mode |
| Change object or face mode | Tab |
| Undo, redo, cancel gesture | Ctrl+Z, Ctrl+Y, Esc |
| Open or import | Ctrl+O replaces the scene after a save prompt. Ctrl+I adds exchange models. R3D opens as a project. |
| Save, save as, export | Ctrl+S, Ctrl+Shift+S, Ctrl+E |

Drop an image on a selected mesh to apply it as a color texture. With no selection, an image creates a textured plane. Opaque texture pixels cover the base color. Use **Remove** in Material to see the base color again. The scene list eye hides a part in renders and exported models. R3D keeps hidden parts.

## Compatibility and limits

R3D embeds editable geometry and textures, object transforms, visibility, face colors, camera and lights. The export preset, viewport guides, selection and history are session controls. Use a different filename when exporting over an existing model. See [file compatibility](INTERCHANGE.md#3d) for the static OBJ and glTF subsets.

The CPU renderer uses a directional light, studio highlights and ray-traced shadows. It supports stills up to 3840 × 2160. Glass in the example uses an opaque coating and modeled highlights. This release has no refraction, animation, rigging, hierarchy editor or sculpting. Heavy scenes and 4K stills can take longer. Each scene supports up to 256 objects, 300,000 vertices, 200,000 triangles and 64 MiB of decoded textures. Model files are limited to 128 MiB.
