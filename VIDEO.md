# RenART Video 0.11.0

**Linux x64** — See [Linux setup](LINUX.md) for dependencies and compatibility. Start `./renart-video` from the extracted folder. Install the distribution’s FFmpeg package for media processing. The .exe paths below apply to Windows.

Cut footage, place a title from Canvas and mix a soundtrack. Video works locally on Windows and Linux x64. Start it in RenART Launcher or run **Apps/Video/RenART-Video.exe**.

## Set up once

Video uses **ffmpeg.exe** and **ffprobe.exe** from a full Windows FFmpeg build with libx264 and AAC. Install them on PATH or copy both programs and any required DLLs beside RenART-Video.exe. Close and reopen the launcher and Video. The bottom of Home shows whether both tools were found. Canvas and Photo work independently of these tools.

To check a PATH installation, run `ffmpeg -version` and `ffprobe -version` in a new terminal. If you use Windows Package Manager, one install option is `winget install --id Gyan.FFmpeg -e`. FFmpeg is distributed separately under its own license.

## Try the six-second edit

1. Extract the full ZIP for your platform. In Video, choose **Open project** and open **Examples/Coastal-study.rvideo**. Keep the project, both photographs and Opening.psd together.
2. Press **Space**. A title appears over the wave and disappears just before the cut to the kingfisher. This example starts silent.
3. Click the purple **V2** strip. Drag it to move the title, drag its edges to shorten or extend it, or adjust opacity in the inspector. Open Opening.psd in Canvas to change the artwork, save a copy and choose **+ Artwork** in Video to replace it.
4. Use **+ Audio** to choose a music or narration file. Drag the green **A2** strip to move its start. Select it to adjust its level. Mute the viewer with **M** without changing your export.
5. Press **Ctrl+Shift+S** to save your own project, then **Ctrl+E** to export a new MP4.

## Make your own cut

Choose **New project**. Drop movies or stills onto the window, or use **Ctrl+I**. Media analysis runs in the background and reads the audio for the waveform. The media pool lets you reuse loaded files. Saved projects keep the files used on the timeline.

- **V1** holds the picture edit. Drag a clip over another to reorder it. Drag an edge to trim. The following shots move with the cut. Click the ruler to seek and press **S** to split V1. Stills start at five seconds.
- **A1** follows the associated V1 clip. Adjust its level in the inspector, from silent to 200%. Lower the levels if the mix distorts.
- **V2** holds one still, including a transparent PSD, LYR or PNG. **A2** holds one audio file. These start at the playhead and keep their time when V1 changes. Use **Align to playhead** or drag to sync. Only the span covered by V1 plays and exports.
- The format selector above the viewer switches between 1920×1080, 1080×1920, 1080×1080 and 1280×720. Media fits inside the frame with its aspect ratio preserved. For precise artwork placement, design a transparent canvas at the output size.
- Hold **Shift** for fine slider movement, use **Ctrl+wheel** for individual steps, double-click to reset and press **Esc** to cancel a drag. Undo a completed gesture with **Ctrl+Z**.

| Shortcut | Action |
| --- | --- |
| F1 | Show shortcuts |
| Ctrl+N / Ctrl+O / Ctrl+W | New, open, return to Home |
| Ctrl+S / Ctrl+Shift+S | Save, save a copy |
| Space / M | Play or pause, mute monitor |
| Left / Right | Step a frame, or hold Shift to step one second |
| Up / Down / Home / End | Previous cut, next cut, start, last frame |
| I / O | Trim selected item to the playhead, including that frame |
| S / Ctrl+D / Delete | Split picture, duplicate selected picture, delete selected item |
| Ctrl+Z / Ctrl+Y | Undo, redo |
| + / − / 0 | Zoom in, zoom out, fit timeline |
| Ctrl+E / Esc | Export MP4, cancel an export |

## Projects, exchange and limits

Save **.rvideo** for the editable timeline. Back up the originals with the project. The project stores file paths, timing, gain, opacity and output format. It references local media and can reveal local folder names when shared. Keep sources in place. To repair a moved file, close the project and update its path in a copy of the UTF-8 project with a text editor. A relative path resolves from the project folder.

The preview supports 40 picture clips, one artwork item and one soundtrack, up to six hours at **30 fps**. Source frames are converted to that time base. The smaller monitor favors responsiveness. Export reads source media and creates H.264 video with stereo AAC at 48 kHz. Save often. There is no automatic crash recovery.

Use **EDL** for a CMX 3600 or OpenTimelineIO export of V1 cuts. **Ctrl+O** can read a compatible CMX edit list. Keep the native project for overlays and audio. See [file compatibility](INTERCHANGE.md) for details.
