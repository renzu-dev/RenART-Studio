# RenART Photo 0.11.0

**Linux x64** — See [Linux setup](LINUX.md) for dependencies and compatibility. Start `./renart-photo` from the extracted folder. The .exe paths below apply to Windows.

## Develop a shoot

1. Select **Photo** in RenART Launcher, or start **Apps/Photo/RenART-Photo.exe**. Click or press a key to skip the wave artwork. Home starts empty. Open an existing catalog or import files, a folder or dropped photos. Folder imports read the top level only.
2. Press **Ctrl+S** to save a local **.rphoto** catalog. It stores absolute paths, the current photo, ratings, flags, adjustments and geometry. It contains no image data. Back up both the catalog and originals. Save regularly. This version has no automatic recovery. **Ctrl+Shift+S** saves a new catalog.
3. In **Library**, use arrows to review, **P** to pick, **X** to reject, **U** to clear a flag and **0–5** to rate. Choose a filter on the left. If a rating change excludes the current photo, Photo returns to All photos. Rejecting an image leaves its file intact.
4. Double-click a photo or press **D**. Choose a preset or adjust the sliders. Click a value for numeric input. Press Enter to apply, Escape to cancel or double-click a slider track to reset. Hold Shift during a drag for finer control. Ctrl+wheel over a slider adjusts one step per notch, including 0.01 EV for exposure. Esc during a drag restores the starting value. A committed drag counts as one undo step. **Auto** estimates exposure. **W** samples a neutral pixel for white balance. The histogram shows RGB distributions for the edited preview.
5. Use **Crop** to choose a centered aspect ratio or press **R** and drag a box to reframe. **Original framing** clears the crop. Rotate turns the photograph clockwise 90 degrees. Flip mirrors it horizontally. **Reset** clears all development and geometry settings for the photo and keeps ratings and flags.
6. Press **Y** and drag the divider for comparison. **Backslash** toggles the ungraded image with the same framing. **Space** toggles 2× preview zoom. Drag to pan while zoomed. **Esc** returns to the normal view.
7. **Copy** and **Paste** transfer light, color and effects. **Sync** applies those settings to picks, filtered photos or the entire catalog. Each photo retains its framing, orientation and rating. **Ctrl+Z** reverses a sync in one step. **Ctrl+Y** redoes it. Undo covers the last 100 edit transactions in this session. It does not undo file operations or imports.
8. Choose **Export** or **Ctrl+E**. Pick the current photo, picks, filtered group or whole catalog. Toggle one or more recipes, then choose a folder. Jobs use a snapshot of settings at export time. Names carry **-RenART** and a counter if needed. **Cancel job** stops after the current output. Completed copies remain.
9. **Open in Canvas** saves a new rendered PNG in a folder you select and launches Canvas. Save the resulting layered work as LYR. To pass it back to Photo, import the LYR or a PSD copy as rendered artwork.

## Shortcuts

| Keys | Action |
| --- | --- |
| Ctrl+I / Ctrl+N | Add photos / import a folder |
| Ctrl+O / Ctrl+W | Open an image or catalog / return Home |
| Ctrl+S / Ctrl+Shift+S | Save catalog / Save as |
| G / D | Library / Develop |
| Left, Right, mouse wheel | Previous or next photo |
| Ctrl+C / Ctrl+V | Copy or paste adjustments |
| Ctrl+D / Ctrl+E | Open in Canvas / export copies |
| F1 | Shortcut reference |

## File support

| Format | Behavior |
| --- | --- |
| JPEG, PNG, TIFF, BMP | First frame through Windows Imaging Component or GdkPixbuf on Linux. Export JPEG at quality 95, PNG or TIFF. Web JPEG fits within 2,048 pixels on the long edge without enlarging. JPEG composites transparency over white. |
| CR2, CR3, NEF, ARW, DNG, ORF, RW2, RAF, HEIC, WebP | Input depends on installed Windows codecs and camera support. A codec may return a rendered preview. These camera formats have not been verified here. Use an RGB TIFF if a file does not decode. |
| LYR and PSD | Rendered input. Photo prefers the saved PSD composite. PSD export creates one RGB/8 pixel layer. Use Canvas to preserve layers. Canvas size limits apply to this exchange. |
| XMP | Load XMP reads a numeric attribute subset for the selected photo. Export creates a separate settings file. RenART retains a full edit in its own attribute. Standard attributes cover rating, exposure, contrast, highlights, shadows, whites, blacks, vibrance, saturation and brightness. Third-party renderers can interpret them differently. Existing sidecars are never merged or automatically applied. |
| RPHOTO | Local referenced catalog. If a source goes offline select it, enter Develop and click **Locate original**. Only open catalogs you trust since they reference file paths. Recent catalog paths stay in the local RenART/Photo folder. |

## Limits and verification

- Processing uses display-referred 8-bit RGB. Temperature and tint are relative offsets. No native sensor development, embedded profile conversion, 16-bit pipeline or guaranteed metadata preservation. Keep original files. Lightroom and Capture One catalogs cannot be opened.
- Standard photo sources are limited to 64 million pixels and 16,384 pixels per side. PSD, LYR and direct Canvas transfer use the Canvas limits of 16,777,216 pixels and 8,192 per side. Catalogs hold up to 10,000 items and 16 MiB of text.
- The working preview is capped at 1,800 pixels on the long edge. A moving slider uses up to 800 pixels. The working preview returns automatically after release. You can drag sliders while comparing the before and after versions. Export decodes the source again. Edits to the original in another program can change export results. Reopen your catalog after external changes. Several large buffers may be needed during full-size export.
- Automated Windows checks exercise JPEG, PNG, TIFF, PSD, LYR, XMP, multi-format jobs, catalog parsing, non-destructive editing and UI sizing. Validate a small sample before processing a large shoot.

Reference documentation includes [Windows codecs](https://learn.microsoft.com/en-us/windows/win32/wic/native-wic-codecs) and the [Camera Raw settings namespace](https://developer.adobe.com/xmp/docs/xmp-namespaces/crs/).
