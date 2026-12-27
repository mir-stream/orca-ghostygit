# Sharing GhostyGit’s history view with Orca

[Overview](../README.md) · [Evidence](evidence.md) · [Upstream changes](upstream.md) · [한국어](plan.ko.md)

**Design proposal, 2026-12-27.** Start with one read-only history panel for a local Git worktree. A user opens the panel, scrolls across a merge, selects a commit, and inspects a changed file. The user can switch workspaces at any point. The panel must only render results for the worktree the user chose.

Today the UI lab, native probe and fork experiment run separately. The following diagram describes the proposed product.

```mermaid
flowchart TB
  subgraph Source["One GhostyGit revision"]
    Core["rustgit_client"]
    Row["Shared history row"]
  end
  subgraph Plugin["Orca plugin"]
    View["GPUI 0.3 · Wasm"]
    Bridge["Frame script"]
    Worker["Trusted Node worker"]
    Helper["Native Rust helper"]
    View <--> Bridge
    Bridge <-->|"plugin.request"| Worker
    Worker <-->|"bounded stdio"| Helper
  end
  Row -.-> View
  Core -.-> View
  Core -.-> Helper
  Bridge -->|"readContext"| Host["Orca host API"]
  Worker -->|"resolve worktree"| Host
  Helper --> Git["Local Git"]
```

Dashed arrows mean build dependencies. Solid arrows mean runtime calls. Each process owns its own memory. Rust types shared at build time do not cross the process boundary automatically.

## One row, two hosts

