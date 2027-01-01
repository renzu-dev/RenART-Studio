# RenART Suite roadmap

Canvas, Photo, Video, Animation, Vector, Audio, 3D and Layout ship as separate Windows and Linux executables with the same Rust engine. The [workflow references](docs/WORKFLOWS.md) describe how to build each new app consistently. Check the [interchange guide](INTERCHANGE.md) for current support.

The [Linux preview](LINUX.md) targets Ubuntu 24.04 on x86-64. Next checks include native Wayland sessions, hardware audio input and additional distributions.

| Application | First usable workflow | Format targets |
| --- | --- | --- |
| Canvas | Design and export a layered thumbnail. Next add autosave recovery, adjustable rotation, OpenRaster import and broader PSD testing. | LYR and RGB/8 PSD are implemented. Expand to more masks, groups and color profiles. |
| Photo | Available. Cull a shoot, develop and export batches. Next add high-precision processing, lens corrections and local adjustments. | RPHOTO, rendered PSD and LYR, TIFF, PNG, JPEG, partial XMP and codec-dependent camera input. Expand RAW and DNG support. |
| Video | Available. Cut clips, align audio, place a rendered PSD or LYR title and export MP4. Next add relinking, more frame rates, transitions and multiple overlay tracks. | RVIDEO, CMX 3600 picture cuts and OpenTimelineIO picture export. Expand OTIO to import, test with other editors and explore Final Cut Pro XML. |
| Animation | Available. Animate layers on the stage, retime keys, compare poses and render transparent loops. Next explore independent property keys, curve editing and drawing exposures. | RANIM projects, layered LYR and PSD input, animated Lottie export, APNG, PNG sequences, MP4 and PSD or OpenRaster snapshots. |
| Vector | Available. Draw paths, combine objects, outline lettering, position layered artwork and export a scalable illustration. Next explore live text, nested groups and broader SVG paint support. | SVG read and write, vector PDF export, transparent PNG and raster-layer PSD or LYR exchange. |
| Audio | Available. Record a take, trim and mix tracks or export a passage. Next explore simultaneous playback during recording, device selection and longer sessions. | RAUDIO sessions, native PCM WAV, optional FFmpeg for FLAC and MP3, rendered stems with basic RPP and LOF export. Evaluate AAF exchange. |
| 3D | Available. Arrange multiple parts, edit vertices and faces, subdivide, apply textures and render a still. Next explore edge loops and bevels. | R3D, static embedded glTF and GLB, OBJ, flattened PSD textures and single-layer PSD export. Explore linked resources and animation. |
| Layout | Available. Compose linked stories, place images, check for overflow and publish multipage documents. Next explore reusable parent pages and paragraph styles. | RLAYOUT, basic IDML text import, RGB PDF, PNG, JPEG and flattened PSD and LYR artwork. Explore richer IDML support and print profiles. |

Native Premiere Pro, After Effects and Lightroom catalog files are outside current support. Validate each proposed import and export against redistributable fixtures and independent applications. Preserve originals, report unsupported features and offer the saved PSD composite as a fallback where available.

## Shared engineering

- Keep platform adapters separate from the Rust document model. Reuse parsing, compositing, layer masks and copy-on-write undo.
- Add tile-based edits and dirty-region rendering. Measure input latency and peak memory with the same 1080p and 4K edits across builds.
- Add high-precision linear processing and profile conversion before shipping RAW or video mastering.
- Test file recovery, accessibility, scaling, fonts and keyboard navigation on each supported desktop platform.
