# Sharing GhostyGit’s history view with Orca

[Overview](../README.md) · [Evidence](evidence.md) · [Upstream changes](upstream.md) · [한국어](plan.ko.md)

The first implementation is one read-only panel for a trusted local Git worktree. The user can follow a merge across pages, choose a commit, see its changed files and compare a file with its first parent. The [manifest](../plugin/orca-plugin.json) uses public Orca plugin APIs. There is no change to Orca itself.

```mermaid
flowchart TB
  subgraph Source["One pinned GhostyGit revision"]
    Core["rustgit_client"]
    Row["Shared GPUI history row"]
  end
  subgraph Plugin["Orca development folder"]
    View["GPUI 0.3 · Wasm"]
    Bridge["Frame script"]
    Worker["Trusted Node worker"]
    Helper["Native Rust reader"]
    View <--> Bridge
    Bridge <-->|"plugin.request"| Worker
    Worker <-->|"framed stdio"| Helper
  end
  Row -.-> View
  Core -.-> View
  Core -.-> Helper
  Bridge -->|"readContext"| Host["Orca host API"]
  Worker -->|"resolve worktree"| Host
  Helper --> Git["Local Git"]
  Worker -->|"Check GitHub"| CLI["GitHub CLI"]
  CLI -->|"Read-only query"| GitHub["github.com"]
```

Dashed arrows are build dependencies. Solid arrows are runtime calls. The two Rust targets share a protocol and have separate address spaces.

## One row, two hosts

