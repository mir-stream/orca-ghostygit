# GhostyGit for Orca

[한국어 설계와 실행 계획](docs/plan.ko.md) · [Architecture](docs/architecture.md) · [Upgrading GhostyGit](docs/upstream.md)

An independent experiment in bringing [GhostyGit](https://github.com/W0lfEnd/GhostyGit) to [Orca Desktop](https://github.com/stablyai/orca). The goal is to share GhostyGit’s Rust implementation of the history graph, commit rows and diffs with its desktop app. Orca owns the workspace and hosts the view.

**Research preview.** The only loadable plugin here is **History Lab**. It displays generated commits and diffs. It has no Git access, worker or native executable. The separate compatibility probe uses a real Git repository created in a temporary directory.

![History Lab running inside an Orca editor, with a synthetic commit graph and a selected change](labs/history/evidence/orca-editor.png)

*History Lab in a seeded desktop profile. The screenshot shows the prototype’s own renderer. The shared GhostyGit row is a separate experiment.*

## Try the interface

Use Node.js 24, Git and rustup. Run from the repository root. The first build downloads locked Rust dependencies and [Geist fonts](https://github.com/vercel/geist-font/tree/d07fbc10040381664adb11ca590ba9402ee1914c) verified by SHA-256.

```sh
rustup toolchain install 1.100.1 --profile minimal --target wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
node labs/history/build.mjs
```

[Build privacy](CONTRIBUTING.md#build-privacy) covers local paths in generated Wasm. Keep build output private while distribution terms are unresolved.

In Orca Desktop with isolated frames (manifest minimum 1.4.248), add **`labs/history/dist/gpui-history-lab`** under **Settings → Plugins → Development folders**. Review the `sandboxed-ui` grant with zero extra capabilities. Development folders reload on edits, so only approve a directory you control. Remove the folder from Settings to unload it.

Open **History Lab** in the right sidebar to avoid creating a file. Try `/` to search, arrow keys to select a commit and Enter for a diff. For a wider editor, create a **GPUI history sample** from the `+` menu in **Floating Workspace**. In a regular workspace that command creates a real `.gpui-log` file. Orca passes opened sample files to the editor. See the [lab guide in Korean](labs/history/README.md) for the sample format, troubleshooting and screenshots.

## Check the reuse boundary

```sh
node labs/compat/check.mjs
```

This separate, opt-in command uses Cargo to build a pinned upstream Git dependency. It runs local build scripts and Git. It needs neither Orca nor a fork. It checks that a graph stays connected across a merge at the page boundary in a 205-commit history. It also checks a rename, a Korean path and a single diff hunk larger than 512 KiB. The [probe guide](labs/compat/README.md) also covers checking an unpublished fork by full commit ID.

| Question | Where to look |
| --- | --- |
| Which parts run today? | [Evidence and limits](docs/evidence.md) · [original measurements](labs/history/evidence/measurements.json) |
| How can one row work in two GPUI versions? | [Repository boundaries](docs/architecture.md#one-row-two-hosts) |
| What changes when upstream releases? | [Patch sequence, checks and rollback](docs/upstream.md) |
| What will ship first? | [Milestones](docs/architecture.md#delivery-order) · [한국어 계획](docs/plan.ko.md) |
| How can I reproduce or review the work? | [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) |

## Project status

This independent project has no affiliation with either upstream. There is no installable release tag, published fork or production worker. The labs have independent Cargo lockfiles so building the UI never fetches GhostyGit. See [source and distribution status](THIRD_PARTY.md) before redistributing anything.
