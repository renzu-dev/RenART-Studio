# RenART Animation 0.11.0

**Linux x64** — See [Linux setup](LINUX.md) for dependencies and compatibility. Start `./renart-animation` from the extracted folder. Install the distribution’s FFmpeg package for media processing. The .exe paths below apply to Windows.

Open **Animation** from RenART Launcher or start **Apps/Animation/RenART-Animation.exe** directly. Projects and rendering stay on your computer. The built-in example and transparent exports work without installing any codecs.

## Make a four-second loop

1. Choose **Orbit example** on Home. Press **Space** to watch the moon pass the planet, then pause. There are 96 frames at 24 frames per second.
2. Select **Ice moon** in Layers and press **P** to see the motion path. Click a diamond to see its exact pose. Drag it horizontally to change when the moon arrives. Keys stop before their neighbors.
3. Click between keys, drag the moon on the stage and press **O**. With playback paused, onion skin shows neighboring frames. Undo the new pose with **Ctrl+Z**.
4. Select **ORBIT**. Drag a corner to resize the title or drag the round handle to rotate it. Hold Shift while rotating to snap in 15° steps. Press **H** to hide or restore the handles.
5. Press **Ctrl+S** and choose a name for your RANIM project. Press **Ctrl+E** and choose **Animated PNG**. Open the .apng file in a browser to check the loop. To try a transparent version, hide the background with its eye control and export again to a new file.

## Animate your own artwork

- Choose **New project** for a transparent 1280 × 720 stage. The size menu above the stage offers HD, Full HD, vertical, square and 4K. Changing size centers the artwork on the new stage. Check the edges before export.
- Drop artwork onto Home to use its dimensions. **Ctrl+I** adds layers to an open scene. Large single images are scaled down to fit. PSD and Canvas LYR layers keep their relative placement. Unlock a layer before transforming it.
- Pick a swatch for new text, circles and squares. Press **T**, type a title and press Enter. Text becomes a pixel layer. **F2** renames the layer in the list. Keep editable type and masks in the original Canvas file.
- Click the timeline ruler to set the frame. Drag visible artwork to reposition it. Changing a transform automatically sets a key at the playhead. **K** adds a key without moving the layer. Each key records the whole pose, including position, uniform scale, rotation and opacity.
- Select the key at the **start** of a move. **Linear** travels at a steady rate. **Ease** accelerates and decelerates. **Hold** keeps the starting pose until the next key. Choosing timing between keys creates a key there. Before the first key and after the last, the nearest pose holds.
- Position is an offset from the original placement in stage pixels. Scaling and rotation use the layer center. Enter 360° for a full clockwise turn. Click a number for exact whole values. Shift-drag a slider for fine control, Ctrl+wheel to nudge and double-click to reset it.
- The frame counter starts at zero. Click the current frame, frame count or fps to type a value. Changing fps leaves key numbers in place and changes playback speed. Move or delete late keys before shortening a project. Limits are 80 layers, 2–3,600 frames and 1–60 fps.
- Zoom the timeline with **+** and **−** or press **0** to fit. Use **Loop** to repeat playback. Editing previews can skip intermediate frames on slower computers. Exports render at project resolution and exclude guides, paths, handles and onion skin.

## Save and export

**RANIM** embeds the artwork and editable timeline. Keep the project for revisions. The shared PSD reader supports a subset of 8-bit RGB layers. Advanced effects and groups may render differently. Layer masks and color edits become pixels on import. Keep a backup of the original.

| Export | Result |
| --- | --- |
| Animated PNG (.apng) | Lossless, transparent, repeating animation. Some viewers show only the first frame. |
| PNG sequence (.frames) | A new folder with frame-0000.png onward. Import at the project frame rate. Choose a fresh folder name. |
| MP4 | Silent H.264 with transparency over black. Odd dimensions are padded to the next even size. Add music in Video. |
| Lottie JSON | Image layers, embedded PNGs and transform keys. Check the target player for image and blend support. Export only. |
| PNG | The current frame with alpha. |
| PSD or OpenRaster (.ora) | A layered snapshot of the current pose clipped to the stage. The timing remains in RANIM. |

Only MP4 needs **ffmpeg.exe** with libx264. Put it on PATH or beside RenART-Animation.exe and restart Animation. The suite does not bundle FFmpeg. Choose a new name for each render. Large sequences need substantial disk space. Esc requests cancellation.

## Keyboard reference

| Keys | Action |
| --- | --- |
| Ctrl+N / Ctrl+O / Ctrl+I / Ctrl+W | New, open, import artwork, return Home |
| Ctrl+S / Ctrl+Shift+S / Ctrl+E | Save, save as, export |
| Space / Home / End | Play or pause, first frame, last frame |
| Left / Right, Shift+Left / Right | Step one or ten frames |
| Up / Down | Previous or next key on the selected layer |
| K / Delete | Add or remove a key. Each layer retains at least one. |
| Ctrl+C / Ctrl+V | Copy a pose and paste it at another frame or on another unlocked layer |
| Ctrl+D / Ctrl+Delete | Duplicate or remove the selected layer |
| F2 / T / H / P / O | Rename, add text, show handles, motion path, onion skin |
| Ctrl+Z / Ctrl+Y / Esc / F1 | Undo, redo, cancel, shortcut reference |

## Render from PowerShell

Run from the extracted suite folder and choose destinations that do not exist. For single images the command line uses frame zero. For an arbitrary pose use the editor.

~~~powershell
.\Apps\Animation\RenART-Animation.exe --render .\Title.ranim .\Title.apng
.\Apps\Animation\RenART-Animation.exe --render .\Title.ranim .\Title.frames
~~~

This version focuses on 2D layer animation. It does not read After Effects projects or Lottie files, draw individual cels, rig characters or play audio.
