# Build and test

On Linux, follow the [native desktop build and test guide](../LINUX.md). The Linux window and drawing adapter is in `canvas/linux/desktop.c`.

Use current stable Rust and the linker for your toolchain on Windows x64. The workspace has no third-party Cargo dependencies. Windows supplies fonts, dialogs and image codecs. The icon resource and splash are built into the executable.

~~~powershell
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --workspace --locked --release
cargo build --workspace --release --locked
.\target\release\renart-launcher.exe
~~~

Build all nine binaries before starting the launcher. For a scripted export, use a new destination filename. The source can be LYR or PSD. Errors show a native dialog and return a nonzero exit code.

~~~powershell
.\target\release\renart-canvas.exe --render .\cover.lyr .\cover.psd
.\target\release\renart-canvas.exe --render .\cover.psd .\cover.png
~~~

Layout accepts an RLAYOUT file, a supported IDML package or its example. PDF exports use the trimmed page dimensions. PNG, JPEG, PSD and LYR export the first page.

    renart-layout.exe --render --example Tideline.rlayout
    renart-layout.exe --render Tideline.rlayout proof.pdf
    renart-layout.exe --render Tideline.rlayout cover.png

3D accepts a scene or the built-in example. Command-line stills use the 1920 × 1080 studio view. Use a new destination path.

    renart-3d.exe --render --example Solstice.r3d
    renart-3d.exe --render Solstice.r3d camera.glb
    renart-3d.exe --render Solstice.r3d camera.png

Audio renders a session or converts a local audio file to a new output path. The built-in example works without external codecs. Use a new directory ending in .stems for a stem export.

~~~powershell
.\target\release\renart-audio.exe --render --example After-Hours.raudio
.\target\release\renart-audio.exe --render After-Hours.raudio mix.wav
.\target\release\renart-audio.exe --render After-Hours.raudio project.stems
cargo test --release --locked --bin renart-audio silent_playback -- --ignored
~~~

The last command uses the default output device for a silent playback test. No automated test opens a microphone. The workspace tests simulate bounded input and exercise clip editing, the example, save and export. Run tools/test_audio.py through unittest discovery with the other format checks.

Vector can render an SVG from the command line. The output path must be new. Choose .svg, .pdf, .png, .psd or .lyr. Use the same capture workflow as Animation to exercise the independent vector export checks.

~~~powershell
.\target\release\renart-vector.exe --render .\Ascent.svg .\print.pdf
~~~

For Animation, the built-in Orbit example can be saved to RANIM and rendered from PowerShell. Use new output paths. Run the Windows tests with RENART_PREVIEW_DIR set to an existing directory and then run the Python tests in the same session to verify the APNG, Lottie and OpenRaster fixtures. The sample MP4 needs FFmpeg with libx264.

~~~powershell
.\target\release\renart-animation.exe --render .\Orbit.ranim .\Orbit.apng
.\target\release\renart-animation.exe --render .\Orbit.ranim .\Orbit.mp4
~~~

For the Video integration test, install FFmpeg with FFprobe, libx264, AAC and the lavfi input on PATH. It generates test media locally, compares the monitor to a decoded MP4, checks audio timing and tests cancellation. Video's command-line renderer expects a new output file and returns a nonzero exit code on failure.

~~~powershell
cargo test --locked --release --bin renart-video video_round_trip -- --ignored
.\target\release\renart-video.exe --render .\cut.rvideo .\cut.mp4
~~~

On macOS, use **cargo test --locked -p renart-core** to exercise the platform-independent engine. Desktop tests run separately on Windows and Linux.

## Source guide

