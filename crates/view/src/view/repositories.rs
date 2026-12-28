use super::{Hint, History, MONO, button, label, line};
use gpui::{Context, Div, FontWeight, Stateful, div, prelude::*, px, uniform_list};
use std::ops::Range;

impl History {
    pub(super) fn choose_button(&self, primary: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = self.colors;
        button("Choose repository", p)
            .when(primary, |b| {
                b.bg(p.primary).text_color(p.on_primary).px_3().py_2()
            })
            .on_click(cx.listener(|this, _, _, cx| {
                this.repositories();
                cx.notify();
            }))
    }

    pub(super) fn repository_picker(&self, cx: &mut Context<Self>) -> Div {
        let p = self.colors;
        let header = line()
            .h(px(44.))
            .gap_2()
            .px_2()
            .border_b_1()
            .border_color(p.border)
            .child(button("← Back", p).on_click(cx.listener(|this, _, _, cx| {
                this.close();
                cx.notify();
            })))
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Local repositories"),
            )
            .when(self.picker.is_some(), |bar| {
                bar.child(button("Refresh", p).on_click(cx.listener(|this, _, _, cx| {
                    this.repositories();
                    cx.notify();
                })))
            });
        let mut body = div().size_full().flex().flex_col().child(header);
        let hint = |message: &'static str| {
            div()
                .flex_shrink_0()
                .px_3()
                .py_2()
                .text_color(p.muted)
                .child(message)
        };
        let Some(picker) = &self.picker else {
            return body.child(hint("Reading Orca’s repository list…"));
        };
        if picker.ambiguous {
            body = body.child(hint(
                "Some worktrees share a name and branch. Select one in Orca to open it.",
            ));
        }
        if picker.rows.is_empty() {
            return if picker.ambiguous {
                body
            } else {
                body.child(hint("No local Git worktrees found. Add a Git project in Orca, then refresh this list."))
            };
        }
        if let Some(field) = &self.find {
            body = body.child(self.find_bar(field, line().gap_2().px_2().py_2(), cx));
        }
        if picker.visible.is_empty() {
            return body.child(hint("No matching repositories or branches."));
        }
        let list = uniform_list(
            "repositories",
            picker.visible.len(),
            cx.processor(move |this, range: Range<usize>, _, cx| {
                let Some(picker) = &this.picker else {
                    return Vec::new();
                };
                range
                    .map(|i| {
                        let item = &picker.rows[picker.visible[i]];
                        let branch = if item.folder {
                            "Current folder"
                        } else if item.branch.is_empty() {
                            "No branch"
                        } else {
                            &item.branch
                        };
                        let help = format!("{}  ·  {branch}", item.name);
                        line()
                            .id(("repository", i))
                            .w_full()
                            .px_2()
                            .gap_2()
                            .rounded_md()
                            .h(px(50.))
                            .cursor_pointer()
                            .when(picker.selected == i, |s| {
                                s.bg(p.active).text_color(p.active_fg)
                            })
                            .hover(move |s| s.bg(p.active).text_color(p.active_fg))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .truncate()
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(item.name.clone()),
                                    )
                                    .child(
                                        label()
                                            .font_family(MONO)
                                            .text_color(p.muted)
                                            .child(branch.to_owned()),
                                    ),
                            )
                            .child(label().text_color(p.muted).child("Open →"))
                            .tooltip(move |_, cx| cx.new(|_| Hint(help.clone().into(), p)).into())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.select(i, cx);
                                this.open();
                                cx.notify();
                            }))
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&picker.scroll)
        .flex_1()
        .min_h(px(0.))
        .w_full();
        body.child(
            div()
                .flex_1()
                .min_h(px(0.))
                .px_1()
                .flex()
                .flex_col()
                .child(list),
        )
    }
}
