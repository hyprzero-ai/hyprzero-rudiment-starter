# Working on a HyprZero Rudiment

Read README.md and docs/development.md before changing the project. For native program or DSP work, read the public SDK contract for the ABI you use. The Rust crate is hyprzero-rudiment-sdk. A Rudiment can use project operations, visuals, sound or combinations of these capabilities.

The root project is a small native program. Its Run command is implemented in src/lib.rs. The audio variant starts with stereo pass-through. Gain and the ACP agent are separate examples.

- Keep package, command, parameter and module IDs stable after distribution. Change the package version for each Store release.
- Use the installed Hypr CLI to test and package the source. Never install or enable a package as a build side effect.
- Use the public Rust SDK. For DSP, keep allocation, I/O, locks, JSON and UI work outside realtime callbacks. Keep native ABI calls within their documented lifetimes. Prevent unwinding across the ABI.
- Use the project SDK for authored edits and Undo. Skills describe public operations and have no effect on permissions.
- Store fields live under store in rudiment.template.json. Keep the card and its optional images in store/. Commit the source, images and lockfile together.
- Run the public package tests and hypr rudiment build after a complete change. Report the actual package and exercised behavior. Use the shared target during local qualification and preserve user data.

After Cargo fetches the public SDK, use `cargo metadata --format-version 1` to locate the manifest of `hyprzero-rudiment-sdk`. Its sibling `examples/` contains complete public examples for the version in Cargo.lock.
