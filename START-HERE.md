# RenART Suite 0.11.0

**Linux x64** — See [Linux setup](LINUX.md) for dependencies and compatibility. Start `./renart-launcher` from the extracted folder. The .exe paths below apply to Windows.

Extract the whole package. Run **RenART-Launcher.exe** and click **Canvas**, **Photo**, **Video**, **Animation**, **Vector**, **Audio**, **3D** or **Layout**. Arrow keys select an app. Press Enter to launch it or Ctrl+O to open a file.

## Smooth adjustments

Drag the handle to adjust or click the track to jump. Hold Shift while dragging for one-tenth speed, even after starting a drag. Press Esc to restore the starting value. A completed drag makes one undo step. Double-click to reset a tone slider to zero or opacity and mask density to 100%. Hold Ctrl and turn the wheel over the track for individual steps.

During a drag, Canvas and Photo use a smaller live image and skip superseded requests. Detail returns automatically after release. Exports always render from the source and current settings.

## Layout

Choose **Open example** for the three-page Tideline magazine. Double-click text to edit and press **Ctrl+Enter** to apply. **T** draws a text frame and **Ctrl+I** places artwork. Use **Flow +** to continue an article. Check **Preflight**, save an editable RLAYOUT with **Ctrl+S**, then press **Ctrl+E** for a PDF. The direct shortcut is **Apps/Layout/RenART-Layout.exe**. See the [Layout guide](LAYOUT.md).

## 3D

Choose **Open example** to inspect the Solstice 35 camera. Drag to orbit and scroll to zoom. Shift-click to work on several parts or press V to reshape a corner. Try a finish in Material and a lighting preset in Studio. **Ctrl+S** saves an editable R3D scene. **Ctrl+E** exports a static model or still. The direct shortcut is **Apps/3D/RenART-3D.exe**. See the [3D guide](THREED.md).

## Audio

Choose **Open example** to hear After Hours. Press **Space** to play or pause. Select a clip and press **S** to split. Drag on the ruler to select a range. **Ctrl+S** saves all source audio in one RAUDIO session and **Ctrl+E** opens export options. Press **R** to confirm recording on the selected track. Playback pauses while recording. The direct shortcut is **Apps/Audio/RenART-Audio.exe**. See the [Audio guide](AUDIO.md).

## Vector

Choose **Ascent example** to explore the editable mountain illustration or **New project** to draw. Use **P** for Pen, **A** for Nodes and **V** for Select. Save an SVG with **Ctrl+S**. **Ctrl+E** exports a PDF, PNG or pixel layers for Canvas and Animation. The direct shortcut is **Apps/Vector/RenART-Vector.exe**. See the [Vector guide](VECTOR.md).

## Animation

Select **Orbit example** and press **Space**. Pause, select **Ice moon**, then press **P** to see the path. Move a diamond to change the timing, or drag artwork at a new frame to add a pose. Press **Ctrl+S** to save a RANIM project. **Ctrl+E** exports an animated PNG without extra software. MP4 needs FFmpeg with libx264. The direct shortcut target is **Apps/Animation/RenART-Animation.exe**. See the [Animation guide](ANIMATION.md) for controls and formats.

## Video

Video uses a separate FFmpeg installation. Put **ffmpeg.exe** and **ffprobe.exe** on PATH or next to **Apps/Video/RenART-Video.exe**. Choose **Open project** and select **Examples/Coastal-study.rvideo**, or drop in a movie to start. Use **Space** to play, **S** to split and **Ctrl+E** to export. Keep source files with your saved project. See the [Video guide](VIDEO.md) for setup, music, artwork, editing and keyboard shortcuts.

## Photo

For a direct shortcut, use **Apps/Photo/RenART-Photo.exe** with the teal aperture icon. Import a photo or a folder. Double-click a thumbnail to develop it. Press **P** to mark a pick, **Y** to compare and **Ctrl+E** to export. **Ctrl+S** saves a catalog with paths to your originals. See [Photo guide](PHOTO.md) for formats and more controls.

## Canvas

For a direct shortcut, use **Apps/Canvas/RenART-Canvas.exe** with the blue layers icon. The launcher uses the RenART monogram.

