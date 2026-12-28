# RenART layered project v3

The .lyr extension denotes a RenART file when the magic header below is present. All multibyte numbers use little-endian order. Dimensions use pixels. A string is a u32 byte length followed by UTF-8 data, up to 512 bytes, without a null terminator. Colors are straight-alpha 0xAARRGGBB words. The project embeds pixel sources. It has no external links or scripts.

## Header and layers

The first eight bytes are the seven ASCII letters LYRFILE and version byte 03. Canvas 0.3 reads versions 01, 02 and 03. Version 02 omits the new grade and mask control bytes. Version 01 also omits the mask field. Older Canvas builds cannot read v3. Four u32 fields follow in order, giving canvas width, canvas height, layer count and the zero-based active index. For an empty document, use zero for the active index. Serialize the layers from bottom to top. Each layer has these fields in order.

| Field | Encoding |
| --- | --- |
| Name | String |
| X and Y offsets | Two signed i32 values in the range −100000 to 100000 |
| Display width and height | Two u32 values in the range 1 to 32768 |
| Opacity | One u8 from 0 to 100 |
| Visible and locked | Two individual u8 flags, zero or one |
| Blend | One u8. Normal 0, multiply 1, screen 2, overlay 3, darken 4, lighten 5, difference 6, exclusion 7, hard light 8, linear dodge 9, subtract 10, linear burn 11 |
| Brightness, contrast, saturation | Three u8 values. Each represents the signed adjustment plus 100. Neutral is 100. |
| Adjustments (v3) | Six u8 values with a +100 bias in order of temperature, tint, hue, vibrance, shadows and highlights. Range 0 to 200. |
| Mask controls (v3) | Density u8 from 0 to 100, then enabled u8 equal to 0 or 1. Defaults for older files are 100 and 1. |
| Mask (v2 and v3) | A u32 width of zero means no mask. Otherwise a u32 height follows, then width times height row-major u8 coverage values, 0 hidden through 255 visible. The mask scales with the layer. |
| Payload kind | One u32. Rectangle 0, type 1, raster 2 |
| Payload | See below |

Rectangle data is a single color word. Type data starts with a string, then three u8 values for font index, outline width in pixels and shadow flag. The last two fields are u32 font size and color word. Font order is Impact, Arial Black, Segoe UI, Georgia and Consolas. Allowed sizes are 5 through 600 px. Outline is 0 through 16 px. A host supplies rasterized glyphs on load.

Raster data begins with source width and height as u32 fields followed by width times height color words in top-to-bottom row order. A transparent pixel may contain RGB values. Interpolate using premultiplied color, then convert back to straight alpha.

See engine/src/project.rs for the reference parser. Validate dimensions and total memory before allocating pixels. The reader rejects unknown versions and layer kinds. All versions exclude undo history, display zoom, selection handles, cached type surfaces and file paths.
