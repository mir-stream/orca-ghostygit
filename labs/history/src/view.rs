mod find;
pub(crate) use find::Find;

use crate::{
    History,
    fixture::{CHANGES, CYCLE, MAIN, age, reference, sample_id},
    graph::{self, ROW},
};
use gpui::{
    Div, FontWeight, KeyDownEvent, ScrollStrategy, Window, div, prelude::*, px, uniform_list,
};

const MONO: &str = "Geist Mono";
const SPLIT: f32 = 760.;

fn grouped(number: usize) -> String {
    if number < 1000 {
        return number.to_string();
    }
    format!("{},{:03}", number / 1000, number % 1000)
}

fn line() -> Div {
    div().flex().items_center().flex_shrink_0()
}

fn label() -> Div {
    div().truncate().min_w(px(0.)).text_size(px(12.))
}

impl History {
    fn count(&self) -> usize {
        let n = self.sample.rows;
        if self.main_only {
            n / CYCLE * MAIN.len() + MAIN.partition_point(|phase| *phase < n % CYCLE)
        } else {
            n
        }
    }

    fn index(&self, row: usize) -> usize {
        if self.main_only {
            row / MAIN.len() * CYCLE + MAIN[row % MAIN.len()]
        } else {
            row
        }
    }

    fn select(&mut self, row: usize, cx: &mut Context<Self>) {
        self.selected = row.min(self.count().saturating_sub(1));
        self.scroll
            .scroll_to_item(self.selected, ScrollStrategy::Nearest);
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
        let step = ((f32::from(window.viewport_size().height) - 100.) / ROW).max(1.) as usize;
        let row = self.selected;
        match event.keystroke.key.as_str() {
            "/" if !self.expanded => {
                self.find = Some(Find::default());
                cx.notify();
            }
            "up" => self.select(row.saturating_sub(1), cx),
            "down" => self.select(row + 1, cx),
            "pageup" => self.select(row.saturating_sub(step), cx),
            "pagedown" => self.select(row + step, cx),
            "home" => self.select(0, cx),
            "end" => self.select(self.count(), cx),
            "enter" => {
                self.expanded = !self.expanded;
                cx.notify();
            }
            "escape" if self.expanded => {
                self.expanded = false;
                cx.notify();
            }
            _ => return,
        }
        window.prevent_default();
        cx.stop_propagation();
    }

