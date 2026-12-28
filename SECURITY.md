# Security and trust

## What runs

| Action | Access |
| --- | --- |
| Build the plugin or either lab | Node and [Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html) run with the caller’s OS privileges. Review the pinned source, locks, executable paths and any local fork before building. |
| Enable [GhostyGit](plugin/orca-plugin.json) | `trusted-worker` starts a Node process on the Orca host. `workspace:read` permits project and worktree names, branches, paths, terminal and agent metadata, and workspace change notifications. The worker can start processes and access the filesystem under the user's account. |
| Open **Choose repository** | The worker filters Orca’s project and workspace metadata. For the current local folder project only, it checks for a direct `.git` entry. The picker shows names, branches and a current-folder label without sending raw workspace paths to the frame. |
| Choose **Open history** or a repository row | The panel requests a session for the displayed worktree. The worker checks that identity and starts a native reader on the first history page. Local Git reads committed data. The panel displays commit subjects, authors, dates, abbreviated IDs, refs, relative file names and content. |
| Choose **Check GitHub**, **Refresh GitHub** or `G` | [GitHub CLI](#github-cli) makes a read-only request for this commit. Selecting a returned PR asks Orca to open its GitHub page. |
| Load [History Lab](labs/history/plugin/orca-plugin.json) | A separate `sandboxed-ui` manifest has no worker or extra grants. Its panel uses generated data. Its custom editor receives the contents of opened `.gpui-log` documents. |
| Run [verification](scripts/verify.mjs) | A temporary repository, worker handlers, native reader and Git run outside Orca. A disposable blocked Git fixture exercises cancellation and process termination. The [compatibility probe](labs/compat/README.md) separately builds upstream or a selected candidate. |

Only approve development folders you control. Edits can run without another approval. Use a disposable profile with synthetic data for testing. Removing a development folder in Settings unloads the plugin. Review changes again before loading a different build.

## Read boundary

Only use **trusted repositories**. Read-only describes the operations exposed by the plugin. The operating system does not sandbox a trusted worker. Repository settings, Git metadata and the local Git installation still matter. Review [Git’s security guidance](https://git-scm.com/docs/git#_security).

- The [frame](plugin/frame/bridge.js) cannot supply a filesystem root, executable, Git arguments or a raw commit or file identity. The worker checks the panel caller, generation, session, selected workspace and project. It rejects missing hosts, ambiguous targets, truncated listings, nonlocal hosts and UNC paths. [Picker handles](docs/architecture.md#choosing-a-different-repository) bind a choice to its panel and original focus. Only the focused local folder project can itself be a target, and only when the folder and project paths agree and the reader verifies the Git root. It requests no terminal contents and never asks the user to paste a path.
- The [worker](plugin/worker/reader.mjs) selects a regular helper in the built plugin and uses a fixed list of Git paths. On Unix it tries `/usr/bin/git`, `/opt/homebrew/bin/git` and `/usr/local/bin/git` in order. On Windows it tries `cmd\git.exe` and `bin\git.exe` under `C:\Program Files\Git`. The native reader runs `--version` outside the worktree and selects the first candidate reporting Git 2.45 or newer. An older system Git can coexist with a compatible Homebrew installation. The reader never searches the worktree or invokes a shell to run Git.
- The helper inherits a limited environment. The worker disables optional locks, terminal prompts, lazy object fetching, Git transport protocols, user and system Git config, hooks, replacement objects, filesystem monitors and automatic maintenance. The fork calls Git with literal paths, and its committed file diff disables external diff and text conversion. The plugin never relaxes `safe.directory`. Repository-local configuration and filesystem indirection are still part of the trust boundary. There is no OS-level network block.
- [Native checks](crates/native/src/repository.rs) compare the Git top level, metadata directories, HEAD and named refs before returning results. Paths are checked repeatedly. These checks cannot make separate filesystem operations or workspace notifications atomic. Avoid changing repository ownership or retargeting filesystem links during a session.
- Data messages are bounded. The [history store](https://github.com/mir-stream/GhostyGit/blob/bc9c3a2d63d1e4b7eaed69e7a43aa93ca29f375b/src/temporary.rs) uses temporary storage with OS cleanup. Commit and diff data also live in memory until the session is cleared. Reader stderr is discarded and failures are represented by codes. The plugin downloads no runtime code or assets and sends no analytics.
- **Close** or **Cancel** ends the session. A lost panel expires through the lifecycle request and its renewal deadline. An idle data session expires after five minutes. See [process supervision](docs/architecture.md#process-lifetime) for cancellation and forced termination.

## GitHub CLI

The panel offers a lookup for SHA-1 commits with a single supported `remote.origin.url` in repository-local Git config. The native reader accepts `https://github.com/owner/repo.git`, `git@github.com:owner/repo.git` and `ssh://git@github.com/owner/repo.git` with an optional `.git` suffix. Addresses with embedded HTTPS credentials, multiple URLs, other hosts, aliases and config includes are outside this feature. Check the displayed destination before requesting a lookup, especially for unpublished commits.

- [The worker](plugin/worker/github.mjs) looks for `/usr/bin/gh`, `/opt/homebrew/bin/gh` and `/usr/local/bin/gh` on Unix, or `C:\Program Files\GitHub CLI\gh.exe` on Windows. It runs the first executable from its installation directory without a shell. Trust the installation and the CLI's default configuration.
- A [`gh api`](https://cli.github.com/manual/gh_api) request to `github.com` sends a fixed GraphQL query and three variables through stdin. These are the owner, repository and full 40-character commit ID. There are no file contents, local paths, commit messages or raw remote URLs in the request. The worker allows eight seconds and 64 KiB of CLI output. Each refresh requires a new user action.
- `gh` handles authentication using its configured account. The plugin neither requests tokens nor forwards `GH_TOKEN`, `GITHUB_TOKEN` or custom `GH_CONFIG_DIR` overrides. It does not run login, change Git credentials or modify remotes. An environment-only login in a terminal can therefore differ from the account available to Orca.
- The panel receives a status code or the account login, check state and up to three PR summaries. The worker discards raw CLI output, including errors. The frame constructs HTTPS links from validated repository names and numeric PR numbers. Opening a PR uses Orca's `shell.openExternal` and your browser's session.

## Reporting

Use a private maintainer contact or GitHub private vulnerability reporting where available. Keep credentials, personal paths, full logs and real repository data out of public issues. Include the revision, OS, Orca version, trust profile and a synthetic reproduction.
