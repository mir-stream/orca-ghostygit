use crate::{Palette, graph, view::Find};
use gpui::{FocusHandle, ScrollStrategy, UniformListScrollHandle};
use history_protocol::{Change, Fault, File, GithubResult, Kind, MAX_REPLY, Reply, Request};
use js_sys::Function;
use rustgit_client::graph::GraphRow;
use serde::Deserialize;
use wasm_bindgen::JsValue;

#[derive(Default, Deserialize)]
pub struct Target {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub supported: bool,
    pub checking: bool,
    pub reason: String,
}

#[derive(Default, PartialEq, Clone, Copy)]
pub enum Screen {
    #[default]
    Closed,
    Repositories,
    Log,
    Files,
    Diff,
}

#[derive(Clone, Deserialize)]
pub struct Repository {
    pub id: String,
    pub folder: bool,
    pub name: String,
    pub branch: String,
}

#[derive(Default, Deserialize)]
pub struct Picker {
    pub rows: Vec<Repository>,
    pub ambiguous: bool,
    #[serde(skip)]
    pub visible: Vec<usize>,
    #[serde(skip)]
    pub selected: usize,
    #[serde(skip)]
    pub scroll: UniformListScrollHandle,
}

pub struct Item {
    pub short_id: String,
    pub subject: String,
    pub author: String,
    pub date: String,
    pub decorations: String,
    pub graph: GraphRow,
}

#[derive(Default)]
pub struct Log {
    pub rows: Vec<Item>,
    pub branch: String,
    pub lanes: usize,
    pub next: Option<usize>,
    pub limited: bool,
    pub selected: usize,
    pub scroll: UniformListScrollHandle,
}

#[derive(Default)]
pub struct Files {
    pub rows: Vec<File>,
    pub repository: Option<String>,
    pub github: Option<GithubResult>,
    pub next: Option<usize>,
    pub selected: usize,
    pub scroll: UniformListScrollHandle,
}

#[derive(Default)]
pub struct Diff {
    pub rows: Vec<Change>,
    pub unified: Vec<(usize, Kind)>,
    pub next: Option<usize>,
    pub binary: bool,
    pub truncated: bool,
    pub longest: usize,
    pub force_unified: bool,
    found_change: bool,
    chunks: usize,
    pub scroll: UniformListScrollHandle,
}

pub struct History {
    pub colors: Palette,
    pub focus: FocusHandle,
    pub target: Option<Target>,
    pub picker: Option<Picker>,
    pub picked: Option<Repository>,
    pub screen: Screen,
    pub log: Log,
    pub files: Files,
    pub diff: Diff,
    pub find: Option<Find>,
    pub error: Option<Fault>,
    pub pending: Option<Request>,
    send: Function,
}

impl History {
    pub fn new(colors: Palette, focus: FocusHandle, send: Function) -> Self {
        Self {
            colors,
            focus,
            send,
            target: None,
            picker: None,
            picked: None,
            screen: Screen::Closed,
            log: Log::default(),
            files: Files::default(),
            diff: Diff::default(),
            find: None,
            error: None,
            pending: None,
        }
    }

    fn reset(&mut self, error: Option<Fault>) {
        self.pending = None;
        self.error = error;
        self.picker = None;
        self.picked = None;
        self.screen = Screen::Closed;
        self.find = None;
        self.log = Log::default();
        self.files = Files::default();
        self.diff = Diff::default();
    }

    pub fn receive(&mut self, event: &str, data: JsValue) {
        match event {
            "theme" => {
                if let Ok(colors) = serde_wasm_bindgen::from_value(data) {
                    self.colors = colors;
                }
            }
            "workspace" => {
                let target = serde_wasm_bindgen::from_value::<Target>(data).ok();
                if self
                    .target
                    .as_ref()
                    .zip(target.as_ref())
                    .is_none_or(|(old, new)| {
                        old.id != new.id
                            || old.branch != new.branch
                            || (old.id.is_empty() && old.name != new.name)
                    })
                {
                    self.reset(None);
                }
                self.target = target;
            }
            "repositories" if self.screen == Screen::Repositories => {
                if let Ok(mut picker) = serde_wasm_bindgen::from_value::<Picker>(data) {
                    picker.visible = (0..picker.rows.len()).collect();
                    if !picker.rows.is_empty() {
                        self.find = Some(Find::default());
                    }
                    self.picker = Some(picker);
                } else {
                    self.reset(Some(Fault::Invalid));
                }
            }
            "reply" => {
                let reply = data
                    .as_string()
                    .filter(|s| s.len() <= MAX_REPLY)
                    .and_then(|s| serde_json::from_str::<Reply>(&s).ok());
                if let Err(code) = self.accept(reply) {
                    self.close();
                    self.error = Some(code);
                }
            }
            "fault" => self.reset(Some(
                serde_wasm_bindgen::from_value(data).unwrap_or(Fault::Unavailable),
            )),
            _ => {}
        }
    }

