# GhostyGit for Orca

[한국어 안내와 설계](docs/plan.ko.md) · [Architecture](docs/architecture.md) · [Verification](docs/evidence.md) · [Upgrading GhostyGit](docs/upstream.md)

Browse a local Git worktree in [Orca Desktop](https://github.com/stablyai/orca). Follow the graph through merges, search loaded commits and inspect the files and first-parent diff for a commit. The panel uses [GhostyGit’s Rust implementation](https://github.com/mir-stream/GhostyGit/tree/bc9c3a2d63d1e4b7eaed69e7a43aa93ca29f375b) and the same [GPUI row](https://github.com/mir-stream/GhostyGit/blob/bc9c3a2d63d1e4b7eaed69e7a43aa93ca29f375b/src/ui/history_row/mod.rs) as the desktop fork.

**Source preview · read-only.** The integrated panel has run inside Orca on macOS arm64 using disposable profiles and synthetic repositories. Build the development folder locally. There are no published binaries or catalog releases. See [what was tested](docs/evidence.md) and [distribution status](THIRD_PARTY.md).

> [!IMPORTANT]
> GhostyGit runs a **trusted Node worker** with your operating-system privileges. Its `workspace:read` grant lets it read project, workspace and terminal metadata. The panel can open the focused worktree or a local repository you select from Orca's catalog. Only use a development folder you control and a worktree you trust. Read [Security](SECURITY.md) before enabling it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screens/history-dark.png">
  <img alt="GhostyGit in Orca showing the merge graph, commit subjects, refs and authors in a synthetic transit project" src="docs/screens/history-light.png">
</picture>

*Orca Desktop with a synthetic Git worktree.* [Changed files](docs/screens/files-dark.png) · [Split diff](docs/screens/diff-dark.png) · [Narrow history](docs/screens/history-349.png) · [Unified diff](docs/screens/diff-349.png)

## Build the plugin

Use Node.js 24, Git 2.45 or newer in a [supported location](SECURITY.md#read-boundary), rustup and a native Rust linker. Run these commands from a checkout of this repository on the machine that runs Orca.

```sh
rustup toolchain install 1.100.1 --profile minimal --target wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
node scripts/build.mjs
node scripts/verify.mjs --package
```

The builder downloads locked Rust dependencies and [pinned Geist fonts](scripts/fonts.mjs), verifies the font hashes and assembles `dist/ghostygit` for the current OS and architecture. It needs no npm packages, sibling checkout or changes to Orca. Verification uses temporary repositories, real Git, the worker handlers and the packaged native reader. It also tests forced exits with a disposable process tree.

## Try it in Orca

1. Run `node scripts/sample.mjs` to create a disposable 205-commit Git repository. Add the printed directory as a project in a separate Orca Desktop development profile.
2. Inspect the **built** folder. The manifest requires Orca ≥1.4.259 and the workspace APIs described in the [architecture](docs/architecture.md#opening-a-workspace). On Linux the CLI may be named `orca-ide`.

   ```sh
   orca plugin validate ./dist/ghostygit --json
   orca plugin inspect ./dist/ghostygit --json
   orca plugin test ./dist/ghostygit --json
   orca plugin check ./dist/ghostygit --json
   ```

3. To install a fixed copy, run `orca plugin install ./dist/ghostygit --json` and review the approval prompt before following the CLI instructions. For development, add `dist/ghostygit` under **Settings → Plugins → … → Development folders**. Review `local.ghostygit`, the worker, `workspace:read`, the **GhostyGit** panel and the `workspace.changed` event. Development folders can reload code on edits.
4. Select the worktree, open **GhostyGit** in the right sidebar and check the project and branch. Choose **Open history** to start Git. On the sample, load the second page and go to the end to see the merge across the page boundary.
5. **Close** ends the read session. Remove the development folder from Settings to unload it, or uninstall the fixed copy from Plugins. The sample directory can be deleted after removing the sample project.

| Action | Control |
| --- | --- |
| Pick a local repository from the landing screen | **Choose repository** or `R`, type to filter, Enter to open |
| Navigate loaded rows | Arrow keys, Page Up / Page Down, Home / End |
| Find a subject, author, short ID or ref | `/` or **Find**, Enter for the next match, Esc to finish |
| Inspect a commit, then a file | Click a row or press Enter. Esc goes back. |
| Read another page | **Load more** or `M` |
| Compare changes | Unified view in a narrow sidebar. At 720 px and wider, switch between split and unified views. |
| Reload a changed history | **Refresh** creates a new snapshot and resets selection. **Cancel** ends a pending session. |

## Choose a repository

From a folder workspace, click **Choose repository** or press `R` in the panel. Search by project, worktree or branch. Click a row or use the arrow keys and Enter to open its history. The active Orca workspace stays in place. Switching workspaces or choosing **Close** ends the session.

[Folder workspace](docs/screens/folder.png) · [Repository picker](docs/screens/repositories.png)

The list uses Orca's registered local Git worktrees. If the active local folder project has its own `.git` marker, it can appear as **Current folder**. If a repository is missing, add its root as a Git project in Orca and click **Refresh** in the list. Open an identically named checkout directly in Orca if its label and branch would be ambiguous.

Git reads are limited to explicitly selected local worktrees. SSH workspaces, WSL paths, paired hosts and mobile are outside this preview. There are no write commands or background repository scans. Large previews can be truncated, and a renamed file is identified by its destination. [Limits and failure modes](docs/architecture.md#read-protocol) are documented.

## Check a commit on GitHub

GitHub is optional. Install [GitHub CLI](https://cli.github.com/) in a [supported location](SECURITY.md#github-cli) and check `gh auth status --hostname github.com` in a terminal. If you need to sign in, run `gh auth login --hostname github.com`. The panel uses the CLI's active account.

1. Open a local worktree with a single GitHub.com `origin` and choose a commit. The generated sample has no remote, so it has no GitHub button.
2. Check the displayed owner and repository, then choose **Check GitHub** or press `G`. This sends the repository name and full commit ID to GitHub. The panel shows the signed-in account, combined checks and up to three recently updated pull requests.
3. Choose a pull request to open it in the browser. **Refresh GitHub** requests a new snapshot. Browsing commits alone never runs `gh`.

[Wide panel](docs/screens/github.png) · [Narrow panel](docs/screens/github-349.png) · [Data and authentication](SECURITY.md#github-cli). The screenshots use synthetic responses.

## How reuse works

- [`crates/native`](crates/native/src/history.rs) uses GhostyGit's repository, prepared log, history store, graph and diff parser. It owns the cache, raw object IDs and paths.
- [`crates/view`](crates/view/src/view.rs) runs GPUI 0.3 in Wasm. It binds GhostyGit's extracted row to Orca's themes, keyboard navigation, search and file view.
- [`plugin/worker`](plugin/worker/main.mjs) binds each session to the caller and active workspace, supervises the reader and rejects stale replies. [`crates/protocol`](crates/protocol/src/lib.rs) defines the typed data shared by Rust targets.

Both Rust dependencies use one [pinned fork revision](Cargo.toml). The fork keeps [upstream](https://github.com/W0lfEnd/GhostyGit) on `main` and four small, reviewable changes on [`embed/history-v1`](https://github.com/mir-stream/GhostyGit/tree/embed/history-v1). The [upgrade procedure](docs/upstream.md) explains how to replay or drop each patch.

## Experiments

[History Lab](labs/history/README.md) is a separate `sandboxed-ui` demo with generated data and no Git or worker access. Build it with `node labs/history/build.mjs`. The [compatibility probe](labs/compat/README.md) exercises the original upstream directly using `node labs/compat/check.mjs`. Each lab has its own lockfile.

Independent project. See [Contributing](CONTRIBUTING.md), [Security](SECURITY.md) and [Third-party materials](THIRD_PARTY.md).