[GhostyGit exposes a library](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/Cargo.toml#L41-L47). Its original [commit row](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/ui.rs#L3493-L3594) lived inside the desktop binary. The [fork](https://github.com/mir-stream/GhostyGit/tree/bc9c3a2d63d1e4b7eaed69e7a43aa93ca29f375b/src/ui/history_row) moves that row, graph painting and ref icon into a stateless module. Both hosts compile **the same file**.

| Owner | Responsibility |
| --- | --- |
| Desktop | GPUI 0.2.2 compiles the shared file as an application module. Desktop event handlers, context menu, selection and tooltip construction stay in the application. |
| Fork | A nested manifest makes `ghostygit-history-view` available on GPUI 0.3 without changing the desktop manifest or lockfile. `HistoryRow` borrows strings and a `GraphRow` and accepts colors, column visibility and a tooltip factory. |
| Plugin | GPUI 0.3 renders the returned element and adds keyboard navigation, find, selection, a responsive file list and a diff view. The adapters translate between GhostyGit and [wire types](../crates/protocol/src/lib.rs). |
| Orca | Hosts the isolated frame and the worker. Supplies theme variables, workspace identity and the message bridge. |

Neither GPUI version sends elements across a process boundary. The plugin also avoids the [desktop worker](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/worker.rs#L707-L744), which owns desktop state and monitoring.

At 349 CSS pixels the desktop author and date columns alone would consume 230 pixels. The plugin hides them when fewer than 560 pixels remain after the graph. History can scroll horizontally for dense graphs. At 760 pixels the files view moves beside the graph. A diff switches to split view at 720 pixels, with an option to use unified view. All screens share one [GPUI Web window](https://github.com/zed-industries/gpui/blob/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9/crates/gpui_platform_web/src/platform.rs#L106-L124).

## Source layout

The [workspace manifest](../Cargo.toml) and [lockfile](../Cargo.lock) pin both GhostyGit dependencies to the same revision. The two [labs](../labs) retain separate manifests and lockfiles.

| Path | Owns | Kept outside |
| --- | --- | --- |
| [`crates/view`](../crates/view/src) | GPUI startup, virtual lists, selection, find and response validation | Git invocation and filesystem access |
| [`crates/protocol`](../crates/protocol/src/lib.rs) | Typed data requests, responses, budgets and faults | GPUI, Git types and Orca API |
| [`crates/native`](../crates/native/src) | Git identity, history store, graph state, cancellation and diff parsing | Orca and UI policy |
| [`plugin/frame`](../plugin/frame) | Wasm bootstrap, theme, host calls and invalidation | Native paths and Git arguments |
| [`plugin/worker`](../plugin/worker) | Caller validation, workspace resolution, session lifetime and process supervision | Graph algorithms and rendering |
| [`scripts`](../scripts) | Local assembly, checked fonts, isolated repositories and process tests | Runtime downloads or binary publishing |

## Opening a workspace

1. The frame subscribes to `workspace.changed` and reads `workspace.readContext`. It accepts a path-free `identity:wt2:local:…` ID. A missing ID disables direct opening. The user can still choose a local worktree from the picker. The current branch alone cannot identify a worktree.
2. `history.identify` requests a project label using Orca's workspace and project records. It lets the panel distinguish two projects both named `main` by their branch. The worker opens no files and starts no native reader for this label.
3. **Open history** captures the displayed ID in a fresh generation. The [worker](../plugin/worker/main.mjs) checks the [Orca caller](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/shared/plugins/workers/plugin-panel-bridge-protocol.ts) and matches the ID to the focused worktree before and after resolving it. Orca may change focus during a cold worker start. Checking only the new focus could accidentally read a different project.
4. [Resolution](../plugin/worker/workspace.mjs) checks `workspace.list`, `project.list`, worktree and project kinds, both hosts, absolute paths, the canonical root and its filesystem identity. It requires the [workspace API fields](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/docs/reference/plugin-host-api.md#workspacelist) and refuses incomplete or ambiguous lists. The declared floor is 1.4.259. Rows with missing host information, SSH, UNC and WSL paths, and paired hosts are declined. A folder project can qualify through the picker under the conditions below.
5. The worker issues a short-lived session. The frame checks focus again before requesting page zero. Only then does the worker spawn the reader. It rechecks the worktree around each data request. The reader requires a `.git` directory or gitfile and checks the top level that Git reports. Linked worktrees retain their own identity even when they share a common Git directory.
6. Frame and worker subscribe to workspace changes. Observed ID loss or change clears results and cancels work. A terminal title change does not reset history. The frame checks the ID and branch before showing the response and ignores late generations. Orca [debounces events](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/main/plugins/runtime/plugin-runtime-binding.ts#L239-L268). A quick A → B → A transition might be unobservable. A request initiated for A stays bound to A.

See [Security](../SECURITY.md) for repository trust and executable selection. `workspace:read` limits host API calls. A trusted worker retains the user's OS privileges.

### Choosing a different repository

The focused Orca workspace and the Git worktree being read can differ. The [picker](../crates/view/src/view/repositories.rs) is explicit. It accepts no filesystem paths. The worker reads the two complete host lists, checks both host fields and omits duplicate IDs and indistinguishable name and branch pairs. An older `projectId::path` ID stays in the worker. If the focused local workspace and its project are both folders with the same path, a metadata check for an immediate `.git` file or directory can include that folder. There is no directory walk.

Each displayed option has a random handle. The [worker](../plugin/worker/main.mjs) associates it with the caller, original focus and the chosen row's identity, project, paths, names and branch. It retains at most eight panel lists. Refreshing the picker replaces its handles. Another panel cannot use them. Selection rechecks the focus and the chosen record before opening a session. The regular root and Git checks still run. A focus change invalidates the session even when the selected checkout itself is unchanged.

## Read protocol

The [bridge](../plugin/frame/bridge.js) sends `v: 1`, a random generation and a sequence number. The host adds its caller identity. Each open session has a worker-generated random token bound to the caller and generation. The worker serializes data requests, allowing cancellation and one lifecycle request alongside them. The panel matches reply kind, offsets and handles to its pending Rust request.

| Operation | Additional input | Result |
| --- | --- | --- |
| `history.identify` | Visible focus ID or empty string | Project display name or workspace type |
| `history.repositories` | Visible focus ID or empty string | Local labels, branches and panel-specific selection handles |
| `history.open` | Expected workspace ID or selection handle | Session token. No Git process yet. |
| `history.page` | Session and cursor, starting at zero | Ordered commit summaries, graph edges, branch and continuation |
| `commit.files` | Session, commit index and cursor | File statuses, display names and continuation |
| `commit.github` | Session and selected commit index | Account, combined checks, up to three associated pull requests or a GitHub status code |
| `commit.diff` | Session, commit and file indices, cursor | Aligned lines, numbers, change kinds, continuation, binary and truncation flags |
| `history.watch` | Session | Bounded wait for closure, expiry or renewal |
| `history.cancel` and `history.close` | Session | End the entire session. Safe to repeat. |

The worker alone sends the native bootstrap with version, root and a fixed list of absolute Git paths. The reader checks versions once, selects the first compatible executable and keeps it for the entire session. Stdio messages use a four-byte unsigned big-endian length and UTF-8 JSON. A zero length requests cancellation. User input never becomes a revision expression, a command or a lookup path. The reader indexes only rows it already returned. Details belong to the active commit and file. A lossy display path cannot be used to open a file. A protocol failure closes the session. Refresh opens a fresh one.

### Optional GitHub lookup

When preparing the file list, the [reader](../crates/native/src/history.rs) records a [validated GitHub origin](../crates/native/src/repository.rs) alongside the commit. Only the owner and repository label go to the panel. A missing or unsupported origin leaves the usual file list intact.

**Check GitHub** sends a commit index. The reader requires that index to match the current file list, checks the origin again and returns a private `github_target` message to the worker. The [CLI adapter](../plugin/worker/github.mjs) queries GitHub for that repository and full commit ID. It verifies both against the response before projecting account, checks and PR details. The worker rechecks the workspace, refs, commit and origin after the round trip. Detected drift invalidates the session. Switching workspaces or cancelling aborts the CLI.

The [panel](../crates/view/src/view/github.rs) keeps the result with the current file list. Missing CLI, authentication, timeout, rate limit and unavailable results leave local navigation intact. There is no polling. A click on a PR passes its repository and number to the frame, which builds a GitHub URL and requests a browser handoff. See [GitHub CLI](../SECURITY.md#github-cli) for login and data handling.

### Graph state and retries

The [reader](../crates/native/src/history.rs) calls `prepare_log(Default::default())` once per session and [`Prepared::page`](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/log_filter.rs#L666-L678) in order. It appends each native page once to a single [`history::Store`](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/history.rs#L214-L280). A repeated cursor reads the cached page and cannot advance the lane computation again. Transport may subdivide a native page. An interrupted append discards the store. The public page API omits projected parents, so find works on loaded data and never changes the underlying traversal.

### Detecting repository changes

[Prepared traversal](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/log_filter.rs#L801-L823) freezes tips while decorations can change. [Snapshot](../crates/native/src/repository.rs) compares the root, metadata directories, named refs, symbolic targets, HEAD and the resolved HEAD object around reads. A new branch pointing at an unchanged tip invalidates the snapshot. The check is conservative and cannot provide an atomic snapshot across processes. File edits in the working tree do not change committed history.

### Page size and transport limits

| Boundary | Current limit |
| --- | --- |
| Input / reply body | 64 KiB / 480 KiB. A single JSON string passes through the host's [message budget](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/shared/plugins/frames/plugin-panel-message-budget.ts). Up to 464 KiB is reserved for serialized rows. |
| History | 200 commits per GhostyGit page, 25,000 per session, 128 parents per commit. The reader stops when cumulative page allocation estimates exceed 48 MiB. This is not an OS memory limit. |
| Ref snapshot / files | 2 MiB of ref metadata, 20,000 files per commit, 512 file or diff rows per reply. A row that does not fit yields an explicit size error. |
| Diff | GhostyGit caps the patch at 2 MiB and the parser at 100,000 rows. The panel marks truncation and shortens displayed lines over 8 KiB. |

### File details

[`commit_file_statuses`](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/git.rs#L392-L423) supplies a rename's destination. The old name is unavailable through that API. [`commit_diff`](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/git.rs#L498-L520) queries the destination with full context and first-parent merge handling. Git may present the destination as an addition. The reader parses the patch once with GhostyGit's [`Document`](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/diff.rs#L330-L372). Paging inside a single hunk preserves old and new line numbers. The view reads up to four initial chunks to find the first change. Further reads are explicit.

## Process lifetime

A worker allows four active callers, one reader per session. The unopened session expires after 15 seconds. Data requests have a 20-second worker deadline and 25-second bridge timeout. The five-minute idle timer counts data access only. A worker restart loses all sessions.

An open panel keeps one `history.watch` request pending. Cancellation can signal panel teardown. We also observed a webview disappearing without a timely close signal. The worker answers every five seconds and waits up to five seconds for renewal. Missing renewal expires the session without reading Git. Explicit Close, Cancel or workspace invalidation dispose the session directly. These are timer targets, subject to process scheduling.

### Forced termination

The [worker](../plugin/worker/reader.mjs) sends the zero-length control frame. The [reader](../crates/native/src/runtime.rs) cancels a GhostyGit token from a separate input thread. A blocked child gets a 400 ms grace period before escalation. On Unix the reader starts in a private session, with Git inheriting its process group through the fork's `with_supervised_git` scope. The worker kills remaining group members on reader exit. EOF from a lost supervisor also terminates the reader's private group. On Windows the reader joins a kill-on-close Job Object before launching Git. [The process fixture](../scripts/lifetime.mjs) checks cancellation, abrupt reader loss and worker loss.

## Delivery order

The working slice covers history, files, diffs and optional GitHub checks and pull requests. Remaining release gates include Windows desktop visual parity, platform-specific installed packages, signing, rights and notice review, and upgrade and rollback tests. [Release checklist](upstream.md#release-and-rollback).

Git writes, remote execution, background indexing, mobile and a file-free center tab are separate proposals. The sample file editor remains a [lab](../labs/history/README.md) feature.
