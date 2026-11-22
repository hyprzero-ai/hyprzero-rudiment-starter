# HyprZero Rudiment Starter

Build your first audio effect for HyprZero. **Starter Gain** is a stereo volume control written in Rust. It has one slider, so you can follow a change from the Inspector all the way to the audio samples.

## Try it in HyprZero

1. [Build the package on macOS](docs/development.md#build-on-macos). In an open project, choose **HyprZero → Rudiments… → Install or update…** and select the generated package folder.
2. Right-click empty space in the Graph, choose **Add Rudiment… → Starter Gain**, and insert it between a stereo source and your audio output. Connect the source to **Audio in** and **Audio out** to the output.
3. Play the source. In the Inspector, move **Gain** from `1` to `0.5` to lower the level by about 6 dB, or to `0` to mute it. Choose **Undo** to restore the previous setting.

## Make it yours

Start with the [audio processor](src/gain.rs) to change the sound or the [package definition](src/package.rs) to change the controls. The [development guide](docs/development.md#adapt-the-effect) shows how to give your effect its own name, test it and package it for HyprZero.
