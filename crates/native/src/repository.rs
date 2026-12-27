use history_protocol::Fault;
use rustgit_client::git::Repository;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const MAX_REFS: usize = 2 * 1024 * 1024;

pub fn check_root(root: &Path) -> Result<(), Fault> {
    let marker = root
        .join(".git")
        .symlink_metadata()
        .map_err(|_| Fault::Changed)?;
    if !marker.is_file() && !marker.is_dir() {
        return Err(Fault::Unsupported);
    }
    Ok(())
}

pub fn select_git(candidates: &[PathBuf]) -> Result<&Path, Fault> {
    if !(1..=3).contains(&candidates.len()) || candidates.iter().any(|p| !p.is_absolute()) {
        return Err(Fault::Invalid);
    }
    let mut failure = Fault::Git;
    for git in candidates {
        match validate_git(git) {
            Ok(()) => return Ok(git),
            Err(Fault::GitVersion) => failure = Fault::GitVersion,
            Err(_) => continue,
        }
    }
    Err(failure)
}

fn validate_git(git: &Path) -> Result<(), Fault> {
    let name = git.file_name().and_then(|s| s.to_str()).ok_or(Fault::Git)?;
    if !matches!(name, "git" | "git.exe") || !git.is_file() {
        return Err(Fault::Git);
    }
    let bytes = query(
        git,
        git.parent().ok_or(Fault::Git)?,
        &["--version"],
        1024,
        false,
    )?;
    let version = std::str::from_utf8(&bytes)
        .ok()
        .and_then(|s| s.strip_prefix("git version "))
        .ok_or(Fault::Git)?;
    let mut parts = version.trim().split('.').map(str::parse::<u32>);
    let (Some(Ok(major)), Some(Ok(minor))) = (parts.next(), parts.next()) else {
        return Err(Fault::Git);
    };
    if (major, minor) < (2, 45) {
        return Err(Fault::GitVersion);
    }
    Ok(())
}

fn query(
    git: &Path,
    root: &Path,
    args: &[&str],
    limit: usize,
    optional: bool,
) -> Result<Vec<u8>, Fault> {
    let mut command = Command::new(git);
    command
        .current_dir(root)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command.spawn().map_err(|_| Fault::Git)?;
    let mut out = Vec::new();
    let read = child
        .stdout
        .take()
        .unwrap()
        .take(limit as u64 + 1)
        .read_to_end(&mut out);
    if read.is_err() || out.len() > limit {
        let _ = child.kill();
        let _ = child.wait();
        return Err(if read.is_ok() {
            Fault::TooLarge
        } else {
            Fault::Git
        });
    }
    let status = child.wait().map_err(|_| Fault::Git)?;
    if !status.success() && !(optional && status.code() == Some(1) && out.is_empty()) {
        return Err(Fault::Git);
    }
    Ok(out)
}

pub fn github_origin(repo: &Repository, git: &Path) -> Option<String> {
    let bytes = query(
        git,
        &repo.root,
        &[
            "config",
            "--local",
            "--no-includes",
            "-z",
            "--get-all",
            "remote.origin.url",
        ],
        1024,
        true,
    )
    .ok()?;
    let value = std::str::from_utf8(&bytes).ok()?.strip_suffix('\0')?;
    github_slug(value).map(str::to_owned)
}

fn github_slug(url: &str) -> Option<&str> {
    let path = [
        "https://github.com/",
        "git@github.com:",
        "ssh://git@github.com/",
    ]
    .into_iter()
    .find_map(|prefix| url.strip_prefix(prefix))?;
    let path = path.strip_suffix('/').unwrap_or(path);
    let slug = path.strip_suffix(".git").unwrap_or(path);
    let (owner, name) = slug.split_once('/')?;
    let basic = |c: u8| c.is_ascii_alphanumeric() || c == b'-';
    ((1..=39).contains(&owner.len())
        && !owner.starts_with('-')
        && !owner.ends_with('-')
        && owner.bytes().all(basic)
        && (1..=100).contains(&name.len())
        && !name.ends_with('.')
        && name.bytes().all(|b| basic(b) || matches!(b, b'.' | b'_')))
    .then_some(slug)
}

#[derive(PartialEq, Eq)]
struct Directory {
    path: PathBuf,
    #[cfg(unix)]
    id: (u64, u64),
}

impl Directory {
    fn read(path: &Path) -> Result<Self, Fault> {
        let path = fs::canonicalize(path).map_err(|_| Fault::Changed)?;
        #[cfg(unix)]
        let id = {
            use std::os::unix::fs::MetadataExt;
            let stat = path.metadata().map_err(|_| Fault::Changed)?;
            (stat.dev(), stat.ino())
        };
        Ok(Self {
            path,
            #[cfg(unix)]
            id,
        })
    }
}

#[derive(PartialEq, Eq)]
pub struct Snapshot {
    root: Directory,
    metadata: Vec<Directory>,
    refs: Vec<u8>,
    head: Vec<u8>,
    target: Vec<u8>,
}

impl Snapshot {
    pub fn capture(repo: &Repository, git: &Path) -> Result<Self, Fault> {
        check_root(&repo.root)?;
        let root = Directory::read(&repo.root)?;
        let metadata = repo
            .metadata_directories()
            .map_err(|_| Fault::Git)?
            .iter()
            .map(|p| Directory::read(p))
            .collect::<Result<Vec<_>, _>>()?;
        if metadata.is_empty() {
            return Err(Fault::Unsupported);
        }
        let read = |args: &[&str], max, optional| query(git, &repo.root, args, max, optional);
        Ok(Self {
            root,
            metadata,
            refs: read(
                &[
                    "for-each-ref",
                    "--format=%(refname)%00%(objectname)%00%(symref)",
                ],
                MAX_REFS,
                false,
            )?,
            head: read(&["symbolic-ref", "-q", "HEAD"], 4096, true)?,
            target: read(&["rev-parse", "--verify", "-q", "HEAD"], 128, true)?,
        })
    }

    pub fn branch(&self) -> String {
        let name = String::from_utf8_lossy(&self.head);
        name.trim_end()
            .strip_prefix("refs/heads/")
            .unwrap_or("")
            .to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::github_slug;

    #[test]
    fn only_unambiguous_github_origins_can_be_sent_to_the_cli() {
        for url in [
            "https://github.com/a-b/re.po_1.git",
            "git@github.com:a-b/re.po_1",
            "ssh://git@github.com/a-b/re.po_1.git/",
        ] {
            assert_eq!(github_slug(url), Some("a-b/re.po_1"));
        }
        for url in [
            "https://token@github.com/a/b",
            "https://github.com.example.org/a/b",
            "https://github.com/a/b/pulls",
            "https://github.com/a/b?x",
            "https://github.com/a/..",
            "https://github.com/a/b\0https://github.com/c/d",
            "git@gitlab.com:a/b.git",
            "file:///a/b",
        ] {
            assert_eq!(github_slug(url), None);
        }
    }
}