    fn toolbar(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let p = self.colors;
        let mut bar = line()
            .h(px(48.))
            .px_3()
            .gap_2()
            .border_b_1()
            .border_color(p.border);
        if let Some(field) = &self.find {
            return self.find_bar(field, bar, cx);
        }
        if self.expanded {
            return bar
                .child(
                    div()
                        .id("back")
                        .rounded_md()
                        .px_2()
                        .py_1()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.active))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.expanded = false;
                            cx.notify();
                        }))
                        .child("←  History"),
                )
                .child(label().text_color(p.muted).child("Commit diff"));
        }
        if width >= 490. {
            bar = bar
                .child(
                    label()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(14.))
                        .child(self.sample.repository.clone()),
                )
                .child(label().text_color(p.muted).child("/  History"))
                .child(div().flex_1());
        }
        let switches = [
            ("all", "All branches", false),
            ("first", "First parent", true),
        ];
        bar.when(width >= 270., |s| {
            s.child(
                div()
                    .id("find")
                    .cursor_pointer()
                    .rounded_md()
                    .px_2()
                    .py_1()
                    .text_size(px(12.))
                    .hover(move |s| s.bg(p.active))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.find = Some(Find::default());
                        cx.notify();
                    }))
                    .child("Find"),
            )
        })
        .child(
            line()
                .gap_1()
                .p(px(2.))
                .bg(p.subtle)
                .rounded_md()
                .children(switches.map(|(id, title, main)| {
                    let active = self.main_only == main;
                    div()
                        .id(id)
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .text_size(px(12.))
                        .whitespace_nowrap()
                        .when(active, |s| {
                            s.bg(p.bg)
                                .text_color(p.fg)
                                .font_weight(FontWeight::SEMIBOLD)
                        })
                        .when(!active, |s| {
                            s.text_color(p.muted).hover(move |s| s.text_color(p.fg))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if main != this.main_only {
                                let index = this.index(this.selected);
                                this.main_only = main;
                                let row = if main {
                                    index / CYCLE * MAIN.len()
                                        + MAIN.partition_point(|x| *x < index % CYCLE)
                                } else {
                                    index
                                };
                                this.select(row, cx);
                            }
                        }))
                        .child(title)
                })),
        )
    }

    fn list(&self, width: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.colors;
        let count = self.count();
        let author = width >= 552.;
        let hash = width >= 408.;
        let rail = if self.main_only { 34. } else { graph::WIDTH };
        let header = line()
            .h(px(30.))
            .pr_3()
            .gap_2()
            .text_color(p.muted)
            .border_b_1()
            .border_color(p.border)
            .child(div().w(px(rail)))
            .child(label().flex_1().child("Commit"))
            .when(author, |s| s.child(label().w(px(90.)).child("Author")))
            .when(hash, |s| s.child(label().w(px(64.)).child("Hash")))
            .child(label().w(px(42.)).text_right().child("Age"));

        let list = uniform_list(
            "log",
            count,
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|row| {
                        let index = this.index(row);
                        let info = &CHANGES[index % CHANGES.len()];
                        let current = this.selected == row;
                        line()
                            .id(("commit", index))
                            .h(px(ROW))
                            .w_full()
                            .pr_3()
                            .gap_2()
                            .cursor_pointer()
                            .when(current, |s| s.bg(p.active).text_color(p.active_fg))
                            .when(!current, |s| s.hover(move |s| s.bg(p.subtle)))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.find = None;
                                this.select(row, cx);
                                if window.viewport_size().width < px(SPLIT) {
                                    this.expanded = true;
                                }
                            }))
                            .child(graph::graph(
                                index,
                                row == 0,
                                row + 1 == count,
                                this.main_only,
                                current,
                                p,
                            ))
                            .child(
                                line()
                                    .min_w(px(0.))
                                    .flex_1()
                                    .gap_2()
                                    .when_some(
                                        reference(index).filter(|_| width >= 365.),
                                        |s, branch| {
                                            s.child(
                                                label()
                                                    .flex_shrink_0()
                                                    .font_family(MONO)
                                                    .text_size(px(11.))
                                                    .rounded_sm()
                                                    .px_1()
                                                    .border_1()
                                                    .border_color(p.border)
                                                    .bg(p.bg)
                                                    .text_color(p.lanes[0])
                                                    .child(branch),
                                            )
                                        },
                                    )
                                    .child(label().text_size(px(13.)).child(info.title)),
                            )
                            .when(author, |s| {
                                s.child(label().w(px(90.)).text_color(p.muted).child(info.author))
                            })
                            .when(hash, |s| {
                                s.child(
                                    label()
                                        .w(px(64.))
                                        .font_family(MONO)
                                        .text_color(p.muted)
                                        .child(sample_id(index)),
                                )
                            })
                            .child(
                                label()
                                    .w(px(42.))
                                    .text_right()
                                    .text_color(p.muted)
                                    .child(age(index)),
                            )
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.scroll)
        .flex_1()
        .min_h(px(0.))
        .w_full();

        div()
            .flex()
            .flex_col()
            .min_w(px(0.))
            .flex_1()
            .h_full()
            .overflow_hidden()
            .child(header)
            .child(list)
    }

    fn inspector(&self, width: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.colors;
        let index = self.index(self.selected);
        let change = &CHANGES[index % CHANGES.len()];
        let expanded = self.expanded;
        let path = line()
            .gap_2()
            .pb_2()
            .child(label().font_family(MONO).flex_1().child(change.file))
            .child(label().text_color(p.added).child("+1"))
            .child(label().text_color(p.removed).child("−1"));
        let removed =
            p.bg.blend(p.removed.alpha(if p.dark { 0.18 } else { 0.11 }));
        let added = p.bg.blend(p.added.alpha(if p.dark { 0.16 } else { 0.13 }));
        let code_line = |prefix: &'static str, text: &'static str, old: bool| {
            line()
                .h(px(29.))
                .px_2()
                .gap_2()
                .font_family(MONO)
                .text_size(px(12.))
                .whitespace_nowrap()
                .bg(if old { removed } else { added })
                .child(
                    div()
                        .text_color(if old { p.removed } else { p.added })
                        .child(prefix),
                )
                .child(div().child(text))
        };
        let pane = |id: &'static str, title: &'static str| {
            div()
                .flex_1()
                .min_w(px(0.))
                .rounded_md()
                .border_1()
                .border_color(p.border)
                .overflow_hidden()
                .child(
                    label()
                        .bg(p.subtle)
                        .text_color(p.muted)
                        .px_2()
                        .py_1()
                        .child(title),
                )
                .child(
                    div()
                        .id(id)
                        .overflow_x_scroll()
                        .when(id != "after", |s| {
                            s.child(code_line("−", change.before, true))
                        })
                        .when(id != "before", |s| {
                            s.child(code_line("+", change.after, false))
                        }),
                )
        };
        let diff = if expanded && width >= 720. {
            line()
                .gap_2()
                .child(pane("before", "Before"))
                .child(pane("after", "After"))
        } else {
            line().child(pane("combined", "@@ -1 +1 @@"))
        };

        div()
            .id("inspector")
            .flex()
            .flex_col()
            .flex_shrink_0()
            .h_full()
            .w(px(width))
            .overflow_y_scroll()
            .when(!expanded, |s| s.border_l_1().border_color(p.border))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .p_4()
                    .gap_3()
                    .border_b_1()
                    .border_color(p.border)
                    .child(
                        line()
                            .gap_2()
                            .child(label().text_color(p.muted).child("Commit"))
                            .child(label().font_family(MONO).child(sample_id(index))),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .line_height(px(21.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(change.title),
                    )
                    .child(label().text_color(p.muted).child(format!(
                        "{}   ·   {} ago",
                        change.author,
                        age(index)
                    ))),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .p_4()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .pb_3()
                            .child("Changed file"),
                    )
                    .child(path)
                    .child(diff)
                    .when(!expanded, |s| {
                        s.child(
                            line().pt_3().child(
                                div()
                                    .id("expand")
                                    .cursor_pointer()
                                    .rounded_md()
                                    .px_3()
                                    .py_1()
                                    .bg(p.primary)
                                    .text_color(p.on_primary)
                                    .hover(|s| s.opacity(0.9))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.find = None;
                                        this.expanded = true;
                                        cx.notify();
                                    }))
                                    .child("Split diff"),
                            ),
                        )
                    }),
            )
    }
}

