# Security and trust

## What runs

| Action | Access |
| --- | --- |
| Build the plugin or either lab | Node and [Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html) run with the caller’s OS privileges. Review the pinned source, locks, executable paths and any local fork before building. |
| Enable [GhostyGit](plugin/orca-plugin.json) | `trusted-worker` starts a Node process on the Orca host. `workspace:read` permits project and worktree names, branches, paths, terminal and agent metadata, and workspace change notifications. The worker can start processes and access the filesystem under the user's account. |
| Choose **Open history** | The panel requests a session for the displayed workspace. The worker checks that identity and starts a native reader on the first history page. Local Git reads committed data. The panel displays commit subjects, authors, dates, abbreviated IDs, refs, relative file names and content. |
| Load [History Lab](labs/history/plugin/orca-plugin.json) | A separate `sandboxed-ui` manifest has no worker or extra grants. Its panel uses generated data. Its custom editor receives the contents of opened `.gpui-log` documents. |
| Run [verification](scripts/verify.mjs) | A temporary repository, worker handlers, native reader and Git run outside Orca. A disposable blocked Git fixture exercises cancellation and process termination. The [compatibility probe](labs/compat/README.md) separately builds upstream or a selected candidate. |

Only approve development folders you control. Edits can run without another approval. Use a disposable profile with synthetic data for testing. Removing a development folder in Settings unloads the plugin. Review changes again before loading a different build.

## Read boundary

Only use **trusted repositories**. Read-only describes the operations exposed by the plugin. The operating system does not sandbox a trusted worker. Repository settings, Git metadata and the local Git installation still matter. Review [Git’s security guidance](https://git-scm.com/docs/git#_security).

- The [frame](plugin/frame/bridge.js) cannot supply a filesystem root, executable, Git arguments or a raw commit or file identity. The worker checks the panel caller, generation, session, selected workspace and project. It refuses missing hosts, ambiguous or truncated listings, folder projects, nonlocal hosts and UNC paths. It requests no terminal contents and never asks the user to paste a path.
- The [worker](plugin/worker/reader.mjs) selects a regular helper in the built plugin and uses a fixed list of Git paths. On Unix it tries `/usr/bin/git`, `/opt/homebrew/bin/git` and `/usr/local/bin/git` in order. On Windows it tries `cmd\git.exe` and `bin\git.exe` under `C:\Program Files\Git`. The native reader runs `--version` outside the worktree and selects the first candidate reporting Git 2.45 or newer. An older system Git can coexist with a compatible Homebrew installation. The reader never searches the worktree or invokes a shell to run Git.
- The helper inherits a limited environment. The worker disables optional locks, terminal prompts, lazy object fetching, Git transport protocols, user and system Git config, hooks, replacement objects, filesystem monitors and automatic maintenance. The fork calls Git with literal paths, and its committed file diff disables external diff and text conversion. The plugin never relaxes `safe.directory`. Repository-local configuration and filesystem indirection are still part of the trust boundary. There is no OS-level network block.
- [Native checks](crates/native/src/repository.rs) compare the Git top level, metadata directories, HEAD and named refs before returning results. Paths are checked repeatedly. These checks cannot make separate filesystem operations or workspace notifications atomic. Avoid changing repository ownership or retargeting filesystem links during a session.
- Data messages are bounded. The [history store](https://github.com/mir-stream/GhostyGit/blob/bc9c3a2d63d1e4b7eaed69e7a43aa93ca29f375b/src/temporary.rs) uses temporary storage with OS cleanup. Commit and diff data also live in memory until the session is cleared. Reader stderr is discarded and failures are represented by codes. There are no plugin runtime downloads or analytics.
- **Close** or **Cancel** ends the session. A lost panel expires through the lifecycle request and its renewal deadline. An idle data session expires after five minutes. See [process supervision](docs/architecture.md#process-lifetime) for cancellation and forced termination.

## Reporting

Use a private maintainer contact or GitHub private vulnerability reporting where available. Keep credentials, personal paths, full logs and real repository data out of public issues. Include the revision, OS, Orca version, trust profile and a synthetic reproduction.
