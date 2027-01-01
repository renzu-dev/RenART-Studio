# RenART Vector 0.11.0

**Linux x64** — See [Linux setup](LINUX.md) for dependencies and compatibility. Start `./renart-vector` from the extracted folder. The .exe paths below apply to Windows.

Start **Vector** in RenART Launcher or open **Apps/Vector/RenART-Vector.exe** directly. The editor runs locally on Windows x64. All drawing tools and exports work without FFmpeg.

## Explore an illustration

1. On Home, choose **Ascent example**. The illustration has 25 objects, including the sun, mountains, lake, lettering and foreground trees. The sun is selected.
2. Drag the sun to move it behind the peaks. Hold Shift while dragging a corner to scale proportionally. The round handle rotates the selection. Shift snaps rotation to 15°.
3. Click the **Fill** label and choose a swatch. Click **Fade** and pick a second color for a vertical gradient. Choose **Solid** to return to a flat fill. Click a color chip for the system picker or type six hex digits in Appearance.
4. Press **A**, click a point on the sun and drag one of its handles. Hold Alt to move a handle independently. Double-click an edge to split the curve without altering its shape. Choose **Corner** to collapse both handles or **Smooth** to create tangents.
5. Press **Ctrl+Z** to undo the last edit. Save with **Ctrl+S**, then reopen your SVG to continue editing. Choose **Export** for a PDF, transparent PNG, SVG copy or separate pixel layers.

## Make a logo

1. Start **New project**. Use **Page** for a preset or click either page dimension to type a custom value. Page size changes the visible area and leaves object coordinates alone.
2. Press **L** and Shift-drag a circle. Press **Ctrl+D**, make the copy smaller and move it over the original. Press **V** and Shift-click the original. Use **Center** then **Middle** to align the pair.
3. Click **Subtract** to cut the front circle out of the back. **Add** keeps the union, **Intersect** keeps the overlap and **Exclude** removes the overlap. Select two closed paths. Complex, touching or self-intersecting outlines can be ambiguous. Combining converts curves to short straight edges and takes the back object's paint. Keep a copy if you will need the original curves.
4. Press **T**, choose a font and size, click the page and type. Press Enter to convert characters to editable outlines. Use **F2** for the object name. Changing that name does not change the letters.
5. Shift-click the mark and the type and press **Ctrl+G**. Select the group on the stage to move it as one piece. Select an individual object in Layers for detailed edits. **Ctrl+Shift+G** ungroups. Grouping brings selected items together at the frontmost selected position.
6. Turn on **Alpha** to check the transparent areas. A white editing page is transparent by default. Draw a white rectangle and move it to the back for a white background.

## Drawing and editing

- **Pen (P)** places corners with clicks and curves with drags. Shift constrains the next segment or direction handle to 45° increments. Click the first point to close a shape with three or more points. Enter finishes an open path. Choose a fill for a closed region.
- **Pencil (N)** draws freehand. **M** draws rectangles, **L** ellipses, **S** stars and the backslash key draws lines. Hold Shift for equal dimensions or constrained angles.
- **Select (V)** moves objects. Shift-click to add or remove an object. Drag a box around complete objects to select several. Click one alignment command to align a single object to the page or several to their collective bounds. Type X, Y, W or H in Transform for precise values.
- **Nodes (A)** edits one curve at a time. Delete removes a selected anchor. Use **Open path** or **Close path** to toggle the selected contour. Double-click an object with Select to enter Nodes.
- **Sample (I)** picks color from the top visible, unlocked object under the pointer. Choose a target paint first. **X** swaps fill and stroke. The weight slider uses tenths of a pixel. Shift-drag for fine adjustment, Ctrl+wheel to nudge, double-click to reset and Esc to cancel a drag. Click a value for exact entry.
- **Hand (H)** pans and **Zoom (Z)** zooms at the cursor. Shift-click to zoom out. Scroll over the page to zoom or over Layers to browse objects. **0** fits the page. **G** toggles the grid and **Snap** uses ten-pixel steps. **Ctrl+1** shows outlines. These view aids stay out of exports.

## File exchange

SVG is the editable project. **Ctrl+O** opens projects or artwork and **Ctrl+I** places files in an open illustration. Drop files onto Home to start from their dimensions. Placing a large illustration or image fits it to the page. Embedded images retain their source pixels. Saving an imported third-party SVG asks for a destination. Use a new filename to protect the original.

| Format | Support |
| --- | --- |
| SVG | Read and write paths, compound outlines, basic shapes, solid paints, round strokes, simple groups, two-stop vertical gradients and embedded PNGs. Arcs and quadratic segments become cubic curves. |
| PDF | Export a single RGB page with vector paths and outlined lettering at 96 artwork pixels per inch. Placed bitmaps remain images. No PDF import, bleed controls or CMYK conversion. |
| PNG | Open, place or export at 1×, 2× or 4×. Output is limited to 8,192 pixels per side and 16,777,216 pixels total. |
| PSD and Canvas LYR | Place supported layers as separate embedded images. Export each object as a raster layer clipped to the page, up to 80 layers. Save a new filename. |
| JPEG, BMP, TIFF | Open or place a decoded bitmap. |

The SVG reader handles a subset of SVG. Outline live text, embed external images and expand effects in the source editor. Stylesheets, filters, masks, symbols, clipping paths, scripts and native Illustrator or Affinity projects are unsupported. Nested groups simplify to one level. Imported line caps and joins become round. Nonuniform transforms, transparency and blend modes may look different. Check the result before delivery.

Keep artwork within 1,024 objects, 100,000 anchors and 256 MB of placed pixels. SVG input is limited to 128 MB. Large artwork can take time to export.

## Shortcuts

| Keys | Action |
| --- | --- |
| Ctrl+N / Ctrl+O / Ctrl+I / Ctrl+W | New, open, place, Home |
| Ctrl+S / Ctrl+Shift+S / Ctrl+E | Save, save as, export |
| Ctrl+A / Ctrl+D / Delete | Select unlocked visible objects, duplicate, delete |
| Ctrl+C / Ctrl+X / Ctrl+V | Copy, cut and paste inside Vector |
| Ctrl+G / Ctrl+Shift+G | Group and ungroup |
| [ / ] | Move back or forward in the stack |
| Arrows / Shift+arrows | Nudge one or ten pixels |
| Ctrl+Z / Ctrl+Y / Esc / F1 | Undo, redo, cancel, show shortcuts |
