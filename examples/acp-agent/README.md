# ACP agent Rudiment

This directory is a complete, independently installable **SDK 1.7** package.
It declares Grok as a concrete example; it contains no native library, credentials
or copy of the CLI. The stereo Gain starter remains a separate DSP example.

`agents[].icon` is optional: `brand-grok` selects HyprZero's publisher-sourced Grok
artwork. Use another pack name or `data:image/png;base64,…` for your own static
PNG (at most 256 × 256 pixels and 32 KiB including the prefix). Colors and alpha
are preserved; URLs, paths, SVG and animated images are unsupported. Without
an icon, or when it cannot be displayed, the chat glyph appears. Names and IDs
never choose a brand implicitly. See the [complete icon contract](https://github.com/lockvoid/ferment-hypr/blob/ux/redesign/docs/rudiments-sdk.md#agent-icons-sdk-17).
Version 0.1.1 adds this field without changing session identities. Use the normal
Install or update flow to refresh an existing package. Omit `icon` and lower the
declared SDK to 1.6 only when intentionally targeting a pre-icon host.

1. Copy this directory. Change `package.publisher`, `package.name`, display names
and the stable `agents[].id` for your own adapter. Keep the package name prefix
`ferment-rudiment-`; use SemVer for published versions.
2. Set `command` to the installed CLI name and `arguments` to its literal ACP
stdio arguments. There is no shell interpolation or manifest-selected executable
path. Optional `user_bin_directories` names bounded relative directories below
the user home, such as `.grok/bin`, for CLIs installed outside the desktop PATH.
Absolute paths, `..`, shell variables and project paths are rejected. `platforms`
declares supported host triples, not proof of testing.
3. If the agent requires explicit cached sign-in, set `authentication` to its
advertised ACP method ID. Omit it for agents that do not require this step.
HyprZero sends `_meta.headless: true`; interactive browser login belongs in the CLI.
4. Install and sign into that CLI yourself. Ensure its command is on HyprZero's
application PATH (or a standard CLI location), then open **HyprZero → Rudiments…**
and choose **Install or update…**. Select this directory and confirm **Install and Enable**
only after reviewing the declaration and trusting the CLI it selects.
5. Choose the agent in the Agent tile. **Check** refreshes command discovery.
The first message starts a chat; installing or checking never sends a model prompt.

Validate using the public SDK, from the sibling Hypr checkout:

```sh
cargo run --locked --offline -p ferment-rudiment-host --example inspect_package -- \
  ../hyprzero-rudiment-starter/examples/acp-agent
```

This reads and validates the package. It does not install, enable, download, sign
in or launch any agent. The starter's packaging test also installs it inertly in
a temporary store.

The host owns package trust, runtime registry, processes, per-chat tool bridges,
permissions, cancellation and the local project chat catalogue. Native session
history stays in the CLI profile. Agent packages receive the common ACP/MCP
contract; they cannot grant themselves HyprZero edit access. Disabling a package
revokes open sessions and prevents further owner commands. Existing chats remain
listed and can be reopened after re-enabling the original profile.

The MVP supports data-only agent packages and separate native DSP packages. Keep
`dsp_abi: 0`, `artifacts: {}` and `modules: []` for an agent package. These are not
a native ABI or a sandbox. A trusted external CLI can use its own account, files
and network under its own permission rules. No updater or arbitrary environment
variables are declared by this schema. Secrets are not stored in the manifest.

The reference arguments disable Grok self-updates and use its existing cached
sign-in. See [official headless/ACP documentation](https://docs.x.ai/build/cli/headless-scripting).
