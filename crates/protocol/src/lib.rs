use serde::{Deserialize, Serialize};

pub const VERSION: u8 = 1;
pub const MAX_REQUEST: usize = 64 * 1024;
pub const MAX_REPLY: usize = 480 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub enum Request {
    Page {
        cursor: usize,
    },
    Files {
        commit: usize,
        cursor: usize,
    },
    Github {
        commit: usize,
    },
    Diff {
        commit: usize,
        file: usize,
        cursor: usize,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Fault {
    Changed,
    Git,
    GitVersion,
    Unsupported,
    TooLarge,
    Invalid,
    Expired,
    Cancelled,
    Timeout,
    Unavailable,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Reply {
    History {
        branch: String,
        start: usize,
        rows: Vec<Commit>,
        next: Option<usize>,
        limited: bool,
    },
    Files {
        commit: usize,
        start: usize,
        rows: Vec<File>,
        next: Option<usize>,
        github: Option<String>,
    },
    #[serde(rename = "github_target")]
    GithubTarget {
        commit: usize,
        repository: String,
        oid: String,
    },
    Github {
        commit: usize,
        result: GithubResult,
    },
    Diff {
        commit: usize,
        file: usize,
        start: usize,
        rows: Vec<Change>,
        next: Option<usize>,
        binary: bool,
        truncated: bool,
    },
    Error {
        code: Fault,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum GithubResult {
    Ready {
        login: String,
        checks: Option<CheckState>,
        pulls: Vec<Pull>,
        more: bool,
    },
    Missing,
    SignedOut,
    NotFound,
    Limited,
    Timeout,
    Unavailable,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum CheckState {
    Success,
    Failure,
    Error,
    Pending,
    Expected,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Pull {
    pub repository: String,
    pub number: u32,
    pub title: String,
    pub state: PullState,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum PullState {
    Draft,
    Open,
    Merged,
    Closed,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Commit {
    pub short_id: String,
    pub subject: String,
    pub author: String,
    pub date: String,
    pub decorations: String,
    pub graph: GraphRow,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GraphRow {
    pub lane: usize,
    pub color: i32,
    pub head: bool,
    pub incoming: Vec<Edge>,
    pub arriving: Vec<Edge>,
    pub outgoing: Vec<Edge>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Edge(pub usize, pub usize, pub i32, pub bool);

#[derive(Debug, Serialize, Deserialize)]
pub struct File {
    pub path: String,
    pub status: char,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Context,
    Added,
    Removed,
    Changed,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Line {
    pub number: usize,
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Change {
    pub kind: Kind,
    pub before: Option<Line>,
    pub after: Option<Line>,
}
