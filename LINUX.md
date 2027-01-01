# RenART Suite for Linux

The Linux x86-64 preview runs the same Rust editors as Windows. It uses GTK 3, Cairo and Pango for the desktop, GdkPixbuf for image files, Cairo for vector artwork and SDL2 for sound. The release targets Ubuntu 24.04 x64. Other distributions may need a source build. Wine and Windows fonts are unnecessary.

## Install on Ubuntu 24.04

1. Download **RenART-Suite-Linux-x64.zip** from [GitHub Releases](https://github.com/renzu-dev/RenART-Studio/releases/latest). The release also includes SHA256SUMS.txt so you can compare the download with `sha256sum RenART-Suite-Linux-x64.zip`.
2. Install the shared libraries and fonts. FFmpeg includes FFprobe and enables Video, MP4 output in Animation and compressed audio in Audio.

~~~sh
sudo apt update
sudo apt install unzip libgtk-3-0t64 libsdl2-2.0-0 fonts-dejavu-core fonts-liberation2 ffmpeg
~~~

3. In a terminal in the download directory, extract the complete archive to a new folder. Run the launcher as your normal desktop user.

~~~sh
unzip RenART-Suite-Linux-x64.zip
cd RenART-Suite-0.11.0-Linux-x64
sha256sum --check SHA256SUMS.txt
./renart-launcher
~~~

If a graphical archive manager drops the execute permissions, run `chmod +x renart-*` inside the extracted suite directory. Keep the nine programs, icons and examples together. To upgrade, extract the next release into a fresh folder. Save projects outside the application folder.

## Open a project

Press an arrow key to select an app and Enter to start it. You can also run any editor directly. The Linux names are `renart-canvas`, `renart-photo`, `renart-video`, `renart-animation`, `renart-vector`, `renart-audio`, `renart-3d` and `renart-layout`. The [quick start](START-HERE.md) covers the built-in examples. Windows paths in those guides refer to the corresponding Linux programs.

~~~sh
./renart-canvas Examples/Opening.psd
./renart-video Examples/Coastal-study.rvideo
./renart-3d --render --example Camera.r3d
./renart-3d --render Camera.r3d Camera.glb
~~~

## Compatibility

- The preview is tested on Ubuntu under X11 using a virtual display. On a Wayland desktop with XWayland installed, try `GDK_BACKEND=x11 ./renart-launcher` if you encounter compositor or menu issues. Native Wayland and physical audio hardware need further testing.
- Use UTF-8 filenames. Linux paths are case-sensitive. Keep external footage and catalog originals with their projects. Relink media if Windows drive letters or absolute paths have changed. Back up valuable files before moving between platforms.
- Photo supports the system's GdkPixbuf decoders. For predictable results use JPEG, PNG or TIFF. Windows-only imaging extensions are unavailable. Convert camera RAW files first. Fonts use Linux substitutes, so check line breaks, title width and page layout before export.
- Playback and recording use the default SDL2 audio devices. Check your desktop's microphone permissions and default input if recording fails. Recent-file lists live under `$XDG_DATA_HOME/RenART` or `~/.local/share/RenART`.
- If a binary reports a missing library, check `ldd ./renart-launcher` and install the matching runtime package. Older distributions can build locally with the instructions below.

## Build and test from source

Install current stable Rust, Cargo and the Rustfmt and Clippy components. In the repository root on Ubuntu 24.04, install the runtime packages above and these additional tools.

~~~sh
sudo apt install build-essential pkg-config libgtk-3-dev libsdl2-dev python3 xvfb xauth xdotool
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
SDL_AUDIODRIVER=dummy xvfb-run -a cargo test --locked --workspace --release -- --test-threads=1
cargo build --locked --workspace --release
./target/release/renart-launcher
~~~

Run `SDL_AUDIODRIVER=dummy xvfb-run -a python3 tools/linux.py --verify` to package the x64 suite, check the extracted files, exercise command-line rendering and open all eight editors through the launcher. The resulting archive is `dist/linux/linux.zip`. Run this UI automation on its own virtual display.
