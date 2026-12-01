# Develop a HyprZero Rudiment

## Build the template

Use Rust 1.96 or later and a Hypr CLI with `hypr rudiment pack`. The example below is for Apple Silicon. The SDK candidate is tested in a local Cargo registry. Its lockfile pins the archive used for that rehearsal. To test another candidate, use a disposable checkout, point Cargo at that registry and run `cargo generate-lockfile` there before the locked build below. At the first public release, maintainers regenerate and check in the lockfile against crates.io.

```sh
cargo test --locked --lib
cargo build --locked --lib
mkdir -p dist
hypr rudiment pack rudiment.template.json target/debug/libhyprzero_rudiment_template.dylib dist/stereo-template
```

Install the package, add **Stereo Template** to the graph and connect a stereo recording to its input and its output to Audio Out. Both channels pass through at their original levels. Edit [src/processor.rs](../src/processor.rs) to write your own DSP. Give a distributed package its own publisher, package and module IDs in the manifest, and match the module ID in [src/lib.rs](../src/lib.rs).

## Build the Gain example

Run the following in `examples/gain/`. The command uses the example's default Cargo target directory.

```sh
cargo build --locked --lib
mkdir -p dist
hypr rudiment pack rudiment.template.json target/debug/libhyprzero_rudiment_starter.dylib dist/starter-gain --skills skills
```

The generated `dist/starter-gain/` folder contains `rudiment.json` and the library identified by its size and BLAKE3 digest. The packager requires a new destination for each build. If you use another name, substitute it in the test command below.

To try Starter Gain, install that folder in HyprZero. Right-click empty space in the Graph and choose **Add Rudiment… → Starter Gain**. Connect a playing stereo source to **Audio in** and **Audio out** to your output. In the Inspector, lower **Gain** from `1` to `0.5` to hear the level drop by about 6 dB. [Package installation](../README.md#try-it-in-hyprzero)

## Check the Gain package

Run the example checks from `examples/gain/`:

```sh
cargo test --locked --features packaging
cargo fmt --check
cargo clippy --locked --all-targets --features packaging -- -D warnings
cargo build --locked --features packaging --bin rudiment-starter-package
export HYPR_STARTER_PACKAGER="$PWD/target/debug/rudiment-starter-package"
export FERMENT_TEST_STARTER_PACKAGE="$PWD/dist/starter-gain"
cd ../..
cargo test --manifest-path host-tests/Cargo.toml
cargo test --manifest-path host-tests/Cargo.toml --test native -- --ignored
```

Host tests use a sibling Hypr checkout named `hyprzero`. Set `HYPR_CLI` to its CLI if it is outside PATH. The desktop editor and audio fixture can also be run from that checkout with `just rudiment-starter-check DJ_PACKAGE STARTER_PACKAGE` and absolute paths to the built packages.

## Adapt the effect

| To change | Start here |
| --- | --- |
| How the effect sounds | [src/gain.rs](../examples/gain/src/gain.rs) multiplies each stereo frame by the current gain. Values range from 0 to 1, with a default of 1. Changes apply at their exact frame without smoothing, so a sudden jump can click. |
| What appears in HyprZero | [rudiment.template.json](../examples/gain/rudiment.template.json) declares the module name, stereo ports, parameter and custom tile and node controls. The Inspector uses the host’s standard control for the same parameter. |
| Which effect a saved project loads | [src/lib.rs](../examples/gain/src/lib.rs) defines the publisher, package, module and parameter IDs. The example ships as `org.example/ferment-rudiment-starter` with module ID `org.example.starter.gain`. |
| How the host loads it | [src/native.rs](../examples/gain/src/native.rs) adapts the safe Rust processor to the native DSP ABI. [src/bin/package.rs](../examples/gain/src/bin/package.rs) bundles the compiled library and manifest. |

For a new Rudiment, set your Cargo name and version in [Cargo.toml](../examples/gain/Cargo.toml), match the version in `rudiment.template.json`, choose your own publisher and module ID, and keep the `ferment-rudiment-` prefix on the manifest package name. Rebuild with the new library filename. Once people save projects with your effect, keep its IDs and slot order stable. When adding a parameter, update the descriptor, manifest, DSP and tests together. Keep allocation, locks, file access and project SDK calls outside the audio callback. [Native DSP contract](https://github.com/hyprzero-ai/hyprzero/blob/main/crates/rudiments-sdk/src/abi/mod.rs)

## Package compatibility

Starter Gain 0.1.1 uses manifest format 1 and native DSP ABI 6. With the included agent skill it requires Rudiments SDK 1.11. The Gain effect alone requires SDK 1.2. The optional `rudiment-starter-package` compatibility command accepts `NATIVE_LIBRARY NEW_DIRECTORY [TARGET] [--skills DIRECTORY]`. It defaults to the current host target. When packaging a cross-compiled library, pass the target triple used to compile that library. Publish changed releases under a new package version. For same-version builds while developing in a project, see the [Rudiment Builder guide](https://github.com/hyprzero-ai/hyprzero/blob/main/docs/rudiment-builder.md).

## Optional agent skills

The [Starter Gain skill](../examples/gain/skills/starter-gain/SKILL.md) teaches an agent to set a node’s gain and read it back through the project SDK. Its [Python example](../examples/gain/skills/starter-gain/references/example.py) uses one undoable edit. Keep each skill in `skills/<name>/SKILL.md` and put supporting text beside it. The packager embeds both at packaging time. Repackage after editing the text. To build the SDK 1.2 variant, pass `--skills` with an existing empty directory.

## Other examples

- [ACP agent package](../examples/acp-agent/README.md) registers an installed command-line agent with HyprZero. It is a separate, manifest-only package and uses SDK 1.7 for its icon.
- [TypeScript media example](../examples/media.ts) reads waveforms and beat grids from a host-granted resource. Its [tests](../examples/media_test.ts) check cancellation and release using injected clients. To run them, install Deno and export the matching host SDK into a fresh `sdk/` directory in this checkout. If you have an earlier export, move it aside first.

```sh
(cd ../hyprzero && cargo build --locked -p ferment-headless)
../hyprzero/target/debug/ferment-headless --sdk sdk
deno test --check examples/media_test.ts
```
