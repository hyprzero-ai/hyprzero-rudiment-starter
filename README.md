# HyprZero Rudiment Starter

Use this repository to create your own Rudiment, an extension you can install in HyprZero. Every Rudiment has a `rudiment.json` manifest that names the package, identifies its publisher and tells HyprZero what it adds.

## Start your own Rudiment

Copy the example closest to what you want to build. Give your package its own name and replace the example publisher, `org.example`, with your own ID.

- **Add a module to the graph.** Starter Gain shows how to declare a node with ports and connect an Inspector control to a Rust implementation. Use the root project for this example. [Build and adapt a module](docs/development.md)
- **Add an agent to the chat.** The agent example is a complete package in one directory. Copy it and edit the manifest to point to your installed ACP-compatible CLI. It needs no Rust build. [Create an agent package](examples/acp-agent/README.md)

You can also include a skill in your package to teach an agent how to use it. The included skill shows how to change a node parameter through the project SDK and read the value back. [Write a package skill](docs/development.md#optional-agent-skills)

## Try it in HyprZero

Open **HyprZero → Rudiments… → Install or update…** and select the folder containing your package’s `rudiment.json`. Once enabled, a graph module appears under **Add Rudiment…** in the Graph, and an agent appears in the **Agent** tile’s picker.

The starter and its examples are available under MIT or Apache-2.0, at your option. [MIT](LICENSE-MIT) · [Apache-2.0](LICENSE-APACHE)
