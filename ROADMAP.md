# RenART Suite roadmap

Canvas, Photo and Video ship as separate Windows executables with the same Rust engine. Animation is next in the planned sequence. The [workflow references](docs/WORKFLOWS.md) describe how to build each new app consistently. Check the [interchange guide](INTERCHANGE.md) for current support.

| Application | First usable workflow | Format targets |
| --- | --- | --- |
| Canvas | Design and export a layered thumbnail. Next add autosave recovery, adjustable rotation, OpenRaster import and broader PSD testing. | LYR and RGB/8 PSD are implemented. Expand to more masks, groups and color profiles. |
| Photo | Available. Cull a shoot, develop and export batches. Next add high-precision processing, lens corrections and local adjustments. | RPHOTO, rendered PSD and LYR, TIFF, PNG, JPEG, partial XMP and codec-dependent camera input. Expand RAW and DNG support. |
| Video | Available. Cut clips, align audio, place a rendered PSD or LYR title and export MP4. Next add relinking, more frame rates, transitions and multiple overlay tracks. | RVIDEO, CMX 3600 picture cuts and OpenTimelineIO picture export. Expand OTIO to import, test with other editors and explore Final Cut Pro XML. |
| Animation | Animate position, scale and opacity on separate PSD layers. Preview and export a transparent sequence. | Lottie JSON with keyframes, OpenRaster and PSD artwork, PNG sequences and an editable local timeline. |
| Vector | Construct paths, lettering and scalable graphics. | SVG and PDF with PSD artwork placement. |
| Audio | Record, edit and mix tracks. | WAV, FLAC, AAF exchange and a local session file. |
| 3D | Model, light and render a scene. | glTF, GLB, OBJ and layered image textures. |
| Layout | Arrange multipage publications. | IDML exchange, PDF and placed PSD artwork. |

Native Premiere Pro, After Effects and Lightroom catalog files are outside current support. Validate each proposed import and export against redistributable fixtures and independent applications. Preserve originals, report unsupported features and offer the saved PSD composite as a fallback where available.

## Shared engineering

- Keep platform adapters separate from the Rust document model. Reuse parsing, compositing, layer masks and copy-on-write undo.
- Add tile-based edits and dirty-region rendering. Measure input latency and peak memory with the same 1080p and 4K edits across builds.
- Add high-precision linear processing and profile conversion before shipping RAW or video mastering.
- Test file recovery, accessibility, scaling, fonts and keyboard navigation on each supported desktop platform.
