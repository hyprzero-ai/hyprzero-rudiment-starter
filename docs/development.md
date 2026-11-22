# Develop a HyprZero Rudiment

## Build on macOS

The commands below target Apple Silicon. Install Rust 1.96 or later. Place the starter beside the matching HyprZero SDK and media engine checkouts so Cargo can resolve the local dependencies.

```text
Ferment/
├── hyprzero-rudiment-starter/
├── ferment-hypr/
└── ferment-perception-engine/
```

Run the following from `hyprzero-rudiment-starter/`. Cargo shares the host checkout’s `target/` directory. Build the DSP library first, then use the packaging tool to bundle it.

```sh
cargo build --locked --lib
mkdir -p dist
cargo run --locked --features packaging --bin rudiment-starter-package -- \
  ../ferment-hypr/target/debug/libhyprzero_rudiment_starter.dylib \
  dist/starter-gain
```

The generated `dist/starter-gain/` folder contains `rudiment.json` and the library identified by its size and BLAKE3 digest. The packager requires a new destination for each build. If you use another name, substitute it in the test command below.

To try Starter Gain, install that folder in HyprZero. Right-click empty space in the Graph and choose **Add Rudiment… → Starter Gain**. Connect a playing stereo source to **Audio in** and **Audio out** to your output. In the Inspector, lower **Gain** from `1` to `0.5` to hear the level drop by about 6 dB. [Package installation](../README.md#try-it-in-hyprzero)

## Check the native package

```sh
cargo test --locked --features packaging
FERMENT_TEST_STARTER_PACKAGE="$PWD/dist/starter-gain" \
  cargo test --locked --features packaging --test native -- --ignored --test-threads=1
cargo fmt --check
cargo clippy --locked --all-targets --features packaging -- -D warnings
```

The first test suite checks the DSP, package declarations, skills and ACP example. The second command loads your freshly built library in a temporary installation and feeds it stereo samples. It checks that a gain change takes effect at the specified frame, Stop All produces silence, and the host can disable and reactivate the effect. You can run it before opening the app. [Native integration test](../tests/native.rs)

To exercise the host’s editor and SDK together, run `just rudiment-starter-check DJ_PACKAGE STARTER_PACKAGE` from `ferment-hypr/` with absolute paths to both built packages. The DJ package supplies a stereo signal for this test. The harness checks the controls, processed audio, Undo and reopening a saved project.

## Adapt the effect

| To change | Start here |
| --- | --- |
| How the effect sounds | [src/gain.rs](../src/gain.rs) multiplies each stereo frame by the current gain. Values range from 0 to 1, with a default of 1. Changes apply at their exact frame without smoothing, so a sudden jump can click. |
| What appears in HyprZero | [src/package.rs](../src/package.rs) declares the module name, stereo ports, parameter and custom tile and node controls. The Inspector uses the host’s standard control for the same parameter. |
| Which effect a saved project loads | [src/lib.rs](../src/lib.rs) defines the publisher, package, module and parameter IDs. The example ships as `org.example/ferment-rudiment-starter` with module ID `org.example.starter.gain`. |
| How the host loads it | [src/native.rs](../src/native.rs) adapts the safe Rust processor to the native DSP ABI. [src/bin/package.rs](../src/bin/package.rs) bundles the compiled library and manifest. |

For a new Rudiment, set your Cargo name and version in [Cargo.toml](../Cargo.toml), choose your own publisher and module ID, and keep the `ferment-rudiment-` prefix on the manifest package name. Rebuild with the new library filename. Once people save projects with your effect, keep its IDs and slot order stable. When adding a parameter, update the descriptor, manifest, DSP and tests together. Keep allocation, locks, file access and project SDK calls outside the audio callback. [Native DSP contract](https://github.com/lockvoid/ferment-hypr/blob/ux/redesign/crates/dsp-api/src/lib.rs)

## Package compatibility

Starter Gain 0.1.0 uses manifest format 1 and native DSP ABI 6. With the included agent skill it requires Rudiments SDK 1.11. The Gain effect alone requires SDK 1.2. The packager accepts `NATIVE_LIBRARY NEW_DIRECTORY [TARGET] [--skills DIRECTORY]`. It defaults to the current host target. When packaging a cross-compiled library, pass the target triple used to compile that library. Publish changed releases under a new package version. For same-version builds while developing in a project, see the [Rudiment Builder guide](https://github.com/lockvoid/ferment-hypr/blob/ux/redesign/docs/rudiment-builder.md).

## Optional agent skills

The [Starter Gain skill](../skills/starter-gain/SKILL.md) teaches an agent to set a node’s gain and read it back through the project SDK. Its [Python example](../skills/starter-gain/references/example.py) uses one undoable edit. Keep each skill in `skills/<name>/SKILL.md` and put supporting text beside it. The packager embeds both at packaging time. Repackage after editing the text. To build the SDK 1.2 variant, pass `--skills` with an existing empty directory.

## Other examples

- [ACP agent package](../examples/acp-agent/README.md) registers an installed command-line agent with HyprZero. It is a separate, manifest-only package and uses SDK 1.7 for its icon.
- [TypeScript media example](../examples/media.ts) reads waveforms and beat grids from a host-granted resource. Its [tests](../examples/media_test.ts) check cancellation and release using injected clients. To run them, install Deno and export the matching host SDK into a fresh `sdk/` directory in this checkout. If you have an earlier export, move it aside first.

```sh
(cd ../ferment-hypr && cargo build --locked -p ferment-headless)
../ferment-hypr/target/debug/ferment-headless --sdk sdk
deno test --check examples/media_test.ts
```
