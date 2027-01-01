# Website and downloads

The public site and its source, Windows and Linux packages come from the same commit. Windows tests, the release build and the Linux workspace and packaged launcher tests must pass before deployment. A separate macOS workflow checks the portable engine on pull requests and relevant changes to main. Pull requests only run checks. Use the Actions tab to diagnose any failed build.

## Preview the current commit

On Windows with stable Rust, Python 3.11 or newer and Git, run the following commands in a clean checkout.

~~~powershell
cargo test --locked --workspace --release
cargo build --workspace --locked --release
py tools/build_site.py
Start-Process dist/site/index.html
~~~

Add `--offline` to the build command to create a portable `dist/RenART-Suite.html` preview. It embeds the Windows and source archives. The Linux download is included on the public site when the Linux build artifact is available. For a local preview of a previously packaged version, use `--windows-zip` with a matching verified ZIP. The workflow always builds the executables from the current commit.

Update web/index.html for site copy and layout. The workflow supplies fresh application screenshots from the Windows tests. The Windows ZIP checksum and size are calculated during packaging. Bump the version in the Rust manifests and Cargo.lock for a new release and update the quick-start and compatibility documents.

The Windows ZIP contains the launcher and eight editors. Layout captures layout-edit.png and writes the Tideline project and RGB PDF. With --screens the site includes both on the Layout tab. The offline build embeds both files. The 3D workspace test captures 3d-edit.png and writes the Solstice project and models. With --screens the site offers R3D and GLB downloads on the 3D tab. The offline build embeds both. Python checks compare the exported glTF, GLB and OBJ geometry. The Audio workspace test generates audio-edit.png and renders After-Hours.wav. With --screens the site includes this mix in a player on the Audio tab. The offline build embeds the clip. Without --screens the website uses the checked-in screenshots and omits the player. Vector builds Ascent from curves and outlined text. Its Windows test writes vector-edit.png and export fixtures for tools/test_vector.py. Animation builds the Orbit project from its own embedded example code. The Windows test writes animation-edit.png for the site and alpha fixtures for tools/test_animation.py. To run these checks locally, set RENART_PREVIEW_DIR to an existing capture directory before running the Rust and Python tests.

The Windows package also includes a six-second Video practice project. The two stills come from canvas/assets. The compressed layered title in docs/Opening.psd.gz comes from Opening.psd written by the Video workspace test when RENART_PREVIEW_DIR is set. Keep those sources and the sample filenames in tools/build_site.py in sync when changing the sample.

## Publication

The suite version comes from the Canvas and engine manifests. For each release, use the same new three-part version in both manifests, refresh Cargo.lock and add a section headed `## X.Y.Z — YYYY-MM-DD` above older versions in CHANGELOG.md. Write notes for the people using the apps. Add any migration instructions and compatibility limits. For a full release, place the matching verified Linux artifact at `dist/linux/linux.zip` before building the site. Run `py tools/release.py prepare` after building the site to check the notes and prepare all three archives locally.

After both desktop builds and tests pass on main, the release job creates a tag for that commit and attaches the Windows ZIP, Linux ZIP, source ZIP and checksums. The changelog section becomes the release description. A repeat push for the same version leaves its published files unchanged. The site follows the latest passing main build and can be newer than the tagged release.

The owner can run `py tools/publish.py` from a fresh source tree to create the public project, push the source and enable GitHub Pages. Git and GitHub CLI must be installed. The command targets only renzu-dev/RenART-Studio. It will stop on unrelated history, private visibility or an unexpected remote. Authenticate using the GitHub CLI browser flow with permission to publish Actions workflows.

For subsequent updates, review the changes and push the completed commit to main. The deployment workflow replaces the page and its downloads after the checks pass. Local unsaved edits stay on the computer.
