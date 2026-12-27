use super::{Hint, History, button, label, line};
use gpui::{Div, div, prelude::*, px};
use history_protocol::{CheckState, GithubResult, PullState, Request};

impl History {
    pub(super) fn github_summary(&self, repository: &str, cx: &mut Context<Self>) -> Div {
        let p = self.colors;
        let loading = matches!(self.pending, Some(Request::Github { .. }));
        let result = self.files.github.as_ref();
        let mut section = div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_1()
            .px_3()
            .py_2()
            .border_b_1()
            .border_color(p.border)
            .child(
                line()
                    .gap_2()
                    .child(
                        label()
                            .flex_1()
                            .text_color(p.muted)
                            .child(repository.to_owned()),
                    )
                    .when(loading, |row| row.child(label().child("Checking GitHub…")))
                    .when(self.pending.is_none(), |row| {
                        let help =
                            format!("Look up this commit on github.com/{repository} with gh (G)");
                        let action = if result.is_none() {
                            "Check GitHub"
                        } else {
                            "Refresh GitHub"
                        };
                        row.child(
                            button(action, p)
                                .bg(p.subtle)
                                .tooltip(move |_, cx| {
                                    cx.new(|_| Hint(help.clone().into(), p)).into()
                                })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.check_github();
                                    cx.notify();
                                })),
                        )
                    }),
            );
        let Some(result) = result else { return section };
        let note = match result {
            GithubResult::Ready {
                login,
                checks,
                pulls,
                more,
            } => {
                let (status, color) = match checks {
                    Some(CheckState::Success) => ("Checks passed", p.added),
                    Some(CheckState::Failure) => ("Checks failed", p.removed),
                    Some(CheckState::Error) => ("Check error", p.removed),
                    Some(CheckState::Pending | CheckState::Expected) => ("Checks pending", p.muted),
                    None => ("No checks", p.muted),
                };
                section = section.child(
                    line()
                        .gap_2()
                        .child(label().text_color(color).child(status))
                        .child(
                            label()
                                .flex_1()
                                .text_color(p.muted)
                                .child(format!("·  @{login}")),
                        ),
                );
                for (index, pull) in pulls.iter().enumerate() {
                    let state = match pull.state {
                        PullState::Draft => "Draft",
                        PullState::Open => "Open",
                        PullState::Merged => "Merged",
                        PullState::Closed => "Closed",
                    };
                    let number = if pull.repository.eq_ignore_ascii_case(repository) {
                        format!("#{}", pull.number)
                    } else {
                        format!("{}#{}", pull.repository, pull.number)
                    };
                    let help = format!("{}#{}  ·  {}", pull.repository, pull.number, pull.title);
                    section = section.child(
                        line()
                            .id(("pull", index))
                            .gap_1()
                            .h(px(24.))
                            .rounded_md()
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.subtle))
                            .child(label().flex_1().child(format!("{number}  {}", pull.title)))
                            .child(label().text_color(p.muted).child(format!("{state} ↗")))
                            .tooltip(move |_, cx| cx.new(|_| Hint(help.clone().into(), p)).into())
                            .on_click(cx.listener(move |this, _, _, _| this.open_pull(index))),
                    );
                }
                if pulls.is_empty() {
                    "No associated pull requests"
                } else if *more {
                    "Showing the 3 most recently updated PRs"
                } else {
                    return section;
                }
            }
            GithubResult::Missing => "Install GitHub CLI (gh) to check this commit.",
            GithubResult::SignedOut => "Run gh auth login --hostname github.com.",
            GithubResult::NotFound => "Commit unavailable on GitHub. Check access.",
            GithubResult::Limited => "GitHub rate limit reached. Try again later.",
            GithubResult::Timeout => "GitHub timed out. Try again later.",
            GithubResult::Unavailable => "GitHub unavailable. Check gh auth status.",
        };
        section.child(div().text_size(px(12.)).text_color(p.muted).child(note))
    }
}