| Location | Responsibility |
| --- | --- |
| engine/src/lib.rs and tools.rs | Layer model, transformations, compositing, painting and history |
| engine/src/color.rs and mask.rs | Color grading, white balance and mask editing |
| engine/src/project.rs | Reader and writer for [LYR](FORMAT.md) |
| engine/src/psd.rs and inflate.rs | PSD files and bounded ZIP channel decoding |
| engine/src/exchange.rs | OpenRaster, SVG, Lottie, OpenTimelineIO and XMP writers |
| canvas/src/controls.rs and canvas/src/adjust.rs | Shared slider behavior, preview scheduling and layered previews |
| engine/src/rows.rs | Bounded parallel row processing |
| engine/src/develop.rs | Photo geometry, exposure and tone controls, edit validation and XMP subset |
| canvas/src/photo.rs and canvas/src/photo/ | Photo application, WIC reader, catalogs, batch exports and UI |
| engine/src/timeline.rs | Frame arithmetic, sequence validation, RVIDEO persistence, CMX edits and OTIO export |
| canvas/src/video.rs and canvas/src/video/ | Video desktop, timeline, FFmpeg preview and export, Windows audio |
| engine/src/motion.rs | Pose evaluation, transforms, compositing, RANIM persistence and Lottie |
| canvas/src/animation.rs and canvas/src/animation/ | Animation editor, sample, preview and output jobs |
| engine/src/vector.rs and engine/src/vector/ | Cubic paths, selection geometry, Boolean operations, SVG exchange and PDF export |
| canvas/src/vector.rs and canvas/src/vector/ | Vector workspace, input tools, type outlines, GDI+ renderer and sample art |
| engine/src/audio.rs and engine/src/audio/ | Immutable takes, editing, waveform peaks, effects, session codec and WAV |
| canvas/src/audio.rs and canvas/src/audio/ | Multitrack workspace, playback, capture and file exchange |
| engine/src/layout.rs and engine/src/layout/ | Publication model, story composition, RLAYOUT, IDML import and PDF |
| canvas/src/layout.rs and canvas/src/layout/ | Layout inspector, page interaction, font metrics and exports |
| engine/src/scene.rs and engine/src/scene/ | Editable meshes, materials, CPU rendering, R3D and static model exchange |
| canvas/src/studio3d.rs and canvas/src/studio3d/ | 3D viewport, selection, inspector, preview and export |
| canvas/src/editor_window.rs | Shared Vector, Audio, 3D and Layout event loop, keyboard handling and inline fields |
| canvas/src/file_ui.rs | Shared Photo, Video, Animation, Vector, Audio, 3D and Layout file dialogs, recent files and text I/O |
| canvas/src/launcher.rs | Native application selector and desktop process launch |
| canvas/src/icons.rs, dock.rs and inspector.rs | Toolbar, dock, color and mask interaction |
| canvas/src/desktop.rs and win.rs | Message loop, platform bindings and native controls |
| canvas/src/editor.rs, commands.rs and input.rs | Editing transactions, menus, gestures and shortcuts |
| canvas/src/panel.rs, workspace.rs, ui.rs and draw.rs | Home, current session, tools, layer panel and rendering |
| canvas/src/io.rs and exchange.rs | Files, native codecs, clipboard and temporary writes |
| canvas/build.rs and canvas/assets | Multi-resolution icon resource and [splash](Splash.png) |

Contributions follow the [contributor guide](../CONTRIBUTING.md). The code and included project assets are offered under the [MIT license](../LICENSE). The app icons, monogram, wave and kingfisher artwork were created with OpenAI image generation for RenART. The training artwork is generated by the Rust sample in canvas/src/demo.rs. No system font files are included.

The launcher and 3D home screen share an embedded render of the original Solstice 35 model. To refresh it after changing the model or lighting, set RENART_PREVIEW_DIR to an existing output folder and run `cargo test --release --bin renart-3d workspace`. Copy solstice-cover.png from that folder to canvas/assets/solstice.png. Rebuild and rerun the screenshot tests to include the new artwork.

Layout uses the suite wave and Solstice render in its Tideline example. Set RENART_PREVIEW_DIR and run `cargo test --release --bin renart-layout` to capture the workspace, generate example files and rebuild tideline-cover.png. Copy the cover into canvas/assets/tideline.png before rebuilding the launcher. The Python Layout tests exercise both stored and deflated IDML packages against the optimized Windows executable.
