# RenART Suite maintenance

For every new suite version, update both Rust manifests and Cargo.lock. Add a dated section at the top of CHANGELOG.md with the user-visible changes and any upgrade steps. Run tools/release.py prepare after building the site. Check the published GitHub Release, both ZIP downloads and the changelog after pushing main. Never reuse a published version for changed binaries.

Keep the Rust sources, public README, website and guides consistent. When a desktop feature changes, refresh the relevant screenshots from RENART_PREVIEW_DIR, document compatibility limits and update the app descriptions and roadmap as needed. Run the formatting, Clippy, release tests and build commands from README.md. Then check the site with Python 3.11 or later and tools/build_site.py.

For completed, reviewed updates in the owner's publishing checkout of renzu-dev/RenART-Studio, commit only the relevant project files and push main to origin. Check the deployment and Windows download. Never publish private artwork, temporary work, catalogs or credentials. Never force-push. On forks and in contributor checkouts, use a pull request instead.
