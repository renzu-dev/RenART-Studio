# RenART Suite changelog

[Latest release](https://github.com/renzu-dev/RenART-Studio/releases/latest) · [All downloads](https://github.com/renzu-dev/RenART-Studio/releases)

## 0.11.0 — 2026-12-31

**RenART Suite now has a native Linux x64 preview.** Download the Linux ZIP for Ubuntu 24.04, install the [runtime packages](https://github.com/renzu-dev/RenART-Studio/blob/v0.11.0/LINUX.md) and run `./renart-launcher` from the extracted folder.

- Launch Canvas, Photo, Video, Animation, Vector, Audio, 3D and Layout together or run each editor directly.
- Use GTK file and color choosers, drag and drop, image clipboard input, Linux audio devices and FFmpeg on PATH. The ZIP includes app icons and the same example projects as Windows.
- Linux and Windows share the project formats. Check substituted fonts and relink external media when moving projects. Photo uses Linux image decoders, with no Windows camera codecs.
- The Linux build checks the Rust workspace, renders sample projects and exercises the extracted launcher and all eight editor windows on a virtual X11 display.

**Upgrade** — Extract the complete matching ZIP into a fresh directory. Existing Windows users can continue using RenART-Launcher.exe. No project conversion is required. Back up your originals before using the preview.

## 0.10.0 — 2026-12-30

**RenART Layout** is the eighth Windows editor. Open **Layout → Open example** for Tideline, an editable three-page magazine.

- Design pages with linked text frames, multiple columns, picture frames, rectangles, margins, bleed and automatic page numbers.
- Reorder pages, align frames to guides and check overset text, off-page objects and image resolution before export.
- Save editable RLAYOUT publications with embedded artwork. Import simple text and page geometry from IDML. Place flattened PSD or Canvas artwork and UTF-8 text.
- Export a multipage RGB PDF with selectable Western European text or choose a raster PDF for other characters. Send the current page to PNG, JPEG, PSD or LYR.
- Launch Layout from the suite or its own executable. Download the example project and PDF from the updated site.

Extract the entire ZIP into a new folder. Existing project formats are unchanged. Retain original InDesign documents and linked media. IDML import omits images and complex formatting. See the [Layout guide](https://github.com/renzu-dev/RenART-Studio/blob/v0.10.0/LAYOUT.md) for limits and shortcuts.

## 0.9.1 — 2026-12-29

**RenART 3D** makes it easier to refine individual parts, line up an assembly and light a product shot.

- Shift-click to select several objects. Move, rotate, scale, duplicate, align and distribute them together. Isolate hides everything outside the selection, including in exports.
- Press V to move a vertex or enter exact coordinates. Transform a face, mirror a mesh, or subdivide with straight edges or Catmull-Clark smoothing.
- Try six material finishes and four lighting setups. Store a camera view for the current session and recall it after close-up edits.
- Zoom toward the pointer, even with small wheel movements. The preview reuses unchanged geometry and draws a faster draft during gestures. The launcher and 3D editor now load the example artwork from a bundled render.
- Stills and settled previews gain reflections, contact shading and smoother texture sampling.

Extract the complete ZIP into a new folder. Existing 0.9.0 R3D projects open without conversion. Lighting and surface changes can affect new renders of those projects. Keep previous exports for visual comparison. See [the updated 3D guide](https://github.com/renzu-dev/RenART-Studio/blob/v0.9.1/THREED.md).

## 0.9.0 — 2026-12-29

**RenART 3D** is the seventh Windows editor. Choose **3D → Open example** to explore Solstice 35, a 46-part camera model. Try a different enamel finish, move the light and export a product shot.

- Build with seven starting shapes. Move along an axis, inset, extrude, push, flip or assign a face color. Undo works on completed gestures.
- Adjust roughness and metallic response. Apply a flattened PSD or Canvas texture. Use the active camera frame for stills up to 4K.
- Save self-contained R3D projects. Import and export static OBJ, GLB and embedded glTF models. Export PNG, JPEG or single-layer PSD and LYR renders.
- Launch 3D from the updated launcher or directly with its own icon. The website includes the example project, GLB and a screenshot.

Extract the whole ZIP into a new folder. Keep existing projects and original media. No migration is required. See [the 3D guide](https://github.com/renzu-dev/RenART-Studio/blob/v0.9.0/THREED.md) for supported formats and limits.

## 0.8.0 — 2026-12-29

**RenART Audio** joins the suite as the sixth Windows editor. Open **Audio → Open example** and press **Space** to hear After Hours, an original five-track session.

- Record from the default Windows microphone, import media, trim and split clips, reverse takes and crossfade overlapping ends. Playback pauses during recording.
- Mix up to 24 tracks with pan, gain, mute, solo, live meters, EQ, compression and echo. Drag along the ruler to loop or export a passage.
- Save editable RAUDIO sessions with embedded audio. Export stereo WAV for Video or separate WAV tracks with basic REAPER RPP and Audacity LOF arrangements. MP3 and FLAC require FFmpeg.
- The launcher opens Audio directly or with an existing project. The Audio guide covers shortcuts, file compatibility and limits.

**Upgrade** — Extract the entire unsigned Windows x64 preview into a fresh folder. Keep Apps next to RenART-Launcher.exe. Existing suite projects need no conversion. Save a new session after recording to keep your takes.

## 0.7.0 — 2026-12-29

**RenART Vector** is the fifth editor in the Windows suite. Start with a blank page or explore the 25-object **Ascent** mountain illustration.

- Draw straight and curved paths with the Pen, sketch with the Pencil and reshape outlines with editable nodes and handles. Double-click an edge to insert an anchor.
- Group, align, rotate and resize objects. Combine two closed shapes with Add, Subtract, Intersect or Exclude. Adjust fill, stroke, gradients, weight and opacity with swatches, hex colors and precise sliders.
- Save editable SVG files with embedded images. Export a vector PDF, transparent PNG or separate pixel layers in PSD and Canvas LYR. Type converts to outlines. The SVG reader handles common paths and simple styles. Save imported artwork to a new file and check the result.
- Launch Vector directly or from the updated launcher. The website includes the new workspace and the Windows ZIP includes VECTOR.md.

**Upgrade** — Extract the whole ZIP into a fresh folder and keep Apps beside RenART-Launcher.exe. No existing projects require conversion. Vector needs no separate installation.

## 0.6.0 — 2026-12-28

**RenART Animation** joins Canvas, Photo and Video as the fourth Windows editor.

- Start from a blank stage, bring in separate PSD or Canvas layers, or open **Orbit example** to explore a four-second title sequence. RANIM projects embed the artwork.
- Animate position, scale, rotation and opacity with stage handles, precise sliders and numeric entry. Drag to retime keys, choose Linear, Ease or Hold, and check poses with onion skin and motion paths.
- Rotate through full turns, snap to 15° with Shift, cancel a drag with Esc or undo it in one step. Keys stop at their neighbors.
- Render transparent animated PNG loops and PNG sequences, export embedded Lottie image layers or make a silent H.264 MP4. Export the current frame as PNG, PSD or OpenRaster.
- Launch directly or through the updated launcher. The website includes an Animation workspace preview and the ZIP includes ANIMATION.md.

**Upgrade** — Extract the entire Windows ZIP into a fresh folder. Keep the Apps folder beside RenART-Launcher.exe. Existing projects need no conversion. Keep original artwork for editable text and masks. Animation only requires a separate FFmpeg installation for MP4. Video still needs FFmpeg and FFprobe.

## 0.5.0 — 2026-12-28

**RenART Video** joins Canvas and Photo in the Windows x64 suite.

- Cut and reorder movies and stills, trim by frame, play synchronized audio and undo timeline edits. Save editable RVIDEO projects and reopen them from Home.
- Place a timed PSD, LYR or PNG title, adjust opacity and mix one music or narration track with the original sound. Use Shift for fine slider adjustments.
- Export H.264/AAC MP4 in landscape, portrait or square formats. Import and export a subset of CMX 3600 EDL and export V1 picture cuts to OpenTimelineIO.
- Try **Examples/Coastal-study.rvideo** in the Windows ZIP. Its two photographs and layered title are included.

### Setup and limits

Extract the entire ZIP into a new folder. Video requires **ffmpeg.exe** and **ffprobe.exe** from a separate full FFmpeg build with libx264 and AAC. Put them on PATH or beside **Apps/Video/RenART-Video.exe**. See [VIDEO.md](https://github.com/renzu-dev/RenART-Studio/blob/v0.5.0/VIDEO.md). Canvas and Photo need no new setup or project conversion.

Video uses a 30 fps timeline with up to 40 picture clips, one artwork overlay and one independent audio track. Save the RVIDEO project and keep its original media in place.

## 0.4.1 — 2026-12-28

This first public GitHub release includes **RenART Launcher**, **Canvas** and **Photo** for Windows x64.

### Smoother editing

- Canvas and Photo now show a smaller live preview during a drag. Both skip outdated frames and restore detail when you release the slider.
- Hold **Shift** for one-tenth speed, use **Ctrl + wheel** for a single step, double-click to reset or press **Esc** to cancel. Each completed drag is one undo step.
- Photo keeps its before-and-after divider visible while you edit. Exports render from the source and final settings.

### Included in the suite

- **Canvas** combines layers, editable type, selections, masks, painting, white balance and color adjustments. Keep an editable LYR master and exchange compatible 8-bit RGB PSD layers.
- **Photo** lets you rate and flag photos, adjust light and color, sync edits across picks, export multiple formats and send a rendered copy to Canvas.
- **Launcher** opens either editor or an existing file. Video, Animation, Vector, Audio, 3D and Layout are planned.

### Install and update

Download **RenART-Suite-Windows-x64.zip** from the release assets. Extract the entire ZIP into a new folder and open **RenART-Launcher.exe**. Keep the Apps folder beside the launcher. The Windows preview is unsigned.

Back up your projects and original photos. RPHOTO catalogs reference the originals. Complex PSD effects may render differently. Photo processes 8-bit RGB, and camera file support depends on installed Windows codecs.
