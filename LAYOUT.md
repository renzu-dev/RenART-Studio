# RenART Layout · 0.11.0

**Linux x64** — See [Linux setup](LINUX.md) for dependencies and compatibility. Start `./renart-layout` from the extracted folder. The .exe paths below apply to Windows.

Start **Layout** in RenART Launcher or open **Apps/Layout/RenART-Layout.exe**. Click or press a key to skip the splash. Home offers new publications, recent projects, an IDML importer and the optional Tideline example.

## Edit a three-page magazine

1. Choose **Open example**. Tideline has a cover and a two-column story that continues onto page three.
2. Double-click the masthead. Select its text with **Ctrl+A**, type a short title and press **Ctrl+Enter**. Press **Esc** to cancel instead. **Enter** by itself starts a new paragraph.
3. Select the cover photograph. Drag the **Pan X** slider to adjust the crop. The preflight warning for this photograph is intentional. Its effective resolution at cover size is below 144 pixels per inch. Choose **Replace** for higher-resolution art, or make the picture frame smaller.
4. Open page two and double-click the article. The editor shows the whole story, including the part on page three. Add a paragraph and apply it. Try a different type size or column count. Click **Preflight** to locate any text that does not fit.
5. Press **W** to review the page without controls on the paper. Press **W** again to edit. Save an editable **RLAYOUT** with **Ctrl+S**, then export a PDF with **Ctrl+E**.

## Build a publication

Choose **New publication** for A4, US Letter, A5, square or landscape. In the Document panel, enter a custom width and height, margins, bleed and guide column count in points. There are 72 points per inch. Page size and guides apply to the entire publication. Resizing the paper keeps existing frame positions. Automatic numbering adds a small page number near the lower right of every page.

- **Pages** lets you add, copy, delete or reorder pages. Scroll the thumbnail strip for longer documents. The last page cannot be deleted.
- Press **T** and drag a text frame. Double-click it or choose **Edit story**. The **Style** menu applies a display, heading, body or caption preset. Type settings apply to the entire selected frame. Leading is a percentage of type size. The text column count and gutter are independent of document guides.
- **Link frame** starts a drawing tool for a continuation. Draw on the same page or select a later page first. **Flow +** adds a full-margin continuation after the last page of the thread, reusing an empty following page if available. **Split story here** starts a separate story at the selected continuation. Reading order follows page order, then frame creation order on each page.
- **R** draws a colored rectangle. Choose a swatch or the hexadecimal color button. Select stacked objects through **Layers**. Use **Raise**, **Lower**, **Center** and **Lock** in the Frame panel. Lock prevents direct changes to that frame. A linked story still reflows through locked frames.
- Use **Place** or drop files to add artwork and UTF-8 plain text. PSD and Canvas artwork use a flattened composite. **Fill frame** crops proportionally. **Fit inside** keeps the whole image visible. Pan adjusts the position within the frame. Double-click an image to replace it.
- Copying a text frame creates an independent copy of its whole story. Copying a page duplicates its stories and preserves links between frames on the copied page. Deleting a linked frame sends its text to remaining frames. Removing the last frame removes the story. Undo can restore it.

## Controls

| Task | Gesture |
| --- | --- |
| Select, draw text, draw rectangle, pan | V, T, R, H |
| Move or resize | Drag inside a frame or drag an edge or corner handle. Shift temporarily bypasses snapping. |
| Position precisely | Click a numeric value or use arrows. Shift+arrow moves ten points. |
| Adjust a slider | Shift-drag for fine control, Ctrl+wheel to nudge, double-click to reset |
| Zoom, fit, proof | Wheel around the pointer, Ctrl+0, W |
| Change page | Page Up or Page Down |
| Copy, paste, duplicate, delete | Ctrl+C, Ctrl+V, Ctrl+D, Delete. Frame copy uses the app clipboard. |
| Undo, redo, cancel | Ctrl+Z, Ctrl+Y, Esc |
| New, open, place | Ctrl+N, Ctrl+O, Ctrl+I |
| Save, save as, export | Ctrl+S, Ctrl+Shift+S, Ctrl+E |

## Check and deliver

Click **Preflight** to cycle through overset text, low image resolution, frames entirely outside the trim and characters outside the text PDF character set. A red plus marks an overflowing thread. Enlarge the last frame or add a continuation before exporting any PDF. Single-page image exports capture only visible text.

| Format | What it keeps |
| --- | --- |
| RLAYOUT | Editable pages, stories, frame settings, locks and embedded images. Undo history, selection and view settings are temporary. |
| PDF | All pages, selectable Western European text, vector rectangles and embedded RGB pictures. The bleed option expands the media box and preserves the trim box. Extend art beyond the page edges to fill the bleed. |
| Raster PDF | All pages rendered as pixels at up to 144 ppi. Use this for characters outside WinAnsi. Text is no longer selectable. |
| PNG, JPEG, PSD or Canvas LYR | A trimmed snapshot of the current page at up to 144 ppi. PSD and LYR contain one composite layer. |
| IDML import | Equal-sized pages and simple axis-aligned text frames. Rebuild graphics and review all styles, text and reading order. |

The preview uses Windows Arial, Times New Roman and Courier New. Text PDF uses the corresponding standard Helvetica, Times and Courier families. Font substitution can change glyph appearance. This RGB preview has no PDF/X, CMYK separations, font embedding, full complex-script shaping or professional press certification. Check a proof with your printer.

Projects support 128 pages, 1,500 frames, 32,760 UTF-8 bytes per story, 1 MiB of text in total and 96 MiB of unique decoded artwork. The raster PDF option has a 24-megapixel total budget. See [compatibility](INTERCHANGE.md#layout) for import limits.