    fn dispatch(&mut self, message: String) {
        if self
            .send
            .call1(&JsValue::NULL, &JsValue::from_str(&message))
            .is_err()
        {
            self.reset(Some(Fault::Unavailable));
        }
    }

    pub fn repositories(&mut self) {
        self.reset(None);
        self.screen = Screen::Repositories;
        self.dispatch(serde_json::json!({"op":"repositories"}).to_string());
    }

    pub fn open(&mut self) {
        let picked = if self.screen == Screen::Repositories {
            let Some(picker) = self.picker.as_ref() else {
                return;
            };
            let Some(&row) = picker.visible.get(picker.selected) else {
                return;
            };
            Some(picker.rows[row].clone())
        } else {
            self.picked.clone()
        };
        let Some(id) = picked
            .as_ref()
            .map(|row| &row.id)
            .or_else(|| self.target.as_ref().filter(|t| t.supported).map(|t| &t.id))
        else {
            return;
        };
        let message = serde_json::json!({"op":"open", "workspace":id}).to_string();
        self.reset(None);
        self.picked = picked;
        self.pending = Some(Request::Page { cursor: 0 });
        self.dispatch(message);
    }

    pub fn close(&mut self) {
        let op = if self.pending.is_some() {
            "cancel"
        } else {
            "close"
        };
        self.reset(None);
        self.dispatch(serde_json::json!({"op":op}).to_string());
    }

    fn request(&mut self, request: Request) {
        let Ok(message) = serde_json::to_string(&request) else {
            self.close();
            self.error = Some(Fault::Invalid);
            return;
        };
        self.pending = Some(request);
        self.dispatch(message);
    }

    pub fn show_files(&mut self, commit: usize) {
        if self.pending.is_some() || commit >= self.log.rows.len() {
            return;
        }
        self.find = None;
        self.log.selected = commit;
        self.log
            .scroll
            .scroll_to_item(commit, ScrollStrategy::Nearest);
        self.files = Files::default();
        self.screen = Screen::Files;
        self.request(Request::Files { commit, cursor: 0 });
    }

    pub fn check_github(&mut self) {
        if self.screen == Screen::Files && self.files.repository.is_some() && self.pending.is_none()
        {
            self.files.github = None;
            self.request(Request::Github {
                commit: self.log.selected,
            });
        }
    }

    pub fn open_pull(&mut self, index: usize) {
        if let Some(GithubResult::Ready { pulls, .. }) = &self.files.github
            && let Some(pull) = pulls.get(index)
        {
            self.dispatch(
                serde_json::json!({
                    "op": "pull", "repository": pull.repository, "number": pull.number
                })
                .to_string(),
            );
        }
    }

    pub fn show_diff(&mut self, file: usize) {
        if self.pending.is_some() || file >= self.files.rows.len() {
            return;
        }
        self.files.selected = file;
        self.files
            .scroll
            .scroll_to_item(file, ScrollStrategy::Nearest);
        self.diff = Diff::default();
        self.screen = Screen::Diff;
        self.request(Request::Diff {
            commit: self.log.selected,
            file,
            cursor: 0,
        });
    }

    pub fn back(&mut self) {
        if self.pending.is_some() {
            self.close();
            return;
        }
        match self.screen {
            Screen::Diff => {
                self.diff = Diff::default();
                self.screen = Screen::Files;
            }
            Screen::Files => {
                self.files = Files::default();
                self.screen = Screen::Log;
            }
            Screen::Log | Screen::Closed | Screen::Repositories => self.close(),
        }
    }

