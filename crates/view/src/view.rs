mod detail;
mod find;
mod github;
mod repositories;
pub(crate) use find::Find;

use crate::{History, Palette, state::Screen};
use ghostygit_history_view::{HistoryRow, ROW_HEIGHT, RowColors};
use gpui::{
    AnyView, App, Div, FontWeight, KeyDownEvent, ListHorizontalSizingBehavior, Rgba,
    ScrollStrategy, SharedString, Stateful, Window, div, prelude::*, px, uniform_list,
};
use history_protocol::Fault;
use std::ops::Range;

const MONO: &str = "Geist Mono";

fn line() -> Div {
    div().flex().items_center().flex_shrink_0()
}

fn label() -> Div {
    div().truncate().min_w(px(0.)).text_size(px(12.))
}

fn button(name: &'static str, p: Palette) -> Stateful<Div> {
    div()
        .id(name)
        .flex_shrink_0()
        .text_size(px(12.))
        .rounded_md()
        .px_2()
        .py_1()
        .cursor_pointer()
        .hover(move |s| s.bg(p.active).text_color(p.active_fg))
        .child(name)
}

struct Hint(SharedString, Palette);
impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(320.))
            .px_2()
            .py_1()
            .rounded_md()
            .border_1()
            .text_size(px(12.))
            .bg(self.1.bg)
            .border_color(self.1.border)
            .text_color(self.1.fg)
            .child(self.0.clone())
    }
}

impl History {
    fn select(&mut self, row: usize, cx: &mut Context<Self>) {
        let (selected, count, scroll) = match self.screen {
            Screen::Repositories => {
                let Some(picker) = self.picker.as_mut().filter(|p| !p.visible.is_empty()) else {
                    return;
                };
                (&mut picker.selected, picker.visible.len(), &picker.scroll)
            }
            Screen::Log => (
                &mut self.log.selected,
                self.log.rows.len(),
                &self.log.scroll,
            ),
            Screen::Files => (
                &mut self.files.selected,
                self.files.rows.len(),
                &self.files.scroll,
            ),
            _ => return,
        };
        *selected = row.min(count.saturating_sub(1));
        scroll.scroll_to_item(*selected, ScrollStrategy::Nearest);
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.find.is_some() {
            self.find_key(event, window, cx);
            return;
        }
        if event.keystroke.modifiers.modified() {
            return;
        }
        let step =
            ((f32::from(window.viewport_size().height) - 100.) / ROW_HEIGHT).max(1.) as usize;
        let row = if self.screen == Screen::Files {
            self.files.selected
        } else {
            self.log.selected
        };
        let key = event.keystroke.key.as_str();
        match key {
            "escape" => self.back(),
            _ if self.pending.is_some() => return,
            "/" if self.screen == Screen::Log => self.find = Some(Find::default()),
            "enter" => match self.screen {
                Screen::Closed if !self.target.as_ref().is_some_and(|t| t.supported) => {
                    self.repositories()
                }
                Screen::Closed | Screen::Repositories => self.open(),
                Screen::Log => self.show_files(row),
                Screen::Files => self.show_diff(row),
                Screen::Diff => self.more(),
            },
            "g" if !event.is_held
                && self.screen == Screen::Files
                && self.files.repository.is_some() =>
            {
                self.check_github()
            }
            "r" if self.screen == Screen::Closed => self.repositories(),
            "m" => self.more(),
            _ if self.screen == Screen::Diff => {
                if !self.scroll_diff(key, window) {
                    return;
                }
            }
            "up" => self.select(row.saturating_sub(1), cx),
            "down" => self.select(row + 1, cx),
            "pageup" => self.select(row.saturating_sub(step), cx),
            "pagedown" => self.select(row + step, cx),
            "home" => self.select(0, cx),
            "end" => self.select(usize::MAX, cx),
            _ => return,
        }
        cx.notify();
        window.prevent_default();
        cx.stop_propagation();
    }

