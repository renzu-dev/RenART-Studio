# Contributing to RenART Suite

Describe a concrete workflow and its expected result. For instance, give the dimensions of a test image, the edits applied and the expected alpha values. Include reproduction steps and a small redistributable fixture or a generator.

## Design an app

Use [Canvas and the workflow references](docs/WORKFLOWS.md) for every app. Inspect the current Canvas workspace and verify the selected professional workflows in public documentation before implementing them. Exercise the interaction with original files and record the limitations.

## Original implementation

Use public specifications, independently described behavior and tests built from files you created or have permission to use. Write new code, artwork, example files and documentation. Keep private source, extracted assets, interface screenshots from other products, vendor branding and protected implementation details out of contributions. Record the origin, license and notices for every external dependency and fixture. Do not implement access-control workarounds.

The initial workflow research used ArtCraft's public [suite overview](https://getartcraft.com/) and [PhotoCraft feature description](https://getartcraft.com/apps/photocraft). The 0.2 tool review also used [PhotoCraft's public feature list](https://github.com/storytold/photocraft) and Adobe's [selection](https://helpx.adobe.com/photoshop/desktop/make-selections/get-started-selections/selection-tools-overview.html) and [painting](https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/fill-objects-selections-layers/painting-tools-overview.html) guides. Format references are listed in [the interchange guide](INTERCHANGE.md). The RenART project format, sample, interface and renderer are independent implementations.

## Pull requests

Keep changes focused. Include an automated test, the commands used to verify it and a short explanation of any change to the file format or pixel output. Record timings and peak memory for performance work. Avoid adding Windows dependencies to the engine. Contributions are under the project's MIT license.

```text
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --release
cargo build --locked --release --workspace
```

For a release test on Windows, set RENART_PREVIEW_DIR to a fresh absolute directory before running the tests. They will write native layout captures, the generated sample project and its reference PNG there. Run the release executable with --render and compare the output with the reference. Also exercise file pickers, editing, saving, reopening, unsaved-change prompts, zooming and dragging at your normal display scale.

Avoid posting personal photos or project files in public issues. The .lyr format stores all imported pixels, including hidden content.