    pub fn next(&self) -> Option<Request> {
        let commit = self.log.selected;
        match self.screen {
            Screen::Log => self.log.next.map(|cursor| Request::Page { cursor }),
            Screen::Files => self
                .files
                .next
                .map(|cursor| Request::Files { commit, cursor }),
            Screen::Diff => self.diff.next.map(|cursor| Request::Diff {
                commit,
                file: self.files.selected,
                cursor,
            }),
            Screen::Closed | Screen::Repositories => None,
        }
    }

    pub fn more(&mut self) {
        if self.pending.is_none()
            && let Some(request) = self.next()
        {
            self.request(request);
        }
    }

    fn accept(&mut self, reply: Option<Reply>) -> Result<(), Fault> {
        let request = self.pending.take().ok_or(Fault::Invalid)?;
        match reply.ok_or(Fault::Invalid)? {
            Reply::History {
                branch,
                start,
                rows,
                next,
                limited,
            } => {
                if request != (Request::Page { cursor: start }) {
                    return Err(Fault::Invalid);
                }
                validate(self.log.rows.len(), start, rows.len(), next)?;
                self.screen = Screen::Log;
                self.log.branch = branch;
                self.log.next = next;
                self.log.limited = limited;
                self.log.rows.reserve(rows.len());
                for item in rows {
                    let graph = graph::decode(item.graph);
                    let largest = graph
                        .incoming
                        .iter()
                        .chain(&graph.arriving)
                        .chain(&graph.outgoing)
                        .fold(graph.lane, |n, e| n.max(e.from).max(e.to));
                    self.log.lanes = self.log.lanes.max(largest + 1);
                    self.log.rows.push(Item {
                        short_id: item.short_id,
                        subject: item.subject,
                        author: item.author,
                        date: item.date,
                        decorations: item.decorations,
                        graph,
                    });
                }
            }
            Reply::Github { commit, result } => {
                if request != (Request::Github { commit }) || commit != self.log.selected {
                    return Err(Fault::Invalid);
                }
                self.files.github = Some(result);
            }
            Reply::GithubTarget { .. } => return Err(Fault::Invalid),
            Reply::Files {
                commit,
                start,
                rows,
                next,
                github,
            } => {
                if request
                    != (Request::Files {
                        commit,
                        cursor: start,
                    })
                {
                    return Err(Fault::Invalid);
                }
                validate(self.files.rows.len(), start, rows.len(), next)?;
                if start == 0 {
                    self.files.repository = github;
                }
                self.files.next = next;
                self.files.rows.extend(rows);
            }
            Reply::Diff {
                commit,
                file,
                start,
                rows,
                next,
                binary,
                truncated,
            } => {
                if request
                    != (Request::Diff {
                        commit,
                        file,
                        cursor: start,
                    })
                {
                    return Err(Fault::Invalid);
                }
                validate(self.diff.rows.len(), start, rows.len(), next)?;
                self.diff.next = next;
                self.diff.binary = binary;
                self.diff.truncated = truncated;
                self.diff.chunks += 1;
                for row in rows {
                    let index = self.diff.rows.len();
                    for line in row.before.iter().chain(&row.after) {
                        let tabs = line.text.bytes().filter(|ch| *ch == b'\t').count();
                        self.diff.longest = self.diff.longest.max(line.text.len() + 3 * tabs);
                    }
                    if !self.diff.found_change && row.kind != Kind::Context {
                        self.diff.found_change = true;
                        self.diff
                            .scroll
                            .scroll_to_item(index, ScrollStrategy::Center);
                    }
                    if row.kind == Kind::Changed {
                        self.diff.unified.push((index, Kind::Removed));
                        self.diff.unified.push((index, Kind::Added));
                    } else {
                        self.diff.unified.push((index, row.kind));
                    }
                    self.diff.rows.push(row);
                }
                // Skip long leading context, but keep the initial read bounded.
                if !self.diff.found_change && self.diff.chunks < 4 && next.is_some() {
                    self.more();
                }
            }
            Reply::Error { code } => return Err(code),
        }
        Ok(())
    }
}

fn validate(loaded: usize, start: usize, count: usize, next: Option<usize>) -> Result<(), Fault> {
    if start != loaded
        || next.is_some_and(|end| count == 0 || start.checked_add(count) != Some(end))
    {
        return Err(Fault::Invalid);
    }
    Ok(())
}
