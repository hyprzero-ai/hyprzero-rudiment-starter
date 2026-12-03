# HyprZero Rudiment Starter

The default Rudiment is a Rust library with one **Run** command in HyprZero. Edit `src/lib.rs` to give it a purpose. The public dependency is `hyprzero-rudiment-sdk`.

**[Use this template](https://github.com/new?template_owner=hyprzero-ai&template_name=hyprzero-rudiment-starter)** copies the repository, including the templates and examples, to your GitHub account. Give your package its own publisher and name in `rudiment.template.json`.

With HyprZero installed, run `hypr rudiment new my-rudiment` or ask the project agent to create it. Hypr fetches this repository and copies the selected template, instructions and Store card into the new project. The examples stay in the Starter and SDK. The project agent creates the sources in `rudiments/my-rudiment/`. HyprZero supplies Git through its command tools and checks the minimum HyprZero version in the manifest.

## Build and try it

Run `hypr rudiment build` in the new directory. The command tests the Rust library and prints the package directory. Choose **HyprZero → Rudiments… → Install or update…**, select that directory and enable the package. Open its command in **Tools → Rudiment Commands**.

For a stereo processor, use `hypr rudiment new my-effect --template audio`. For a manifest-only package, use `--template package`. The examples live in the Starter repository. [Gain example](https://github.com/hyprzero-ai/hyprzero-rudiment-starter/tree/main/examples/gain) · [Agent example](https://github.com/hyprzero-ai/hyprzero-rudiment-starter/tree/main/examples/acp-agent) · [Development guide](docs/development.md)

## Publish in Rudiments Store

1. Set your package ID and version in `rudiment.template.json`. Under `store.contributors`, enter the numeric GitHub account IDs that can publish updates. Run `gh api user --jq .id` to get yours. Set `store.min_hypr` and the supported Rust target triples in `store.targets`.
2. Edit the summary in `store/listing.json`. A cover and screenshots are optional. Commit and push these files together with your source and Cargo.lock.
3. In your GitHub repository, run **Actions → Submit to Rudiments Store** on the branch or tag you want to publish. Open the **Submit to Rudiments Store** link in the run summary and send the filled-in GitHub form. Central replies on the submission with the result. [Store guide](https://github.com/hyprzero-ai/hyprzero-rudiments/blob/main/CONTRIBUTING.md)

The Starter and its examples are available under MIT or Apache-2.0, at your option. [MIT](LICENSE-MIT) · [Apache-2.0](LICENSE-APACHE)
