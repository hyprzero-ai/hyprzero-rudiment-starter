# HyprZero Rudiment Starter

Use this repository to create your own Rudiment, an extension you can install in HyprZero. Every Rudiment has a `rudiment.json` manifest that names the package, identifies its publisher and tells HyprZero what it adds.

## Start your own Rudiment

To create a named project with the installed Hypr CLI, run `hypr rudiment new my-effect`. In the app, ask the project agent to create the Rudiment. Both paths start with a stereo input and output. The default processor copies the audio at unity level. Edit [src/processor.rs](src/processor.rs) to change what you hear. [Build the template](docs/development.md#build-the-template)

## Examples

- [Gain](examples/gain/) is an installable stereo effect with a volume control. It shows how a Rust processor, an Inspector parameter and an optional package skill work together.
- [ACP agent](examples/acp-agent/README.md) registers an installed agent CLI with the chat.

## Try it in HyprZero

Open **HyprZero → Rudiments… → Install or update…** and select the folder containing your package’s `rudiment.json`. Once enabled, a graph module appears under **Add Rudiment…** in the Graph, and an agent appears in the **Agent** tile’s picker.

The starter and its examples are available under MIT or Apache-2.0, at your option. [MIT](LICENSE-MIT) · [Apache-2.0](LICENSE-APACHE)
