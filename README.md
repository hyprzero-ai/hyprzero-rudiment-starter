# HyprZero Rudiment Starter

[![Submit to Rudiments Store](https://img.shields.io/badge/Submit_to-Rudiments_Store-2ea44f?logo=github)](../../actions/workflows/submit-to-store.yml)

A Rudiment can cut clips on a timeline, draw a control panel in the graph, or process stereo audio. This is where you start building one for HyprZero.

**[Build your first Rudiment](#build-your-first-rudiment)** · [Working examples](#working-examples) · [Rudiments Store](https://github.com/hyprzero-ai/hyprzero-rudiments)

![Exploded view of a single modular control, from its lime knob to its circuit board.](https://raw.githubusercontent.com/hyprzero-ai/hyprzero-rudiment-starter/main/templates/starter-cover.webp)

## Build your first Rudiment

**During the preview**, the templates are built for Rudiments SDK 2.0 and need HyprZero 0.2.0-beta.8 or later. The steps below need a HyprZero build that includes the new Starter workflow: `hypr rudiment new` in 0.2.0-beta.8 still writes its own smaller projects, a stereo processor by default. Until that build is released, [fork the Starter](https://github.com/hyprzero-ai/hyprzero-rudiment-starter/fork) and run `hypr rudiment build` in your copy. The Rust templates take `hyprzero-rudiment-sdk` from crates.io. The `package` template needs only HyprZero. [Development guide](docs/development.md)

Open a terminal in the directory where you keep your projects.

```sh
hypr rudiment new my-rudiment
cd my-rudiment
hypr rudiment build
```

The build prints a package directory. In HyprZero, choose **Rudiments… → Install or update…**, select that directory and enable the package. Open **Tools → Rudiment Commands** and run your new command. It returns `Ready`. Change that response in `src/lib.rs` to make the command your own.

## Choose a starting point

| Template | What you get | First file to edit |
| --- | --- | --- |
| `program` (default) | A Rust command you can run from HyprZero | `src/lib.rs` |
| `audio` | A stereo processor that passes both channels through | `src/processor.rs` |
| `package` | An empty panel and a command that opens it | `rudiment.template.json` |

For example, `hypr rudiment new my-effect --template audio` starts a stereo processor. You can also ask the project agent to create one. It puts the selected template, instructions and Store card in `rudiments/my-effect/`.

For a full copy with all templates and examples, [fork the Starter on GitHub](https://github.com/hyprzero-ai/hyprzero-rudiment-starter/fork). When GitHub shows **Use this template**, that button also creates a copy with a fresh history.

## Working examples

- **[Gain](https://github.com/hyprzero-ai/hyprzero-rudiment-starter/tree/main/examples/gain)** connects a knob to a stereo processor. Turn it from 1 to 0.5 to halve the output amplitude.
- **[ACP agent](https://github.com/hyprzero-ai/hyprzero-rudiment-starter/tree/main/examples/acp-agent)** registers an external agent in HyprZero with a single manifest.
- **[Examples in your Rust SDK](docs/development.md#sdk-examples)** show how to draw buttons and knobs, put text on a picture, and bind controls to other nodes. Cargo can locate the examples for the exact SDK version your project uses.

## Publish to the Store

Set your package ID, version, supported platforms, minimum HyprZero version and contributors in `rudiment.template.json`. Write a summary in `store/listing.json` and add a cover or screenshots if you like. Commit the card and source together, including the lockfile for Rust projects.

In your GitHub repository, press the button above (or open **Actions → Submit to Rudiments Store**), then **Run workflow** — or push a `v*` tag. The workflow opens a submission pull request in the Store automatically, prints the PR link in the run log and summary, and waits for the Store checks to pass or fail. Only people with write access to the repository can run it. [Submission guide](https://github.com/hyprzero-ai/hyprzero-rudiments/blob/main/CONTRIBUTING.md)

The Starter and its examples are dual-licensed. Choose [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
