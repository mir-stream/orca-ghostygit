use crate::repository::{Snapshot, check_root, github_origin};
use history_protocol::{
    Change, Commit, Edge, Fault, File, GraphRow, Kind, Line, MAX_REPLY, Reply, Request,
};
use rustgit_client::{
    diff::{Document, RowKind, SourceLine},
    git::{CommitFile, LOG_PAGE_SIZE, Repository},
    graph,
    history::Store,
    log_filter::Prepared,
};
use serde::Serialize;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

const MAX_COMMITS: usize = 25_000;
const MAX_CACHE: usize = 48 * 1024 * 1024;
const MAX_FILES: usize = 20_000;
const ROW_BUDGET: usize = MAX_REPLY - 16 * 1024;
const DETAIL_ROWS: usize = 512;
type Result<T> = std::result::Result<T, Fault>;

pub struct History {
    repo: Repository,
    git: PathBuf,
    snapshot: Snapshot,
    prepared: Prepared,
    store: Store,
    bytes: usize,
    pages: Cursors,
    files: Option<FileList>,
}

struct FileList {
    commit: usize,
    id: String,
    github: Option<String>,
    files: Vec<CommitFile>,
    pages: Cursors,
    diff: Option<Preview>,
}

struct Preview {
    file: usize,
    document: Document,
    pages: Cursors,
}

#[derive(Default)]
struct Cursors {
    issued: BTreeSet<usize>,
    visible: usize,
}

impl Cursors {
    fn check(&self, start: usize) -> Result<()> {
        if start == 0 || self.issued.contains(&start) {
            Ok(())
        } else {
            Err(Fault::Invalid)
        }
    }

    fn finish(&mut self, end: usize, more: bool) -> Option<usize> {
        self.visible = self.visible.max(end);
        if more {
            self.issued.insert(end);
        }
        more.then_some(end)
    }
}

impl History {
    pub fn open(root: &Path, git: &Path) -> Result<Self> {
        check_root(root)?;
        let repo = Repository::open(root).map_err(|_| Fault::Git)?;
        if repo.root.canonicalize().map_err(|_| Fault::Git)?
            != root.canonicalize().map_err(|_| Fault::Changed)?
        {
            return Err(Fault::Changed);
        }
        let snapshot = Snapshot::capture(&repo, git)?;
        let prepared = repo
            .prepare_log(Default::default())
            .map_err(|_| Fault::Git)?;
        Ok(Self {
            repo,
            git: git.to_owned(),
            snapshot,
            prepared,
            store: Store::new().map_err(|_| Fault::Unavailable)?,
            bytes: 0,
            pages: Cursors::default(),
            files: None,
        })
    }

    fn verify(&self) -> Result<()> {
        if Snapshot::capture(&self.repo, &self.git)? != self.snapshot {
            return Err(Fault::Changed);
        }
        Ok(())
    }

    pub fn read(&mut self, request: Request) -> Result<Reply> {
        self.verify()?;
        let response = match request {
            Request::Page { cursor } => self.page(cursor)?,
            Request::Files { commit, cursor } => self.files(commit, cursor)?,
            Request::Github { commit } => self.github_target(commit)?,
            Request::Diff {
                commit,
                file,
                cursor,
            } => self.diff(commit, file, cursor)?,
        };
        self.verify()?;
        Ok(response)
    }

    fn page(&mut self, start: usize) -> Result<Reply> {
        self.pages.check(start)?;
        let offset = start / LOG_PAGE_SIZE * LOG_PAGE_SIZE;
        let page = if offset < self.store.loaded || (offset == 0 && self.bytes != 0) {
            self.store.read(offset).map_err(|_| Fault::Git)?
        } else {
            let (commits, more) = self
                .prepared
                .page(&self.repo, offset)
                .map_err(|_| Fault::Git)?;
            if commits.iter().any(|c| c.parents.len() > 128) {
                return Err(Fault::TooLarge);
            }
            let page = self.store.append(commits, more).map_err(|_| Fault::Git)?;
            self.bytes += page.allocated_bytes();
            if self.bytes > MAX_CACHE {
                return Err(Fault::TooLarge);
            }
            page
        };
        let rows = bounded(
            page.commits
                .iter()
                .zip(&page.graph)
                .skip(start - offset)
                .map(|(c, graph)| Commit {
                    short_id: c.id.chars().take(12).collect(),
                    subject: display(&c.subject),
                    author: display(&c.author),
                    date: c.date.clone(),
                    decorations: display(&c.decorations),
                    graph: encode(graph),
                }),
        )?;
        let end = start + rows.len();
        let more = end < self.store.loaded || self.store.has_more;
        let limited = end >= MAX_COMMITS && more;
        let next = self.pages.finish(end, more && !limited);
        Ok(Reply::History {
            branch: display(&self.snapshot.branch()),
            start,
            rows,
            next,
            limited,
        })
    }

