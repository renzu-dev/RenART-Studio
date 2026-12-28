# RenART Suite changelog

[Latest release](https://github.com/renzu-dev/RenART-Studio/releases/latest) · [All downloads](https://github.com/renzu-dev/RenART-Studio/releases)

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
