# Slider interaction and performance

## Using the controls

- Grab the handle where it sits. Click a different part of the track to jump to that value.
- Hold Shift while dragging to slow movement to one-tenth speed. Pressing or releasing Shift preserves the current value.
- Ctrl+wheel over a horizontal slider moves one unit per notch. Exposure uses hundredths of an EV. A high-resolution wheel can send several partial movements to complete one notch.
- Double-click to return a horizontal adjustment to its default. The default is zero for tone controls and 100% for opacity and mask density.
- Escape during the drag restores the starting value. A changed drag creates one undo step. Clicking the handle without moving it keeps redo history intact.

## Implementation for new apps

Reuse the Slide, Wheel, thumb and Preview components in canvas/src/controls.rs. Canvas uses these for tone, opacity and mask density. Its vertical hue strip also uses the shared fine-drag calculation. Photo uses them for all thirteen sliders and keeps split comparison visible during edits.

Keep authoritative settings separate from temporary preview pixels. Update the controls immediately, pass an immutable snapshot to the worker, and retain only the latest pending request. Consume completed previews on the UI thread. Invalidate outdated work before a new gesture, a source change, an undo, a cancellation or a final render. Always sample the release position, even when the last motion event was coalesced. Save one history entry for a real change. Ensure export and other pixel readers can obtain the exact result immediately.

Video uses the same gesture handling for its audio and artwork sliders. Its preview worker requests a frame at the playhead and skips superseded requests. Playback streams reduced frames and 48 kHz stereo in bounded queues. Export uses the same cut list and media at the selected output dimensions.

Canvas and Photo use a live preview up to 800 pixels on the long edge. Photo reuses the ungraded crop and caches thumbnails. Canvas reuses a scaled layer stack and a precomposited backdrop for the current drag. On release, Photo restores its working preview up to 1,800 pixels and Canvas restores the full document composite. The engine processes independent row bands on up to six CPU threads when the image is large enough. No external runtime is required.

## Reproducing the measurements

Run the following on Windows x64 from the source root.

~~~powershell
cargo test --locked --release --bin renart-photo --bin renart-canvas drag_timing -- --ignored --nocapture
~~~

Each timing case moves a slider through 24 positions in a 1440 × 900 workspace. A sample includes input handling, waiting for the rendered preview, painting the offscreen window surface and a GDI flush. Release is timed separately. Desktop composition, monitor refresh and physical input latency are outside the measurement. The desktop application itself does not wait for every submitted job.

| Test | 0.4.0 median | 0.4.1 median | 0.4.1 p95 | 0.4.1 final redraw |
| --- | ---: | ---: | ---: | ---: |
| Photo exposure, 1536 × 1024 wave with Coastal film | 39.67 ms | 11.16 ms | 12.31 ms | 18.34 ms |
| Canvas saturation, 3840 × 2160 raster at 85% opacity over a solid backdrop | 184.78 ms | 7.96 ms | 10.79 ms | 53.24 ms |

These are individual release-build runs on a Windows host reporting 28 logical processors. Results vary with hardware, window size and content. Photo reached a peak working set of about 37 MiB in a separate hidden-window check with one photo and 300 queued mouse movements. That check covers catalog persistence and source integrity. Large shoots and more complex layers can use substantially more memory.

For release checks, include a rapid reversal, loss of capture, an unchanged drag, the two extrema, entry into fine mode mid-gesture, an immediate undo, switching photos while rendering and a saved output compared to a fresh render. Keep the control responsive when the preview cannot keep up.

Animation uses the same slider gestures on all five transform values. A drag begins from the selected pose. Cancel restores the original track, including whether a key existed. One completed drag takes one undo step. Keys stop one frame before their neighbors. The rotation handle tracks full turns across the ±180° boundary and snaps to 15° with Shift.

The preview worker limits the longer edge to 640 pixels while dragging or playing and 1280 when paused. Playback follows elapsed time. Onion skin only appears while paused. Export samples every frame at the project dimensions on a separate worker.

Vector uses one undo step per completed drawing, transform or slider gesture. The preview worker rasterizes only the visible page area, with a 2,048-pixel preview limit on the longest side. The editing overlay draws the original curves and handles. PDF and SVG export directly from the geometry. Transparent PNG and pixel layers are rendered independently at the chosen output size.

Audio applies the same slider gestures to track, clip and master settings. Gain, mute, solo, pan and master changes ramp over up to five milliseconds. The Windows worker owns the audio buffers and takes only the latest mix settings. Each 576-frame output block covers 12 ms. The timeline samples cached peaks and repaints independently. Undo entries share immutable audio with the current session. The Windows device test sends only silence and capture tests use generated samples.

3D computes drag transforms from the initial geometry and selection. One completed drag takes one undo step. Esc restores the starting state. Continuous wheel events zoom around the pointer on the target plane and share an undo step. The preview worker reuses geometry across camera, light and material changes. During a gesture it draws a reduced draft with a depth buffer and falls back to rays for camera crossings or excessive overdraw. The settled view and still exports trace four samples per pixel. Test a shared corner, a group rotation and a camera recall in both projections.

Layout measures character advances independently of zoom and uses the same line breaks in the editor and PDF exporter. A story flows through its frames in page order, then frame creation order. Dragging uses a lower-resolution page, keeps cached thumbnails and takes one undo step on release. Frame hit targets and guides stay at display resolution. Shift bypasses frame snapping and slows slider movement. The multiline story editor reserves Enter for paragraphs. Ctrl+Enter applies the story and Esc cancels.
