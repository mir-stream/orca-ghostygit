# Security and trust

## What runs today

| Action | What it can do |
| --- | --- |
| Build either lab | Node and [Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html) execute with the caller’s privileges. Review source, dependency changes and any local fork before building. Use a disposable environment for untrusted code. |
| Load History Lab | The [manifest](labs/history/plugin/orca-plugin.json) declares `sandboxed-ui` with no worker or extra capabilities. Orca supplies the contents of opened `.gpui-log` files to the editor. The panel uses a bundled sample. There are no runtime downloads. |
| Run the [compatibility probe](labs/compat/README.md) | It builds GhostyGit as a Git dependency and uses local Git on a temporary fixture. The optional fork mode also builds code from a caller-selected commit. This command operates outside Orca’s sandbox. |

Only approve development directories you control. Edits may take effect without another approval. The demo must keep a separate identity from any future privileged plugin.

## Before enabling live history

The [proposed worker](docs/architecture.md#opening-a-workspace) runs with user privileges. Granting `workspace:read` constrains its access to Orca APIs. It cannot restrict what the process can do at OS level. A read-only UI still invokes programs affected by repository and user configuration. See [Git’s security guidance](https://git-scm.com/docs/git#_security).

- Require an explicit user action on a trusted local worktree. Bind it to the displayed workspace ID. Verify it after worker startup and again before any Git call. Do not run on folder discovery or accept a path from a document or frame. Avoid prompts, remote fetching and arbitrary Git arguments. Reject unresolved host or identity information.
- Use a fixed, verified helper and an explicitly controlled Git executable search path. Check how the [upstream command builder](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/git.rs#L840-L874) finds `git` on each platform. If safe selection requires injection, propose that interface separately. Never search the worktree for an executable. Never weaken `safe.directory`.
- Test linked worktrees, symlink changes, hostile paths and Git configuration in isolated fixtures. Disable external diff tools, text conversion, prompts and lazy object fetching. Reject unsupported Git configurations or versions before enabling a read. Keep native file identities behind opaque handles.
- Validate caller, session, message type and bounds in both directions. Treat all repository text as untrusted display data. Exclude raw paths, commit text, environment variables, diffs, tokens and stderr from diagnostics. Bound child output, memory and disk use. Verify cancellation, worker loss and cleanup on every supported OS.

## Reporting

Use the repository’s private vulnerability reporting channel if enabled, or contact a maintainer privately. Keep real repository data, full logs and credentials out of public issues. Include the revision, operating system, Orca version, trust profile and a synthetic reproduction. Enable private reporting or document an alternative contact before inviting external reports.