[GhostyGit exposes a library](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/Cargo.toml#L41-L47). Its [history row](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/ui.rs#L3493-L3594) lives in the desktop binary. Our local fork moves the presentation of a loaded row and its graph painters together. Both hosts compile **the same file**.

| Owner | Responsibility |
| --- | --- |
| GhostyGit desktop | GPUI 0.2.2 consumes `src/ui/history_row/mod.rs` as a Rust module. Its existing client still owns loading, focus, selection, the context menu and tooltip construction. |
| Minimal fork | A nested Cargo manifest exposes that file as `ghostygit-history-view` on GPUI 0.3. `HistoryRow` borrows display strings and a `GraphRow`. The caller supplies colors, column visibility and tooltip construction. The component returns a GPUI element for the caller to bind. |
| Plugin | GPUI 0.3 renders that element in one web window. The surrounding list, selection state, narrow layout, keyboard routing, theme tokens and in-window overlays belong here. The [external caller](../labs/compat/row.rs) shows the contract. |
| Orca | Provides panel hosting, workspace context and the worker bridge through public APIs. No Orca source changes are required for the lab. |

The two GPUI versions never exchange a `Div` or a context. Keep version-specific calls such as window creation and focus in the host. Keep the [desktop worker](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/worker.rs#L707-L744) out of the plugin. Opening a project through that path also touches desktop state and file monitoring.

The host chooses which columns fit. At 349 CSS pixels the desktop author and date columns consume 230 pixels before refs and graph lanes. The compact option preserves room for the subject. For unusually wide graphs, bound or horizontally scroll the graph region and retain access to full labels in the detail view. Keyboard movement, long refs, dense graphs, contrast and actual IME behavior are release checks.

## Target source layout

The [labs](../labs/history/README.md) remain standalone. Add production directories with their first working use. Keep a single Cargo workspace and lockfile for the production crates.

| Planned path in the plugin repository | Owns | Must stay outside |
| --- | --- | --- |
| `crates/view` | GPUI Web startup, virtual list, shared row adapter, selection and response validation | Processes, Git paths, filesystem |
| `crates/protocol` | Versioned, bounded requests and replies, application errors and fixtures | GPUI, Git types, Orca API |
| `crates/native` | Repository identity check, reads, graph state, cancellation and diff projection | Orca lifecycle and UI |
| `plugin/frame` | Wasm bootstrap, theme and key routing, bridge calls | Git arguments, arbitrary I/O |
| `plugin/worker` | Caller validation, workspace resolution, helper supervision and message limits | Graph computation, UI policy |
| `packaging` | Manifest, fonts, notices, signed binaries and per-target size reports | Build-on-install or runtime downloads |

Only the native and view adapters depend on GhostyGit. A change to `GraphRow` should break these adapters at compile time, with no change to the wire format until intentionally versioned. A multi-window desktop flow needs its own interaction design. [GPUI Web](https://github.com/zed-industries/gpui/blob/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9/crates/gpui_platform_web/src/platform.rs#L106-L124) supports one top-level window per instance. Start single-threaded with default features disabled. The [lab](../labs/history/RESEARCH.md) observed no shared array buffer.

## Opening a workspace

1. The frame subscribes to `workspace.changed` and displays the worktree from `workspace.readContext`. Capture its path-free `identity:…` ID when the user chooses **Open history**. Disable the action if Orca [omits the ID](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/main/plugins/workers/host-api/plugin-workspace-projection.ts#L101-L113). Never infer a workspace from its name or branch. Bind a session to the allowed panel contribution and Orca’s [caller identity](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/shared/plugins/workers/plugin-panel-bridge-protocol.ts#L21-L34). The request contains no root, executable, revision expression or Git options.
2. On `history.open` the worker compares that expected ID against `workspace.readContext`, then matches it exactly in `workspace.list`. A cold [worker start](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/main/plugins/panels/plugin-panel-bridge.ts#L153-L174) can span a focus change. Reading the new focus twice would miss the original choice. Require an unambiguous Git worktree, a local host and a matching local Git project from `project.list`. Read the focused ID again after resolution. Require the [host API 1.7 fields](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/docs/reference/plugin-host-api.md#workspacelist) and feature-detect them. The lab’s minimum version covers its own sandbox only. The proposed worker needs at least Orca 1.4.259 on this baseline.
3. Refuse missing or ambiguous IDs, incomplete listings, null or unknown hosts, folders, SSH, WSL, UNC paths and paired runtimes. Never pass a remote path to local Git. Only enable a platform once native local paths can be identified reliably. Display a short reason and allow retry. Browser and mobile clients are outside the first release.
4. Open only prepares a short-lived session for the verified identity and canonical root. It runs no Git. The frame confirms its pending generation and current ID again before sending the first `history.page`. Revalidate the caller, session, identity, project, local host and root immediately before starting any Git operation and before returning data. Compare Git’s top level with that root. Distinguish linked worktrees sharing a common Git directory.
5. The worker and frame both subscribe to changes. On observed identity loss or change, invalidate pending opens, clear displayed data and cancel old work. A terminal rename alone must not reset history. Recheck the expected ID on receipt and discard late results. Orca [debounces updates](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/main/plugins/runtime/plugin-runtime-binding.ts#L239-L268), so neither observation is an atomic guarantee about instantaneous desktop focus. Label the worktree throughout. A quick A → B → A change may be invisible. The original request always remains bound to A.

See the [security boundaries](../SECURITY.md) for trusted repositories, process execution and path handling. `workspace:read` limits Orca API calls. A trusted Node worker still runs with the desktop user’s OS privileges.

## Read protocol

Proposed v1 uses JSON with strict fields. One panel has one active generation. A new open or refresh supersedes the old generation, including pending opens. The worker issues an opaque session token. Require caller, session, generation and request ID to match. The frame discards late replies even after cancellation. A changed selection also supersedes a pending detail request.

| Operation | Input in addition to the envelope | Result |
| --- | --- | --- |
| `history.open` | Expected path-free workspace ID and new generation | Expiring session, worktree display label and first cursor. No Git calls. |
| `history.page` | Cursor issued by this session | Ordered commit summaries, precomputed graph edges, continuation or end |
| `commit.files` | Commit handle from a returned row and an optional cursor | File handles, statuses and display names, with bounded continuation |
| `commit.diff` | File handle bound to the selected commit and optional cursor | Logical diff rows and continuation, or an explicit binary, truncated or unsupported state |
| `history.cancel` and `history.close` | Target request or current session | Idempotent cancellation or close, scoped to that caller |

The worker alone passes a verified root to the helper. Keep native paths, raw Git IDs used for lookup and file identities there. Render short IDs as text. A display path can be lossy and never becomes an input path. Reject unknown handles and cross-session replay. On wrong protocol versions or expired sessions, clear state and offer to reopen.

### Graph state and retries

A resident Rust helper keeps a single [`history::Store`](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/history.rs#L214-L280) per open history. Serialize appends. For unfiltered date order call [`prepare_log(Default::default())`](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/log_filter.rs#L263-L265) once per generation and use [`Prepared::page`](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/log_filter.rs#L666-L678) in order. This follows the [desktop query](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/worker.rs#L1705-L1718) while the default filter has no projected parents.

Cache each native page once, then slice the cached page for transport. A retry reads the same slice. An append error, cancellation during append or unconfirmed write invalidates the session because graph state can advance before a failed write. Never append that page again to an uncertain store. Set explicit session, cache and idle limits before real repository access. Start with sequential history and previously loaded pages. The public method drops projected parents. Hold filtering, alternate ordering and arbitrary jumps until the required projection or a valid replay point is exposed.

### Detecting repository changes

Frozen tips constrain traversal. [The prepared query reads decorations live](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/log_filter.rs#L801-L823). [The tip list](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/git.rs#L298-L324) drops names and duplicate IDs. The native adapter must separately compare a bounded list of ref names, targets and symbolic links plus symbolic or detached HEAD and its resolved ID around preparation and page reads. Use fixed Git operations under the same cancellation and execution policy. Reject a truncated comparison. Include a rename with unchanged tips in the checks. Invalidate on a mismatch, missing object or changed repository identity. A refresh creates a new graph. This provides change detection, with no atomic snapshot guarantee across Git processes.

### Page size and transport limits

GhostyGit pages contain up to 200 commits. Orca’s [bridge](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/docs/reference/plugin-authoring.md#panels-workers-and-data) limits requests to 64 KiB and replies to 1 MiB, 10,000 objects and 100 levels. Target small control requests and a maximum 512 KiB UTF-8 JSON text reply across the bridge, including the application envelope. Sending one bounded string keeps the host’s [structured clone accounting](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/shared/plugins/frames/plugin-panel-message-budget.ts) predictable. Enforce row, edge, string and depth limits during decoding too. Validate the host path with actual payloads. Never retry an oversized item forever. Split at logical rows and return a terminal size error for a single row that cannot fit.

### File details

[`commit_file_statuses`](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/git.rs#L392-L423) returns a rename's status and destination. Do not invent the old path. [`commit_diff`](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/git.rs#L498-L520) requests full context. One small change can produce a single hunk larger than the reply budget. Parse once on the native side and page [`Document` rows](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/diff.rs#L330-L372) even inside a hunk. Bind the cursor to the session, commit, file and next logical row. Include change kind, text and both optional line numbers. Preserve the 2 MiB Git cap and the parser's separate row-limit truncation. Keep retries at the same cursor deterministic.

## Process lifetime

Use a fixed helper path and bounded, length-prefixed stdio frames. Validate the length before allocating. Serialize one data request at a time while allowing cancellation on the control path. A dedicated reader handles cancellation, deadline and pipe EOF. It cancels a cloned token while the execution thread calls `token.run` in GhostyGit’s thread-local [cancellation scope](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/cancellation.rs). Check cancellation before and after graph computation. Expire idle sessions and exit on pipe closure. A worker restart loses all sessions.

### Forced termination

[Upstream Git process handling](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/git.rs#L923-L950) gives Git its own Unix process group and uses a Windows job object. Killing the helper alone can leave descendants alive. Prove process-tree cleanup per OS, including abrupt helper death. If the command group cannot be tracked safely, hold live access on that target and discuss a generic process-lifecycle hook upstream. A hidden panel can leave requests running, as the [earlier measurements](evidence.md) show.

## Delivery order

| Stage | What must be demonstrated before moving on |
| --- | --- |
| 0 · Feasibility | Standalone sandbox demo, real native fixture, one shared row and an upgrade rehearsal. [Recorded results](evidence.md). |
| 1 · Shared view | Render the fork row in an isolated Orca panel using synthetic data. Verify selection, focus, themes, narrow widths and Windows desktop parity. Keep the demo separate. |
| 2 · Read-only history | First replay the 205-commit fixture through the actual worker, protocol and helper. Exercise cold-start A → B, A → B → A, close during startup, chunk retries, timeout during Git, interruption during graph append, worker loss and forced helper shutdown. Then enable an explicitly selected trusted local worktree. |
| 3 · Details | Compare file lists and first-parent diffs with GhostyGit. Reassemble the [large single-hunk fixture](../labs/compat/history.rs) without gaps or duplicated rows. Cover binary files, renames, UTF-8 and platform-specific paths. Test Git feature compatibility. |
| 4 · Release | Clear rights, verify target-specific artifacts and fallback behavior, rehearse a clean install, upgrade and rollback. [Release checks](upstream.md#release-and-rollback). |

Defer Git writes, automatic background scanning and remote execution. A full-width, file-free tab is a possible Orca contribution once the panel proves its value. The sample editor creates a document and stays a lab feature.