impl Render for History {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.colors;
        let width = f32::from(window.viewport_size().width);
        let side = if self.expanded {
            width
        } else if width >= SPLIT {
            (width * 0.34).clamp(316., 420.)
        } else {
            0.
        };
        let body = div()
            .flex()
            .flex_1()
            .min_h(px(0.))
            .overflow_hidden()
            .when(!self.expanded, |s| s.child(self.list(width - side, cx)))
            .when(side > 0., |s| s.child(self.inspector(side, cx)));
        let count = self.count();
        let index = self.index(self.selected);
        let status = line()
            .h(px(28.))
            .px_3()
            .gap_3()
            .border_t_1()
            .border_color(p.border)
            .text_color(p.muted)
            .child(label().child(format!(
                "Sample  ·  {} / {}",
                grouped(self.selected + 1),
                grouped(count)
            )))
            .when(width > 495., |s| {
                s.child(label().child(if self.find.is_some() {
                    "Enter  Next match     Esc  Done"
                } else if self.expanded {
                    "Esc  Back"
                } else {
                    "↑ ↓  Select     Enter  Diff     /  Find"
                }))
            })
            .child(div().flex_1())
            .child(label().font_family(MONO).child(sample_id(index)));
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.bg)
            .text_color(p.fg)
            .text_size(px(13.))
            .font_family("Geist")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(self.toolbar(width, cx))
            .child(body)
            .child(status)
    }
}
