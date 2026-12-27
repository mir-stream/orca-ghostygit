use super::{History, MONO, button, label, line};
use crate::Palette;
use gpui::{
    Div, FontWeight, ListHorizontalSizingBehavior, ScrollStrategy, Window, div, prelude::*, px,
    uniform_list,
};
use history_protocol::{Kind, Line};
use std::ops::Range;

const HEIGHT: f32 = 22.;
const SPLIT: f32 = 720.;
const MAX_TEXT: usize = 8192;

impl History {
    pub(super) fn file_list(&self, cx: &mut Context<Self>) -> Div {
        let p = self.colors;
        let item = &self.log.rows[self.log.selected];
        let count = self.files.rows.len();
        let details = div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_1()
            .px_3()
            .py_3()
            .border_b_1()
            .border_color(p.border)
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(14.))
                    .child(item.subject.clone()),
            )
            .child(
                label()
                    .text_color(p.muted)
                    .child(format!("{}   ·   {}", item.author, item.date)),
            );
        let body = div()
            .h_full()
            .flex_shrink_0()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(details)
            .when_some(self.files.repository.as_deref(), |body, repository| {
                body.child(self.github_summary(repository, cx))
            })
            .child(
                label()
                    .px_3()
                    .py_2()
                    .text_color(p.muted)
                    .child("Changed files"),
            );
        if count == 0 {
            return body.child(
                div()
                    .px_3()
                    .text_color(p.muted)
                    .child(if self.pending.is_some() {
                        "Loading…"
                    } else {
                        "No file changes."
                    }),
            );
        }
        body.child(
            uniform_list(
                "files",
                count,
                cx.processor(move |this, range: Range<usize>, _, cx| {
                    range
                        .map(|i| {
                            let file = &this.files.rows[i];
                            let color = match file.status {
                                'A' => p.added,
                                'D' => p.removed,
                                _ => p.muted,
                            };
                            let selected = i == this.files.selected;
                            line()
                                .id(("file", i))
                                .h(px(30.))
                                .w_full()
                                .px_3()
                                .gap_2()
                                .cursor_pointer()
                                .when(selected, |s| s.bg(p.active).text_color(p.active_fg))
                                .when(!selected, |s| s.hover(move |s| s.bg(p.subtle)))
                                .child(
                                    label()
                                        .w(px(16.))
                                        .flex_shrink_0()
                                        .font_family(MONO)
                                        .text_color(color)
                                        .child(file.status.to_string()),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .truncate()
                                        .text_ellipsis_start()
                                        .child(file.path.clone()),
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.show_diff(i);
                                    cx.notify()
                                }))
                        })
                        .collect::<Vec<_>>()
                }),
            )
            .track_scroll(&self.files.scroll)
            .w_full()
            .flex_1()
            .min_h(px(0.)),
        )
    }

    pub(super) fn scroll_diff(&mut self, key: &str, window: &Window) -> bool {
        let scroll = &self.diff.scroll;
        let page = ((f32::from(window.viewport_size().height) - 110.) / HEIGHT).max(1.) as usize;
        let top = (f32::from(-scroll.0.borrow().base_handle.offset().y) / HEIGHT).floor() as usize;
        let target = match key {
            "home" => 0,
            "end" => {
                scroll.scroll_to_bottom();
                return true;
            }
            "down" => top + 1,
            "up" => top.saturating_sub(1),
            "pageup" => top.saturating_sub(page),
            "pagedown" => top + page,
            _ => return false,
        };
        scroll.scroll_to_item(target, ScrollStrategy::Top);
        true
    }

    pub(super) fn preview(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let p = self.colors;
        let file = &self.files.rows[self.files.selected];
        let body = div().size_full().flex().flex_col().overflow_hidden();
        if self.diff.rows.is_empty() {
            let message = if self.pending.is_some() {
                "Reading diff…"
            } else if self.diff.binary {
                "Binary file. No text preview."
            } else if self.diff.truncated {
                "The preview reached its size limit."
            } else if file.status == 'R' {
                "Renamed file. No text changes to display."
            } else {
                "No text changes to display."
            };
            return body.child(div().p_4().text_color(p.muted).child(message));
        }
        let split = width >= SPLIT && !self.diff.force_unified;
        let count = if split {
            self.diff.rows.len()
        } else {
            self.diff.unified.len()
        };
        let header =
            line()
                .w_full()
                .h(px(34.))
                .px_2()
                .border_b_1()
                .border_color(p.border)
                .child(
                    label()
                        .pl_1()
                        .text_color(p.muted)
                        .when(split, |s| s.w(px(width / 2. - 8.)).flex_shrink_0())
                        .when(!split, |s| s.flex_1())
                        .child(if split { "Before" } else { "Unified diff" }),
                )
                .when(split, |s| {
                    s.child(label().pl_1().flex_1().text_color(p.muted).child("After"))
                })
                .when(width >= SPLIT, |s| {
                    s.child(button(if split { "Unified" } else { "Split" }, p).on_click(
                        cx.listener(move |this, _, _, cx| {
                            let scroll = &this.diff.scroll;
                            let top = (f32::from(-scroll.0.borrow().base_handle.offset().y)
                                / HEIGHT)
                                .floor() as usize;
                            let index = if split {
                                this.diff.unified.partition_point(|(i, _)| *i < top)
                            } else {
                                this.diff.unified.get(top).map_or(0, |(i, _)| *i)
                            };
                            scroll.scroll_to_item(index, ScrollStrategy::Top);
                            this.diff.force_unified = split;
                            cx.notify();
                        }),
                    ))
                });
        let row_width = if split {
            width
        } else {
            width.max(122. + self.diff.longest.min(MAX_TEXT) as f32 * 8.)
        };
        let list = uniform_list(
            if split { "split" } else { "unified" },
            count,
            cx.processor(move |this, range: Range<usize>, _, _| {
                range
                    .map(|i| {
                        let row = line()
                            .w(px(row_width))
                            .h(px(HEIGHT))
                            .font_family(MONO)
                            .text_size(px(12.));
                        if split {
                            let change = &this.diff.rows[i];
                            let kind = change.kind;
                            let left = if kind == Kind::Context {
                                kind
                            } else {
                                Kind::Removed
                            };
                            let right = if kind == Kind::Context {
                                kind
                            } else {
                                Kind::Added
                            };
                            row.child(
                                cell(p, left, change.before.as_ref(), None)
                                    .border_r_1()
                                    .border_color(p.border),
                            )
                            .child(cell(
                                p,
                                right,
                                change.after.as_ref(),
                                None,
                            ))
                        } else {
                            let (index, kind) = this.diff.unified[i];
                            let change = &this.diff.rows[index];
                            let old = change.before.as_ref().filter(|_| kind != Kind::Added);
                            let new = change.after.as_ref().filter(|_| kind != Kind::Removed);
                            row.child(cell(p, kind, new.or(old), Some((old, new))))
                        }
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        .track_scroll(&self.diff.scroll)
        .w_full()
        .flex_1()
        .min_h(px(0.));
        body.child(header)
            .when(file.status == 'R', |s| {
                s.child(
                    label()
                        .px_3()
                        .py_1()
                        .text_color(p.muted)
                        .child("Rename · showing the destination path only"),
                )
            })
            .when(self.diff.longest > MAX_TEXT, |s| {
                s.child(
                    label()
                        .p_2()
                        .text_color(p.muted)
                        .child("Long lines are shortened in this preview."),
                )
            })
            .child(list)
    }
}

fn cell(
    p: Palette,
    kind: Kind,
    value: Option<&Line>,
    both: Option<(Option<&Line>, Option<&Line>)>,
) -> Div {
    let (mark, color) = match kind {
        Kind::Added if value.is_some() => ("+", p.added),
        Kind::Removed if value.is_some() => ("−", p.removed),
        _ => ("", p.muted),
    };
    let number = |source: Option<&Line>| {
        label()
            .w(px(48.))
            .pr_2()
            .text_right()
            .text_color(p.muted)
            .flex_shrink_0()
            .child(source.map_or_else(String::new, |v| v.number.to_string()))
    };
    let mut content = line()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .overflow_hidden()
        .when(!mark.is_empty(), |s| s.bg(p.bg.blend(color.alpha(0.13))));
    content = if let Some((left, right)) = both {
        content.child(number(left)).child(number(right))
    } else {
        content.child(number(value))
    };
    let source = value.map_or("", |line| line.text.as_str());
    let text = source[..source.floor_char_boundary(MAX_TEXT)].replace('\t', "    ");
    let mut text = text.replace(
        |c: char| c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'),
        "�",
    );
    if text.len() > MAX_TEXT || source.len() > MAX_TEXT {
        text.truncate(text.floor_char_boundary(MAX_TEXT));
        text.push('…');
    }
    content
        .child(
            label()
                .flex_shrink_0()
                .w(px(16.))
                .text_color(color)
                .child(mark),
        )
        .child(label().flex_1().child(text))
}
