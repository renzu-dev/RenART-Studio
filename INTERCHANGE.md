# File compatibility in RenART Suite 0.10.0

## Layout

| Format | Open or place | Export | Scope |
| --- | --- | --- | --- |
| RLAYOUT v1 | Yes | Yes | Editable publication with embedded images and stories, page size, guides, frame order and appearance. |
| IDML | Import only | No | Basic text recovery from UTF-8 XML in stored or deflated ZIP packages. Up to 16 MiB of supported XML. |
| INDD, AFPUB | No | No | Native projects are unsupported. Keep originals. |
| PDF | No | Yes | Multipage RGB, standard Western European type and vector shapes. Optional bleed and trim boxes or a flattened raster PDF. |
| PSD and LYR | Place composite | Current page | One rendered layer on export. |
| PNG, JPEG | Place | Current page | Embedded RGB pictures. BMP and TIFF can also be placed. |
| TXT | Place | No | UTF-8 text in a new frame. |

The IDML importer reads basic equal-sized pages, axis-aligned text frames, simple content and paragraph breaks. Text uses one approximate size and weight per story. It skips graphics, parent pages, tables, complex styles, grouped transforms and external resources. Review line breaks, reading order, unsupported markup and image placement. Save a new RLAYOUT file. Imports have been tested with generated IDML fixtures, not a full publishing round trip. See the [Layout guide](LAYOUT.md).

## 3D

| Format | Open | Export | Scope |
| --- | --- | --- | --- |
| R3D v1 | Yes | Yes | Editable meshes, materials, visibility, embedded textures, active camera and lighting. |
| Wavefront OBJ | Yes | Yes | Positions, UVs, object and group names, triangles and quads. Larger convex polygons import as a triangle fan. Relative indices supported. No MTL or vertex normals. |
| GLB and embedded glTF 2.0 | Subset | Subset | Static triangle primitives in one embedded buffer. Float positions and UV0, optional unsigned indices, node transforms, basic metallic and roughness factors, base color and embedded image textures. Export uses visible objects, world-space vertices, normals, UVs and PNG textures. |
| PNG, JPEG | Texture | Still | PNG can preserve a transparent background. JPEG uses the studio background. |
| PSD and LYR | Composite | Still | Reads the rendered artwork as a texture. Writes a single rendered raster layer. |

3D reads the default glTF scene, bakes node transforms, rebuilds normals and creates a separate object for each primitive. Material groups can split a mesh. Textures cover the base color. Exchange does not preserve the working camera, lighting, material extensions, alpha modes, animation, skins or morphs. External buffers, linked images, compressed geometry, sparse accessors and required extensions are unsupported. Save R3D to retain the editable scene. See [3D](THREED.md).

## Audio

| Format | Read | Write | Scope |
| --- | --- | --- | --- |
| RAUDIO v1 | Yes | Yes | All original decoded audio used by clips, edit boundaries, fades, reverse, track controls, effects, tempo and master. Audio is embedded once per source. |
| WAV | Yes | Yes | Mono and stereo PCM 8, 16, 24 or 32-bit and float32 input at 8 to 192 kHz. Linear rate conversion. Output is 48 kHz stereo PCM16. |
| FLAC and MP3 | FFmpeg | FFmpeg | MP3 output uses libmp3lame at 256 kbps. FLAC preserves the mixed PCM16 samples. |
| M4A, AAC, OGG, Opus, AIFF, MP4, MOV, WebM | FFmpeg | No | Decode the first audio stream only. Codec availability depends on the local build. |
| REAPER RPP and Audacity LOF | No | Basic | Full track stems create a new folder. Each nonempty channel is rendered to a separate WAV from time zero. The exchange files reference these siblings. No individual clip edits, automation or plug-ins. Verify in the destination app. |

The audio engine mixes at 48 kHz with floating-point processing and stores stereo 16-bit source audio. It accepts up to 24 tracks, 512 clips and 30 minutes of source audio. Only the editable session retains clip boundaries and live effect settings. AAF, AUP3 and SESX are outside this preview.

## Vector

| Format | Open | Write | Scope |
| --- | --- | --- | --- |
| SVG | Yes | Yes | Editable project with path geometry, one group level, visibility, locking, solid colors, two-stop vertical gradients and embedded PNGs. Text is outlined. |
| PDF | No | Yes | Single-page RGB with vector curves, gradient fills and embedded bitmaps. |
| LYR and PSD | Yes | Yes | Supported artwork layers become embedded images. Exports rasterize each object separately and clip it to the page. |
| PNG | Yes | Yes | Transparent page at 1×, 2× or 4× within the engine's size limits. |
| JPEG, TIFF, BMP | Yes | No | Placed or opened as bitmap artwork. |

The [Vector guide](VECTOR.md) describes the SVG subset. Prepare external SVG artwork with text converted to outlines. Check group opacity, strokes and blends before delivery. No native Illustrator or Affinity project import.

## Animation

| Format | Open | Write | Scope |
| --- | --- | --- | --- |
| RANIM | Yes | Yes | Artwork, transform tracks, timing, frame rate, stage and layer settings. Keep as the editable master. |
| PSD, LYR | Yes | PSD snapshot | Supported layers have independent tracks. Text, masks and adjustments become pixels. Export clips the current pose to stage bounds. |
| PNG, JPEG, TIFF, BMP | Yes | PNG | Still artwork. PNG export writes one composite frame at the playhead. |
| APNG, PNG sequence | No animation import | Yes | Repeating animated PNG or numbered RGBA images in a new .frames folder. |
| Lottie JSON | No | Yes | Embedded PNG image layers with position, scale, rotation, opacity and timing. Player support for images and blends varies. |
| MP4 | No | Yes | H.264 over black, silent, via an external FFmpeg build with libx264. |
| OpenRaster | No | Yes | Current pose as a layered ORA file without keyframes. |

