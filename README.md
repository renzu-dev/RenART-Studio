# RenART Suite

**Eight free, open-source creative apps for Windows and Linux.** Make graphics in Canvas, develop a shoot in Photo, cut a sequence in Video, animate layers in Animation, draw scalable artwork in Vector, mix sound in Audio, render models in 3D and publish multipage documents in Layout. All eight run locally, share a Rust engine and open from RenART Launcher. No account or subscription is required.

[**Download Windows x64 ZIP**](https://github.com/renzu-dev/RenART-Studio/releases/latest/download/RenART-Suite-Windows-x64.zip) · [**Download Linux x64 ZIP**](https://github.com/renzu-dev/RenART-Studio/releases/latest/download/RenART-Suite-Linux-x64.zip) · [Latest release](https://github.com/renzu-dev/RenART-Studio/releases/latest) · [Changelog](CHANGELOG.md) · [Project website](https://renzu-dev.github.io/RenART-Studio/)

![RenART Launcher showing eight available editors](docs/Launcher.png)

## Getting started

**Linux x64** — Follow the [Ubuntu 24.04 installation guide](LINUX.md) to install the runtime libraries, extract the Linux ZIP and run `./renart-launcher`. All eight editors can also run directly. Check substituted fonts and external file paths when exchanging projects.

**Windows x64**

1. Download the unsigned Windows x64 preview. The release includes a SHA256SUMS.txt file with checksums for all three ZIP archives.
2. Extract the **entire ZIP**. Keep the Apps folder beside **RenART-Launcher.exe**.
3. Open the launcher and choose **Canvas**, **Photo**, **Video**, **Animation**, **Vector**, **Audio**, **3D** or **Layout**. Each also has a direct shortcut target in the Apps folder.
4. For **Video**, install FFmpeg and FFprobe separately. See the [setup guide](VIDEO.md#set-up-once).

[Quick start](START-HERE.md) · [File compatibility](INTERCHANGE.md) · [Roadmap](ROADMAP.md)

## Canvas

![A layered poster open in RenART Canvas](docs/Canvas.png)

Create a custom canvas or start with a thumbnail preset. Place artwork, cut out subjects with the lasso or color wand, then refine the edge with a painted mask. Add editable type, shapes and gradients. Arrange layers with guides, transforms and 12 blend modes.

Press **P** to check legibility at thumbnail size. Save a **LYR** project to keep the source pixels, text, tone controls and masks editable. Export a PNG or JPEG to share the result.

[Make your first thumbnail](START-HERE.md#make-a-thumbnail) · [PSD support and limits](INTERCHANGE.md#photoshop-documents)

## Photo

![Photo Develop workspace with histogram and color controls](docs/Photo.png)

Import a folder, flag picks with **P** and press **D** to develop one. Adjust exposure and contrast, sample white balance with **W** and drag the before-and-after divider with **Y**. Sync adjustments across picks and export JPEG, PNG or TIFF copies in a single batch.

Save a local **RPHOTO** catalog with **Ctrl+S**. It references your original photos, so keep both the catalog and the originals. Choose **Open in Canvas** to create a rendered PNG and add graphics in the layer editor.

[Photo guide](PHOTO.md) · [File support](PHOTO.md#file-support)

## Video

![RenART Video with a title over a wave, three picture clips, source audio and music](docs/Video.png)

Import movies and stills. Drag the edges to trim, press **S** to split a shot, then reorder clips on the timeline. Use **+ Artwork** for a transparent Canvas or PSD title and **+ Audio** for a music or narration track. Press **Space** to review, **Ctrl+S** to save an **RVIDEO** project and **Ctrl+E** to export an MP4.

Each desktop ZIP includes **Examples/Coastal-study.rvideo**, a six-second practice project with two stills and a layered title. The screenshot shows a separate demonstration timeline with illustrative waveforms. Real media displays peaks from its audio.

[Video guide](VIDEO.md) · [EDL and OpenTimelineIO](INTERCHANGE.md#video)

## Animation

![RenART Animation with the Orbit title, transform handles and a five-layer timeline](docs/Animation.png)

Open **Orbit example** and press **Space**. Select **Ice moon** and press **P** to see its path. Drag a key to change the timing or move the artwork to set a new pose. Animate the position, scale, rotation and opacity of separate PSD and Canvas layers. Check the spacing with onion skin.

Keep a self-contained **RANIM** project. Export transparent animated PNGs, numbered PNGs, animated Lottie JSON or an MP4. Save the current frame as a PNG or a layered PSD or OpenRaster file.

[Animation guide](ANIMATION.md) · [Exchange formats](INTERCHANGE.md#animation)

## Vector

![The 25-object Ascent illustration open in Vector with the sun selected](docs/Vector.png)

Choose **Ascent example** and drag the sun behind the mountain peaks. Press **A** to reshape individual curves, or draw your own with **Pen** and **Pencil**. Group objects, cut one shape out of another, create outlined lettering and change colors with swatches or hex values.

Save **SVG** to keep the paths editable. Export a vector PDF, transparent PNG, or separate pixel layers for Canvas and Animation.

[Vector guide](VECTOR.md) · [SVG and PDF compatibility](INTERCHANGE.md#vector)

## Audio

![RenART Audio with After Hours open, five tracks, electric keys and channel effects](docs/Audio.png)

Open **After Hours** from Audio’s home screen and press **Space**. Click **S** on a track to hear it alone. Drag on the ruler and press **L** to loop a passage. Select a clip and press **S** on the keyboard to split it. To record a voiceover, select a new track, press **R** and confirm. **Ctrl+S** saves a self-contained RAUDIO session.

Mix with gain, pan, EQ, compression and echo. **Ctrl+E** exports stereo WAV, optional MP3 or FLAC, or a folder of aligned WAV tracks with REAPER and Audacity exchange files.

[Audio guide](AUDIO.md) · [Listen to After Hours](https://renzu-dev.github.io/RenART-Studio/#audio) · [Audio compatibility](INTERCHANGE.md#audio)

## 3D

![RenART 3D showing the Solstice 35 camera model and its material inspector](docs/3D.png)

Choose **Open example** to explore a camera built from 46 separate parts. Shift-click the dials and try a brass finish. In **Studio**, try the Noir light and store the camera view. Zoom in for a closer look and recall the view before rendering.

To build your own model, add a cube. Press **Tab**, click a face and press **E** to extrude it. Press **V** to drag individual corners. Use **Round mesh** to soften the form. Repeat parts with **Ctrl+D** and distribute three or more along an axis. Save your editable scene as **R3D**.

[3D guide](THREED.md) · [Example project and GLB](https://renzu-dev.github.io/RenART-Studio/#studio3d) · [3D compatibility](INTERCHANGE.md#3d)

## Layout

![RenART Layout with Tideline's cover, page thumbnails and type inspector](docs/Layout.png)

Choose **Open example** to edit a three-page field journal. Double-click the masthead, then press **Ctrl+Enter** to apply your changes. On page two, adjust the article’s columns and watch the story flow onto page three. **Preflight** flags text that does not fit and pictures below 144 ppi. Save the publication as **RLAYOUT** or press **Ctrl+E** for a multipage PDF.

[Layout guide](LAYOUT.md) · [Example publication and PDF](https://renzu-dev.github.io/RenART-Studio/#layout) · [IDML and print limits](INTERCHANGE.md#layout)

## Shared controls

| Gesture | Result |
| --- | --- |
| Shift while dragging | Adjust at one-tenth speed |
| Ctrl + mouse wheel | Move one step |
| Double-click a slider | Restore its default |
| Esc during a drag | Cancel the change |
| Ctrl+Z | Undo the last completed edit |

During a drag Canvas, Photo and 3D show a smaller live preview and skip outdated requests. Detail returns on release. Exports use the source and final settings. [How the sliders work](docs/INTERACTION.md)

## Preview limits

- Canvas supports a subset of layered 8-bit RGB PSD documents. Complex effects, groups and smart objects may render differently. Photo reads rendered artwork and exports a single-layer PSD.
- Photo works in 8-bit RGB. Camera support depends on the available Windows codecs or Linux GdkPixbuf loaders. It does not include a native RAW development pipeline.
- Video needs a local FFmpeg build with FFprobe, libx264 and AAC. This first version supports 30 fps, up to 40 picture cuts, one artwork overlay and one soundtrack in addition to clip audio.
- Animation bakes text and masks into each layer. Only MP4 needs FFmpeg with libx264. Lottie is export only.
- Vector supports a subset of SVG. Text becomes editable outlines. Placed PSD and LYR layers retain pixels. PDF is export only.
- 3D supports static models up to 200,000 triangles and one embedded glTF buffer. The CPU renderer produces stills. PSD textures are flattened.
- Layout imports a text-only subset of IDML. Standard PDF export uses Western European text. For other characters, choose Raster PDF.
- Audio supports 24 tracks and 30 minutes of source audio per session at 48 kHz, 16-bit stereo. Recording pauses playback. WAV works on its own. Compressed formats require FFmpeg.
- Save often. There is no automatic crash recovery. Keep a backup before trying the preview on important work.

## What's next

The [roadmap](ROADMAP.md) covers recovery, editing tools, file compatibility and workflow improvements across the eight editors.

## Build and contribute

Use stable Rust with a Windows x64 linker or follow the [Linux build instructions](LINUX.md#build-and-test-from-source). The workspace has no third-party Cargo dependencies. Build all nine binaries together.

~~~powershell
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --release
cargo build --locked --workspace --release
.\target\release\renart-launcher.exe
~~~

On macOS, use `cargo test --locked -p renart-core` to test the portable engine.

See the [source map and command-line examples](docs/BUILD.md) and [website build guide](docs/WEBSITE.md).

Read the [contributing guide](CONTRIBUTING.md) before opening a pull request. Describe a real workflow, include steps to reproduce bugs and use only files you have permission to share. The website and download archives are built from the same commit after checks pass on the main branch.

## License

The code and included project assets are available under the [MIT license](LICENSE). The app icons, monogram, wave and kingfisher artwork were made for RenART with OpenAI image generation. The sample poster is generated by [the Rust demo](canvas/src/demo.rs). No system font files are included.