    fn files(&mut self, commit: usize, start: usize) -> Result<Reply> {
        if commit >= self.pages.visible {
            return Err(Fault::Invalid);
        }
        if self.files.as_ref().is_none_or(|f| f.commit != commit) {
            if start != 0 {
                return Err(Fault::Invalid);
            }
            let offset = commit / LOG_PAGE_SIZE * LOG_PAGE_SIZE;
            let page = self.store.read(offset).map_err(|_| Fault::Git)?;
            let id = page.commits[commit - offset].id.clone();
            let files = self
                .repo
                .commit_file_statuses(&id)
                .map_err(|_| Fault::Git)?;
            if files.len() > MAX_FILES {
                return Err(Fault::TooLarge);
            }
            let github = if id.len() == 40 {
                github_origin(&self.repo, &self.git)
            } else {
                None
            };
            self.files = Some(FileList {
                commit,
                id,
                github,
                files,
                pages: Cursors::default(),
                diff: None,
            });
        }
        let list = self.files.as_mut().unwrap();
        list.pages.check(start)?;
        let rows = bounded(list.files[start..].iter().take(DETAIL_ROWS).map(|f| File {
            path: display(&f.path.to_string_lossy()),
            status: char::from(f.status),
        }))?;
        let end = start + rows.len();
        let next = list.pages.finish(end, end < list.files.len());
        Ok(Reply::Files {
            commit,
            github: list.github.clone(),
            start,
            rows,
            next,
        })
    }

    fn github_target(&self, commit: usize) -> Result<Reply> {
        let list = self
            .files
            .as_ref()
            .filter(|f| f.commit == commit)
            .ok_or(Fault::Invalid)?;
        let repository = list.github.as_ref().ok_or(Fault::Unsupported)?;
        if github_origin(&self.repo, &self.git).as_ref() != Some(repository) {
            return Err(Fault::Changed);
        }
        Ok(Reply::GithubTarget {
            commit,
            repository: repository.clone(),
            oid: list.id.clone(),
        })
    }

    fn diff(&mut self, commit: usize, file: usize, start: usize) -> Result<Reply> {
        let list = self
            .files
            .as_mut()
            .filter(|f| f.commit == commit && file < f.pages.visible)
            .ok_or(Fault::Invalid)?;
        if list.diff.as_ref().is_none_or(|d| d.file != file) {
            if start != 0 {
                return Err(Fault::Invalid);
            }
            let patch = self
                .repo
                .commit_diff(&list.id, &list.files[file].path)
                .map_err(|_| Fault::Git)?;
            list.diff = Some(Preview {
                file,
                document: Document::parse(patch.text, patch.truncated),
                pages: Cursors::default(),
            });
        }
        let preview = list.diff.as_mut().unwrap();
        preview.pages.check(start)?;
        let doc = &preview.document;
        let line = |source: SourceLine| Line {
            number: source.number(),
            text: doc.line(&source).to_owned(),
        };
        let rows = bounded((start..doc.row_count()).take(DETAIL_ROWS).map(|i| {
            let row = doc.row(i);
            let kind = match row.kind {
                RowKind::Context => Kind::Context,
                RowKind::Added => Kind::Added,
                RowKind::Removed => Kind::Removed,
                RowKind::Changed => Kind::Changed,
            };
            Change {
                kind,
                before: row.before.map(line),
                after: row.after.map(line),
            }
        }))?;
        let end = start + rows.len();
        let next = preview.pages.finish(end, end < doc.row_count());
        Ok(Reply::Diff {
            commit,
            file,
            start,
            rows,
            next,
            binary: doc.binary,
            truncated: doc.truncated,
        })
    }
}

fn display(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
                '�'
            } else {
                c
            }
        })
        .collect()
}

fn encode(row: &graph::GraphRow) -> GraphRow {
    let edges = |edges: &[graph::Edge]| {
        edges
            .iter()
            .map(|e| Edge(e.from, e.to, e.color, e.dotted))
            .collect()
    };
    GraphRow {
        lane: row.lane,
        color: row.color,
        head: row.head,
        incoming: edges(&row.incoming),
        arriving: edges(&row.arriving),
        outgoing: edges(&row.outgoing),
    }
}

fn bounded<T: Serialize>(rows: impl Iterator<Item = T>) -> Result<Vec<T>> {
    let mut out = Vec::new();
    let mut size = 0;
    for row in rows {
        size += serde_json::to_vec(&row).map_err(|_| Fault::Invalid)?.len() + 1;
        if size > ROW_BUDGET {
            if out.is_empty() {
                return Err(Fault::TooLarge);
            }
            break;
        }
        out.push(row);
    }
    Ok(out)
}