See the [Animation guide](ANIMATION.md) for rendering and timing. Project exchange with After Effects and Animate is unsupported.

## Video

| Format | Open | Write | What transfers |
| --- | --- | --- | --- |
| RVIDEO | Yes | Yes | File references, source trims, cut order, audio levels, timed artwork and soundtrack, opacity and format. Media stays on disk. |
| CMX 3600 EDL | Subset | Subset | Consecutive V cuts at 30 fps non-drop. Each event needs a SOURCE FILE or FROM CLIP NAME comment. The first record in becomes timeline zero. No gaps, dissolves, speed effects or audio events. |
| OpenTimelineIO OTIO | No | Yes | One V1 track with source ranges and external references. Artwork overlays and audio mixing stay in RVIDEO. Validate relinking with the receiving editor. |
| MP4, MOV, M4V, MKV, AVI, WebM, MTS, M2TS, MPG, MPEG | Yes | MP4 | Decoding depends on local FFmpeg codecs. MP4 uses H.264 and stereo AAC at 48 kHz. |
| WAV, MP3, M4A, AAC, FLAC, OGG, Opus | Yes | Mixed into MP4 | One independent soundtrack in addition to the first audio stream from each cut. |
| PNG, JPEG, TIFF, BMP, PSD, LYR | Yes | Rendered in MP4 | Still or timed artwork. Video composites supported PSD and LYR layers into one image. Edit individual layers in Canvas. |

The [Video guide](VIDEO.md) covers installation and limits. Keep RVIDEO as the master. Project and exchange files can include absolute local media paths. Native Premiere Pro and Resolve projects are unsupported.

## Photo

See the [Photo guide](PHOTO.md) for catalog references, supported XMP attributes, camera codec limitations and export recipes. Photo reads PSD and LYR as rendered artwork. Use Canvas for layered editing.

## Canvas

Choose **File > Open** to work on a document, **Place image** to add artwork to the current canvas and **Save project** for the editable RenART master. Use **Export** for delivery. Check a copy in the receiving application before relying on any exchange file.

| Format | Open | Write | What transfers |
| --- | --- | --- | --- |
| RenART LYR | v1, v2 and v3 | v3 | Sources, masks, editable type, rectangles, transforms, layer settings and tone. Undo history and current selection stay in the session. |
| Photoshop PSD | Layers or saved composite | New layered copy | 8-bit RGB pixels, positions, names, alpha, visibility, opacity, supported blend modes and basic pixel masks. |
| PNG | Yes | Yes | One composited image with transparency. |
| JPEG | Yes | Yes | One composited image over white. |
| BMP | Yes | No | One raster image. |
| OpenRaster ORA | No | Yes | Named PNG layers, offsets, visibility, opacity, common blend operations, composite and thumbnail. |
| SVG | No | Yes | Named groups with embedded PNG artwork and unmasked vector rectangles. |
| Lottie JSON | No | Yes | Five-second, 30 fps static composition of embedded PNG image layers with positions and opacity. No keyframes are synthesized. |
| OpenTimelineIO OTIO | No | Yes | One five-second, 30 fps video track using the flattened title as a still. Keep the matching .otio.png next to the timeline. Relink it if your editor requires an absolute path. |
| XMP | No | Yes | A fresh sidecar with the selected layer's numeric brightness, contrast and saturation in the legacy Camera Raw namespace. Different renderers may interpret or ignore these fields. |

## Photoshop documents

- **Open** attempts to read layer records. **Open PSD composite** reads the merged preview, which depends on the author saving a compatible composite. Dropping a PSD on an existing canvas or choosing **Place image** adds a single image. Dropping on Home opens the document.
- The reader accepts PSD version 1 RGB/8 with raw, PackBits RLE, ZIP and ZIP prediction channels. Unsupported or over-budget layer stacks can fall back to the composite. Normal limits on canvas dimensions and layer memory apply. Large documents, PSB, CMYK, indexed and high-bit-depth projects are unsupported.
- Groups, layer styles, clipping, vectors, adjustment layers, smart objects, complex masks, profiles and metadata can be skipped, simplified or have a different appearance. Imported text uses pixels. For visual fidelity compare with the saved composite.
- **Save Photoshop copy** asks for a fresh filename. The writer uses uncompressed pixel channels and a merged preview. It renders type, shapes and tone into layer pixels. Density and enabled state are baked into mask coverage. Keep LYR for the original mask and grading controls. Save LYR as well to retain editability. Mask and layer sources can contain private data outside the visible frame.

## Other exports

OpenRaster, SVG and Lottie bake masks and tone into their layer images. Unavailable blend modes fall back to normal. The OTIO reference points to a separate PNG. Never rename or move that file on its own. Export to a fresh basename to avoid overwriting a companion image. XMP is a small settings file and carries no picture or layers.

These exports provide starting material for dedicated apps. Canvas has no animation timeline, video decoder, RAW pipeline or import support for proprietary video and motion project formats. Validation included native tests and independent image, archive, XML and JSON checks. Results in third-party creative applications may vary.

## Public references

- [Adobe Photoshop file formats](https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/)
- [OpenRaster file layout](https://wiki.freedesktop.org/www/Specifications/OpenRaster/Draft/FileLayout/)
- [OpenTimelineIO serialization](https://opentimelineio.readthedocs.io/en/latest/tutorials/otio-file-format-specification.html)
- [Lottie assets](https://lottiefiles.github.io/lottie-docs/assets/)
- [Camera Raw XMP schema](https://developer.adobe.com/xmp/docs/xmp-namespaces/crs/)
