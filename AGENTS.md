# Working on a HyprZero Rudiment

Read README.md and docs/development.md before changing the project. For native program or DSP work, read the public SDK contract for the ABI you use. The Rust crate is hyprzero-rudiment-sdk. A Rudiment can use project operations, visuals, sound or combinations of these capabilities.

Start with `rudiment.template.json` and the README in the new project. The default program implements its Run command in `src/lib.rs`. The audio template processes stereo samples in `src/processor.rs`. A manifest-only package declares its contributions in `rudiment.template.json` and builds with `hypr rudiment build`.

- Keep package, command, parameter and module IDs stable after distribution. Change the package version for each Store release.
- Use the installed Hypr CLI to test and package the source. Never install or enable a package as a build side effect.
- Use the public Rust SDK. For DSP, keep allocation, I/O, locks, JSON and UI work outside realtime callbacks. Keep native ABI calls within their documented lifetimes. Prevent unwinding across the ABI.
- Use the project SDK for authored edits and Undo. Skills describe public operations and have no effect on permissions.
- Store fields live under store in rudiment.template.json. Keep the card and its optional images in store/. Commit the source, images and lockfile together.
- Run `cargo test --locked --lib` for Rust projects and `hypr rudiment build` for every package. Report the actual package and exercised behavior. Use the shared target during local qualification and preserve user data.

For a Rust project, run `cargo metadata --locked --format-version 1` from its directory in the build environment. Find the package named `hyprzero-rudiment-sdk` and open the `examples/` directory next to its `manifest_path`. This resolves the SDK selected by this project's lockfile. Read the example that fits the request. The development guide lists controls, picture nodes and parameter bindings. [SDK examples](docs/development.md#sdk-examples)
