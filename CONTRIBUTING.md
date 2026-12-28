# Working on the plugin

Read the [architecture](docs/architecture.md), [trust boundary](SECURITY.md) and [source status](THIRD_PARTY.md) first. Keep examples and reports synthetic. Discuss substantial contributions before submitting them while licensing remains open.

## Reproduce a change

Use the [pinned Rust toolchain](rust-toolchain.toml), Node.js 24, Git ≥2.45 and [wasm-bindgen CLI 0.2.130](README.md#build-the-plugin). No npm install is needed. The root Cargo workspace selects the native reader and protocol by default. Select the Wasm target explicitly for the panel. Choose checks that cover the change.

```sh
rustup component add rustfmt clippy
cargo fmt --all --check
cargo test --locked -p ghostygit-reader
cargo clippy --locked -p ghostygit-reader --all-targets -- -D warnings
cargo clippy --locked -p ghostygit-panel --target wasm32-unknown-unknown -- -D warnings
node --test plugin/worker/workspace.test.ts plugin/worker/github.test.ts
node scripts/verify.mjs
node scripts/build.mjs
node scripts/verify.mjs --package
```

`verify.mjs` defaults to a debug reader and a temporary worker directory. `--package` selects the release reader and worker from the last build. The driver supplies a synthetic Orca projection and caller. The real Rust session, Git subprocesses, framing and cancellation run in both modes. It compiles a small blocking executable in the temporary directory to verify process-tree cleanup.

The verification driver checks GitHub origin binding locally. It never needs GitHub credentials. Test the optional CLI separately, using a disposable profile and a synthetic repository. A signed-out CLI should leave the file list and local diff usable. Keep live request checks limited to public test data and exclude account details from captures.

For a change to history ordering, pagination or the upstream pin, run `node scripts/verify.mjs --package --large-history`. This adds a temporary 25,210-commit graph. Long subjects force the first page across two replies. The check compares every returned short ID with Git, checks the 25,000-commit cutoff, then reads the first chunk again. The Linux package job runs it in CI.

### Desktop validation

Use [the sample project and development folder instructions](README.md#try-it-in-orca) in a disposable desktop profile. Inspect the exact folder after building. The Orca CLI checks grants and runs the worker’s projection test. `plugin check` does not render the HTML canvas. A useful desktop check includes the following steps.

1. Open a narrow panel around 349 CSS pixels. Verify the project and branch before choosing **Open history**. No reader should be running yet.
2. On the 205-commit fixture, load the next page, go to the end and follow the two edges leaving `변경 6`. Find `변경 205`. Check the files, rename destination, Korean path and the last changed line of `context.txt`.
3. Switch themes, widen the panel beyond 760 px and try split and unified diffs. Go back twice. Selection and history scroll should be preserved.
4. Add a second synthetic project on `main`. Change focus as a read starts. Old rows must disappear and a new project needs its own **Open history**. Test explicit Close and hiding the sidebar separately. Inspect reader processes after the renewal deadline.
5. Add a plain folder alongside two synthetic Git projects. Open the panel from the folder and choose a branch in the repository picker. Verify its diff, switch workspaces and check that the old reader exits. Verify a local-folder installation upgrade separately from development mode.
6. Record the OS, host revision, viewport, fixture and remaining limits. Capture only synthetic data. Keep native window activation and focus tests on an isolated display.

### Standalone controls

```sh
cargo fmt --manifest-path labs/history/Cargo.toml --check
rustfmt --edition 2024 --check scripts/fixtures/*.rs labs/history/probes/graph.rs labs/compat/history.rs labs/compat/row.rs
node labs/history/build.mjs
node labs/compat/check.mjs
```

The [native control](labs/compat/README.md) builds the unmodified upstream library. The [sandbox](labs/history/README.md) keeps its own plugin identity and zero additional grants. Each experiment has an independent Cargo lockfile.

## Build privacy

Keep `dist` untracked. The [builder](scripts/build.mjs) remaps the project root and Cargo registry and Git checkout prefixes using [rustc path remapping](https://doc.rust-lang.org/rustc/remap-source-paths.html). Inspect the final bytes for private paths before sharing a build. These flags do not resolve [distribution rights](THIRD_PARTY.md).

For the original sandbox experiment on POSIX, supply a registry mapping explicitly.

```sh
CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}/registry/src=registry" \
  node labs/history/build.mjs
```

Use `$HOME/.cargo` for the default Cargo home. Preserve any existing build flags.

## Scope a proposal

- A shared renderer change should make sense in a standalone desktop client. Keep the Orca API in this repository.
- For upstream updates include old and new revisions, reviewed patch differences and compatibility results from the [upgrade guide](docs/upstream.md).
- Explain changed behavior, what you ran and what remains unverified. Flag new permissions, native code, downloads or licenses. Include a counterexample for a changed parser, state invariant or trust boundary.
- Keep private paths, actual user history, credentials, copied application sources and generated packages out of the source tree.