    fn landing(&self, cx: &mut Context<Self>) -> Div {
        let p = self.colors;
        let target = self.target.as_ref();
        let name = self
            .picked
            .as_ref()
            .map(|row| row.name.as_str())
            .or_else(|| target.map(|t| t.name.as_str()))
            .filter(|s| !s.is_empty());
        let branch = self
            .picked
            .as_ref()
            .map(|row| row.branch.as_str())
            .or_else(|| target.map(|t| t.branch.as_str()))
            .unwrap_or_default();
        let can_open = self.picked.is_some() || target.is_some_and(|t| t.supported);
        let loading = self.pending.is_some();
        let message = match self.error {
            Some(Fault::Changed) => {
                "The workspace or Git references changed. Choose a repository or reopen history."
            }
            Some(Fault::Git) => "Could not read this repository. Check Git and the local worktree.",
            Some(Fault::GitVersion) => "This panel requires Git 2.45 or later.",
            Some(Fault::Unsupported) => "Orca could not verify a local Git worktree.",
            Some(Fault::TooLarge) => {
                "This result exceeds the preview limit. Use a local Git client to inspect it."
            }
            Some(Fault::Expired) => "The session expired. Open history again to continue.",
            Some(Fault::Timeout) => {
                "The reader timed out. Try again when the repository is available."
            }
            Some(Fault::Invalid) => {
                "The reader returned an unexpected result. Check the plugin version."
            }
            Some(Fault::Unavailable) => {
                "The reader is unavailable. Check the plugin build and permissions."
            }
            Some(Fault::Cancelled) => "The request was cancelled.",
            None if loading => "Reading local history…",
            None if target.is_none_or(|t| t.checking) => "Checking the active workspace…",
            None if !can_open => match target.map(|t| t.reason.as_str()) {
                Some("folder") => {
                    "This is a folder workspace. Choose a local Git repository to view its commits."
                }
                Some("remote") => {
                    "This workspace is on another host. Choose a local checkout to browse its history."
                }
                Some("empty") => {
                    "Choose a local Git repository to browse its commits and file changes."
                }
                _ => {
                    "Orca could not identify a local Git worktree here. Choose a repository to continue."
                }
            },
            None => {
                "Browse commits and file changes with local Git. Only open repositories you trust."
            }
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .p_4()
            .child(
                div()
                    .w_full()
                    .max_w(px(340.))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(14.))
                            .truncate()
                            .child(name.unwrap_or("Git history").to_owned()),
                    )
                    .when(
                        can_open && !branch.is_empty() && name != Some(branch),
                        |s| {
                            s.child(
                                label()
                                    .font_family(MONO)
                                    .text_color(p.muted)
                                    .child(branch.to_owned()),
                            )
                        },
                    )
                    .child(
                        div()
                            .text_color(p.muted)
                            .line_height(px(20.))
                            .child(message),
                    )
                    .when(can_open, |s| {
                        s.child(
                            line()
                                .pt_2()
                                .child(
                                    div()
                                        .id("open-or-cancel")
                                        .cursor_pointer()
                                        .rounded_md()
                                        .text_size(px(12.))
                                        .bg(p.primary)
                                        .text_color(p.on_primary)
                                        .px_3()
                                        .py_2()
                                        .hover(|s| s.opacity(0.9))
                                        .child(if loading { "Cancel" } else { "Open history" })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if loading {
                                                this.close()
                                            } else {
                                                this.open()
                                            }
                                            cx.notify();
                                        })),
                                )
                                .when(!loading, |row| {
                                    row.gap_1().child(self.choose_button(false, cx))
                                }),
                        )
                    })
                    .when(!can_open && target.is_some_and(|t| !t.checking), |s| {
                        s.child(line().pt_2().child(self.choose_button(true, cx)))
                    }),
            )
    }

    fn toolbar(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let p = self.colors;
        let bar = line()
            .h(px(44.))
            .px_2()
            .gap_1()
            .border_b_1()
            .border_color(p.border);
        if let Some(field) = &self.find {
            return self.find_bar(field, bar, cx);
        }
        let log = self.screen == Screen::Log;
        let back = if self.screen == Screen::Diff {
            "← Files"
        } else {
            "← History"
        };
        let target = self
            .picked
            .as_ref()
            .map(|row| row.name.clone())
            .or_else(|| self.target.as_ref().map(|t| t.name.clone()))
            .unwrap_or_default();
        let branch = if self.log.branch.is_empty() {
            "Detached HEAD"
        } else {
            &self.log.branch
        };
        let title = match self.screen {
            Screen::Diff => self.files.rows[self.files.selected].path.clone(),
            Screen::Files if width >= 480. => format!(
                "{target}   /   {}",
                self.log.rows[self.log.selected].short_id
            ),
            Screen::Files => self.log.rows[self.log.selected].short_id.clone(),
            _ if target.is_empty() || target == branch => branch.to_string(),
            _ if width < 365. => target,
            _ => format!("{target}   /   {branch}"),
        };
        bar.when(!log, |s| {
            s.child(button(back, p).on_click(cx.listener(|this, _, _, cx| {
                this.back();
                cx.notify();
            })))
        })
        .child(
            label()
                .pl_1()
                .flex_1()
                .font_weight(FontWeight::SEMIBOLD)
                .when(!log, |s| s.font_family(MONO).text_ellipsis_start())
                .child(title),
        )
        .when(log && self.pending.is_none(), |s| {
            s.child(button("Find", p).on_click(cx.listener(|this, _, _, cx| {
                this.find = Some(Find::default());
                cx.notify()
            })))
            .child(button("Refresh", p).on_click(cx.listener(|this, _, _, cx| {
                this.open();
                cx.notify()
            })))
        })
        .child(
            button(
                if self.pending.is_some() {
                    "Cancel"
                } else {
                    "Close"
                },
                p,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.close();
                cx.notify()
            })),
        )
    }

    fn list(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let p = self.colors;
        let packed = |c: Rgba| u32::from(p.bg.blend(c)) >> 8;
        let colors = RowColors {
            panel: packed(p.bg),
            selected: packed(p.active),
            hover: packed(p.subtle),
            muted: packed(p.muted),
            detached: packed(p.primary),
        };
        let graph_width = self.log.lanes.max(1) as f32 * 19. + 9.;
        let author = width - graph_width >= 560.;
        let count = self.log.rows.len();
        let min_width = (width - 8.).max(graph_width + 216.);
        let header = line()
            .h(px(28.))
            .px_3()
            .text_color(p.muted)
            .child(label().flex_1().child("Commit"))
            .when(author, |s| {
                s.child(label().w(px(98.)).child("Author"))
                    .child(label().w(px(132.)).pl_2().child("Date"))
            });
        let mut body = div()
            .min_w(px(0.))
            .h_full()
            .flex_1()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(header);
        if count == 0 {
            return body.child(
                div()
                    .px_3()
                    .py_2()
                    .text_color(p.muted)
                    .child("No commits yet."),
            );
        }
        let list = uniform_list(
            "commits",
            count,
            cx.processor(move |this, range: Range<usize>, _, cx| {
                range
                    .map(|i| {
                        let item = &this.log.rows[i];
                        HistoryRow {
                            subject: &item.subject,
                            author: &item.author,
                            date: &item.date,
                            decorations: &item.decorations,
                            current_branch: &this.log.branch,
                            graph: &item.graph,
                            graph_lanes: this.log.lanes,
                            selected: this.log.selected == i,
                            show_author_and_date: author,
                        }
                        .render(i, colors, move |text, app: &mut App| -> AnyView {
                            app.new(|_| Hint(text, p)).into()
                        })
                        .min_w(px(min_width))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.show_files(i);
                            cx.notify()
                        }))
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        .track_scroll(&self.log.scroll)
        .flex_1()
        .min_h(px(0.))
        .w_full();
        body = body.px_1().child(list);
        body
    }

    fn status(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let p = self.colors;
        let (size, unit, suffix) = match self.screen {
            Screen::Log => (
                self.log.rows.len(),
                "commit",
                if self.log.limited {
                    "  ·  Limit reached"
                } else {
                    ""
                },
            ),
            Screen::Files => (self.files.rows.len(), "file", "  ·  First parent"),
            _ => (
                self.diff.rows.len(),
                "row",
                if self.diff.truncated {
                    "  ·  Truncated"
                } else {
                    ""
                },
            ),
        };
        let message = if self.pending.is_some() {
            "Loading…".to_string()
        } else {
            format!("{size} {unit}{}{suffix}", if size == 1 { "" } else { "s" })
        };
        let hint = match self.screen {
            Screen::Log if self.find.is_some() => "Enter  Next match     Esc  Done",
            Screen::Log => "↑ ↓  Select     Enter  Files     /  Find",
            Screen::Files if self.files.repository.is_some() => {
                "Enter  Diff     G  GitHub     Esc  Back"
            }
            Screen::Files => "Enter  Diff     Esc  Back",
            _ => "Esc  Back",
        };
        let hash = self
            .log
            .rows
            .get(self.log.selected)
            .map(|i| i.short_id.clone());
        line()
            .h(px(36.))
            .gap_2()
            .px_3()
            .border_t_1()
            .border_color(p.border)
            .child(label().text_color(p.muted).child(message))
            .when(width > 590., |s| {
                s.child(label().text_color(p.muted).child(hint))
            })
            .child(div().flex_1())
            .when(width > 320. && self.screen == Screen::Log, |s| {
                s.child(label().font_family(MONO).text_color(p.muted).children(hash))
            })
            .when(self.next().is_some() && self.pending.is_none(), |s| {
                s.child(button("Load more", p).bg(p.subtle).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.find = None;
                        this.more();
                        cx.notify()
                    },
                )))
            })
    }
}

impl Render for History {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = f32::from(window.viewport_size().width);
        let p = self.colors;
        let root = div()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.bg)
            .text_color(p.fg)
            .font_family("Geist")
            .text_size(px(13.))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key));
        if self.screen == Screen::Repositories {
            return root.child(self.repository_picker(cx));
        }
        if self.screen == Screen::Closed {
            return root.child(self.landing(cx));
        }
        let mut body = div().flex_1().min_h(px(0.)).flex().overflow_hidden();
        body = match self.screen {
            Screen::Log => body.child(self.list(width, cx)),
            Screen::Files if width >= 760. => {
                let side = (width * 0.36).clamp(316., 440.);
                body.child(self.list(width - side, cx)).child(
                    self.file_list(cx)
                        .w(px(side))
                        .border_l_1()
                        .border_color(p.border),
                )
            }
            Screen::Files => body.child(self.file_list(cx).w_full()),
            Screen::Diff => body.child(self.preview(width, cx)),
            Screen::Closed | Screen::Repositories => unreachable!(),
        };
        root.child(self.toolbar(width, cx))
            .child(body)
            .child(self.status(width, cx))
    }
}