- Hover over a toolbar button for its name and shortcut. Each new document starts with one transparent pixel layer.
- In **Color**, drag the hue strip and then drag inside the large field for saturation and value. Click hex or RGB to type exact values. The plus button stores up to 12 custom swatches for this session. Choose **Apply to layer** to recolor type or shapes.
- In **Adjustments**, drag a slider or click its number to enter an offset from -100 to +100. **Sample white balance** uses an opaque neutral area on the active layer. Temperature and tint are relative RGB controls. Reset all clears the nine adjustments. Your original pixels are preserved.
- **Properties** holds size, transform and type controls. Collapse either panel with its arrow to see more layers.
- In **Masks**, choose Reveal all, Hide all or Mask from selection. Click the mask thumbnail to return here later. Paint to hide or reveal using brush radius, hardness and opacity. Esc returns to pixel editing. Invert swaps covered and clear regions. Density reduces mask strength and Enabled toggles its effect.
- **Soften edges** applies one undoable feather pass at the chosen pixel radius. Load mask as selection reads the underlying coverage. A new selection can replace an existing mask.

This Windows x64 preview is unsigned. Use Save As for older projects if you need them in an earlier release. Canvas opens LYR v1, v2 and v3 and writes v3.


## Make a thumbnail

1. Open Canvas. Click or press a key to skip the splash. Choose **Thumbnail** on Home for a transparent 1280 x 720 canvas.
2. Drag a screenshot onto the canvas or choose **File > Place image**. Drag with **V** to position it. Resize with the bottom-right handle. Hold Shift for free sizing.
3. Trace your subject with **L**. Release to close the lasso. Click **Add mask** to hide the background. For a uniform background, click it with **W**, adjust tolerance and click again as needed. Choose **Select > Inverse** before making the mask. Remove or invert the mask from Layer.
4. Set the foreground and background swatches on the left. Press **G**, drag a gradient and use the down arrow below Layers to lower it behind the subject. Set the foreground color again and press **T** to type a headline. Enter applies an edit. Double-click text with Move to edit it again.
5. Press **P** to check legibility at up to 320 px. Press **P** again to return. **Ctrl+S** saves a self-contained LYR project. **Ctrl+E** exports a full-size copy. See [format support](INTERCHANGE.md) for PSD and other exports.

**File > Home** keeps your working document in memory. **Back to workspace** or Esc returns to it. Recent projects lists up to eight saved or opened paths stored in %LOCALAPPDATA%/RenART/Canvas/recent.txt. Clearing this list leaves the files alone. Opening a different project prompts you to save unsaved work. To try the optional sample, create a canvas and use **Help > Open training document**.

## Controls

| Action | Keys |
| --- | --- |
| New, open, save, save as, export | Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S, Ctrl+E |
| Place image, paste bitmap, new paint layer | Ctrl+Shift+I, Ctrl+V, Ctrl+Shift+N |
| Move, hand, zoom tool, eyedropper | V, H, Z, I |
| Text, rectangle, brush, pencil, eraser | T, U, B, Shift+B, E |
| Marquee, oval, lasso, magic wand | M, Shift+M, L, W |
| Select all, deselect, invert selection | Ctrl+A, Ctrl+D, Ctrl+Shift+K |
| Gradient, paint bucket, fill with foreground | G, Shift+G, Alt+Backspace |
| Swap colors, reset colors, brush radius | X, D, [ and ] |
| Crop | C, drag, Enter to apply or Esc to deselect |
| Clone stamp | S, Alt-click a source on the selected pixel layer, then drag |
| Copy selected pixels or duplicate whole layer | Ctrl+J |
| Invert colors, merge down, rename layer | Ctrl+I, Ctrl+M, F2 |
| Clear selected pixels or remove layer when nothing is selected | Delete |
| Pan temporarily, nudge by 1 or 10 px | Middle drag or Space+drag, arrows or Shift+arrows |
| Undo, redo, help | Ctrl+Z, Ctrl+Y, F1 |
| Zoom, fit, actual size, preview | Wheel, 0, 1, P |
| Rulers, thirds guides | Ctrl+R, Ctrl+G |

Hover over tools for hints in the status bar. The options bar responds to the selected tool. Use the wheel over Layers to scroll. **Image > Image size** scales layer positions and display sizes. **Canvas size** changes the frame around the center. Both accept width x height. Crop retains off-canvas pixels in the project. Flipping or rotating type converts it to pixels. Merge and flatten bake the visible result and can discard hidden or off-canvas data. Save a working copy first.

## Limits and privacy

- Save regularly. There is no crash recovery. The app keeps up to 60 undo steps, trimming older steps against a 384 MiB pixel budget.
- Each canvas and source image can be up to 8192 px per side and 16,777,216 pixels total. A document allows 80 layers and 256 MiB of sources and masks. The status estimate covers unique layer and history buffers. Display, export and other temporary memory add to it.
- Projects can include hidden layers, masked pixels and original imported images. Share a flattened PNG or JPEG if recipients should only see the final result.
- Rendering uses 8-bit RGBA and the CPU. Text is single-line and uses installed fonts. Substitution can change spacing. Clipboard alpha and JPEG orientation can vary. Full color management, RAW development and arbitrary-angle rotation remain future work.
