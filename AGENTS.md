# Working on a HyprZero Rudiment

This is an independently built example, not part of the Hypr Cargo workspace.
Before changing code, read `README.md` and the complete native contract in the SDK crate’s `src/abi/mod.rs`. Other links are task-specific references.
The root template passes stereo samples through in `src/processor.rs`. Its module declares zero parameters and no custom presentation. The installable Gain example lives in `examples/gain/`.
The Gain DSP/UI contract is manifest format 1, minimum SDK 1.2, native DSP ABI 6.
The Gain example includes optional skills and therefore requires SDK 1.11.
An absent/empty skills collection preserves SDK 1.2. Native ABI stays 6.
The separate `examples/acp-agent` template uses SDK 1.7 and no native DSP ABI. Do not guess
compatibility from the Cargo package version.

- `examples/gain/src/gain.rs`: safe, allocation-free stereo processor and event validation.
- `src/native.rs`: the only unsafe code; C ABI pointer/lifetime boundary.
- `rudiment.template.json`: data-only package, module and UI declaration.
- `examples/gain/src/bin/package.rs`: explicit local packaging; never install or enable here.
- `examples/gain/skills/<name>/SKILL.md`: optional agent workflows; text resources are embedded
  in the manifest at packaging time by the public `ferment-skill-files` loader.
- `host-tests/tests/native.rs`: real separately built library and installer lifecycle.
- `examples/acp-agent/` and `examples/media.ts`: optional control-plane/media examples.

Use `hyprzero-rudiments-sdk` in the extension and the installed Hypr CLI for packaging. The host-tests crate may link the private host fixture. Never import app
internals, own another audio device, duplicate the media/analysis engine, or put
UI/JSON/files/network/locks/allocations in process or input-history retirement.
Instance calls are exclusive; entry/describe/create may run concurrently. Never
unwind across C. Keep unsafe operations small and document their prerequisites.

Skills explain existing public SDK operations; they do not create tools or grant
permissions. Keep examples aligned with the registered command/query schemas.
Use the shared loader and manifest validation, not another SKILL.md parser.

Authored parameters, source bindings and routes belong to Hypr's shared owner,
Undo and Loro. Playing, positions and preparation are transient. Packaging and
low-level SDK install are data-only. The desktop human Install and enable action
approves the exact build and remembers Enable/Disable in the host's local profile;
Open may restore that existing choice, never derive permission from a project
or resume playback. Trust is an explicit host decision, not a manifest flag.
This native ABI is not a sandbox. Do not add a self-updater or automatic installation.

Keep stable IDs and declaration order. Changing native/state contracts needs an
explicit version change; do not silently migrate another package's state. Native
and data-only descriptors must match; test this before handing off a package.

Follow the build in `README.md` and the package checks in `docs/development.md`
after a complete change. Do not run long stress/platform qualification per edit. Use one Cargo
job, non-incremental builds, and the shared target directory to limit disk use.
Never clean a whole target, user library, project or installed package store.
Record actual checks and remaining limits; unit tests do not prove audible
quality, live UI, crash isolation or another platform's support.
