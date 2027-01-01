# RenART 3D · 0.11.0

**Linux x64** — See [Linux setup](LINUX.md) for dependencies and compatibility. Start `./renart-3d` from the extracted folder. The .exe paths below apply to Windows.

Open **3D** in RenART Launcher or start **Apps/3D/RenART-3D.exe** directly. Click or press a key to skip the splash. Home offers a blank scene, a file picker, recent R3D projects and an optional example.

## Refinish the camera

1. Choose **Open example**. Solstice 35 is an original 46-part model. The first object is the yellow enamel shell.
2. In **Material**, try the six finish spheres under the color swatches. Hover to see the name. Porcelain, graphite, silver, brass, copper and ceramic blue each set the base color, metallic response and roughness. Use a swatch or click the hex color for a custom shade. Try metallic 0.7 and roughness 0.25. Click a number to type it. Hold Shift to drag with finer control. Double-click a slider to reset it.
3. In **Studio**, compare **Studio**, **Noir**, **Bright** and **Dusk**. Each sets the light, exposure and background. Then adjust azimuth and elevation. Adjust ambient light to lift dark surfaces. Use **Floor** for a ground shadow or **Alpha** to remove the background and floor on export.
4. Choose a resolution in Studio and turn on **Camera frame** to check the exact crop. Orbit, pan and zoom change the active camera. The full working viewport can have a different aspect ratio from the output. Click **Store view** before inspecting details. Choose **Recall view** to restore the framing and projection. The bookmark lasts until you leave this project. Saving the project keeps the camera currently in use.
5. Use **Ctrl+S** to keep an editable R3D project. Use **Ctrl+E → PNG** for a still, **PSD** for a single raster layer or **GLB** for a static model. JPEG always uses the background. Wait for the export confirmation in the status bar.

## Model a small enclosure

Choose **New → Cube**. Press **1** to face the front. Press **Tab**, then click the front face. Set **Fraction** to 0.18 and press **I**. Set **Depth** to −0.22 and press **E** to create a recess. Select a dark swatch and click **Apply color**. Orbit to inspect the rim. Press **Tab** again to edit the whole object.

**Extrude** connects the new face with side walls. **Push / pull** moves the shared vertices without creating new walls. **Inset** scales a polygon around its center. Depth uses local mesh units before object scaling. Flip reverses winding and the direction of future extrusions. Faces render on both sides. Delete face leaves an opening. Use object mode to delete the last face with its object.

## Arrange several parts

In Object mode, click one part and Shift-click others in the viewport or scene list. Shift-click again to remove a part. The last added part is active. **Ctrl+A** selects all visible parts. Press **F** to bring the selection into view.

- Move, rotate and scale around the average of the selected pivots. Use **Selection center** to position the set precisely. Axis scaling adjusts spacing along the world axis and scales each part on its local axis.
- **Align to active** moves the centers of the bounding boxes onto the active part’s center along one axis. **Distribute centers** spaces at least three centers evenly between the two extremes. **To floor** keeps their relative heights.
- Choose a finish for all selected parts, or use **Match surface** to copy the active part’s color, texture, metallic value and roughness. Existing face colors and opaque textures can cover the base color.
- **Isolate** hides every other object in the viewport, renders and model exports. This visibility is saved in R3D. Use **Undo** immediately to restore the earlier visibility or **Show** to reveal everything.

## Shape a mesh

1. Add a cube. Press **V**, click a visible face near a corner, then drag a corner handle. The nearest corner is selected when you click a face. All connected faces follow the shared point. For exact placement, click the X, Y or Z value to enter a local coordinate.
2. Press **G** to use axis handles. Hold **Ctrl** to snap movement to tenths. In Face mode you can also move, rotate or scale all corners of one face with **G**, **R** or **S**. Adjacent polygons share these vertices.
3. Switch to **Object** and press **W** to inspect the edges. **Subdivide** splits polygons into quads, keeping the original outline. **Round mesh** applies one Catmull-Clark step to soften the shape. Both preserve face colors and texture seams. Each click changes the mesh and can be undone. Subdivision rejects collapsed edges, edges shared by more than two faces and results over the scene limits.
4. **Mirror X**, **Mirror Y** and **Mirror Z** reflect a mesh in place around its local pivot. Duplicate first with **Ctrl+D** if you want to keep both halves.

## Controls

| Action | Gesture |
| --- | --- |
| Select or rename | Click in the viewport or scene list. Double-click a name or press F2 to rename. |
| Navigate | Q to orbit, Shift-drag in Orbit or H to pan. Wheel zooms toward the pointer on the camera target plane. |
| Frame selection or everything | F or A |
| Front, right, top, angled view | 1, 2, 3, 4 |
| Toggle orthographic or wire overlay | P or W |
| Move, rotate, scale | G, R, S then drag. Use a colored handle or hold X, Y or Z. Ctrl snaps move and rotation. |
| Add or remove a part, select visible parts | Shift-click or Ctrl+A in Object mode |
| Duplicate or delete selection | Ctrl+D or Delete in object mode |
| Change editing mode | Tab toggles Object and Face. V enters Vertex. Tab returns from Vertex to Object. |
| Undo, redo, cancel gesture | Ctrl+Z, Ctrl+Y, Esc |
| Open or import | Ctrl+O replaces the scene after a save prompt. Ctrl+I adds exchange models. R3D opens as a project. |
| Save, save as, export | Ctrl+S, Ctrl+Shift+S, Ctrl+E |

Drop an image on a selected mesh to apply it as a color texture. With no selection, an image creates a textured plane. Opaque texture pixels cover the base color. Use **Remove** in Material to see the base color again. The scene list eye hides a part in renders and exported models. R3D keeps hidden parts.

## Compatibility and limits

R3D embeds editable geometry and textures, object transforms, visibility, face colors, camera and lights. The export preset, viewport guides, selection and history are session controls. Use a different filename when exporting over an existing model. See [file compatibility](INTERCHANGE.md#3d) for the static OBJ and glTF subsets.

The viewport draws a fast draft while you drag. Once you stop, the CPU renderer adds antialiasing, contact shading, ray-traced shadows and single-bounce reflections on shiny surfaces. R3D files from 0.9.0 open directly. The updated shading can change the appearance of new renders. It supports stills up to 3840 × 2160. Glass in the example uses an opaque coating and modeled highlights. This release has no refraction, animation, rigging, hierarchy editor or sculpting. Heavy scenes and 4K stills can take longer. Each scene supports up to 256 objects, 300,000 vertices, 200,000 triangles and 64 MiB of decoded textures. Model files are limited to 128 MiB.
