# Working on the prototype

Read the [architecture](docs/architecture.md) and [source status](THIRD_PARTY.md) first. Keep public examples and bug reports synthetic. With licensing still open, discuss substantive contributions before sending code.

## Reproduce a change

Use the [pinned Rust toolchain](rust-toolchain.toml), Node.js 24, a recent Git, and the wasm-bindgen CLI specified in the [build instructions](README.md#try-the-interface). No npm install is needed. Run the checks relevant to your changes from the repository root.

```sh
rustup component add rustfmt
cargo fmt --manifest-path labs/history/Cargo.toml --check
rustfmt --edition 2024 --check labs/history/probes/graph.rs labs/compat/history.rs labs/compat/row.rs
node labs/history/build.mjs
node labs/compat/check.mjs
```

The [native probe](labs/compat/README.md) builds an upstream Git dependency. The demo build is independent of that probe. Each lab has its own Cargo workspace. Keep artifacts, temporary profiles and fork worktrees out of the source tree.

If you have Orca Desktop, use its CLI to inspect your own build. On Linux use the Orca Desktop CLI name `orca-ide` where `orca` is the screen reader.

```sh
orca plugin validate ./labs/history/dist/gpui-history-lab --json
orca plugin inspect ./labs/history/dist/gpui-history-lab --json
orca plugin check ./labs/history/dist/gpui-history-lab --json
```

Check the grant before loading a development folder. The demo must have no worker or additional capabilities. Validate visual changes in a disposable profile with sample data. Inspect both themes, a 349 px panel and a wide editor. Exercise a merge, search, Korean input, a malformed sample and recovery. Record the host version, viewport, GPU backend and unverified platforms. See [security guidance](SECURITY.md).

## Build privacy

A local release build can embed absolute Cargo registry paths in diagnostics, including the account name. Keep `dist` untracked. On a clean POSIX build environment, this command uses [Cargo flags](https://doc.rust-lang.org/cargo/reference/environment-variables.html) to [remap the registry path](https://doc.rust-lang.org/rustc/remap-source-paths.html) to `registry` for one build.

```sh
CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}/registry/src=registry" \
  node labs/history/build.mjs
```

If you already set Rust flags, add the prefix mapping to your existing build configuration. Check the final bytes for paths, including any Git checkouts, before sharing an artifact. This only remaps the registry path. It does not clear [distribution rights](THIRD_PARTY.md).

## Scope a proposal

- A change to the shared renderer should work in a standalone desktop client. Keep the Orca API in this repository.
- For upstream updates include the old and new revisions, reviewed patch differences and compatibility results from the [upgrade guide](docs/upstream.md).
- Explain which behavior changed, what you ran, and what remains unverified. Flag new permissions, native code, downloads or asset licenses. Include a counterexample for a changed parser, state invariant or trust boundary.
- Do not include private paths, real Git history, credentials, copied application sources or generated plugin packages.
