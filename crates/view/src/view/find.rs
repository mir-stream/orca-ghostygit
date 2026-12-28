use super::{History, label, line};
use gpui::{
    Bounds, Context, Div, ElementInputHandler, EntityInputHandler, KeyDownEvent, Pixels, Point,
    UTF16Selection, Window, canvas, div, fill, prelude::*, px,
};
use std::ops::Range;

#[derive(Default)]
pub(crate) struct Find {
    // GPUI and the browser's composition events both index the text in UTF-16.
    text: Vec<u16>,
    selection: Range<usize>,
    marked: Option<Range<usize>>,
    miss: bool,
}

impl Find {
    fn range(&self, range: Range<usize>) -> Range<usize> {
        let end = range.end.min(self.text.len());
        range.start.min(end)..end
    }

    fn previous(&self) -> usize {
        let prev = self.selection.start.saturating_sub(1);
        if matches!(self.text.get(prev).copied(), Some(0xdc00..=0xdfff)) {
            prev.saturating_sub(1)
        } else {
            prev
        }
    }

    fn next(&self) -> usize {
        let end = self.selection.end;
        let advance = if matches!(self.text.get(end).copied(), Some(0xd800..=0xdbff)) {
            2
        } else {
            1
        };
        (end + advance).min(self.text.len())
    }
}

impl History {
    pub(super) fn find_bar(&self, field: &Find, bar: Div, cx: &mut Context<Self>) -> Div {
        let p = self.colors;
        let focus = self.focus.clone();
        let owner = cx.entity();
        let before = String::from_utf16_lossy(&field.text[..field.selection.start]);
        let selected = String::from_utf16_lossy(&field.text[field.selection.clone()]);
        let after = String::from_utf16_lossy(&field.text[field.selection.end..]);
        let caret = canvas(
            |_, _, _| (),
            move |bounds, _, window, app| {
                window.handle_input(&focus, ElementInputHandler::new(bounds, owner), app);
                window.paint_quad(fill(bounds, p.fg));
            },
        )
        .h(px(16.))
        .w(px(1.))
        .flex_shrink_0();
        let bar =
            bar.child(
                line()
                    .flex_1()
                    .min_w(px(0.))
                    .h(px(29.))
                    .rounded_md()
                    .border_1()
                    .border_color(p.muted)
                    .overflow_hidden()
                    .px_2()
                    .child(
                        div()
                            .min_w(px(0.))
                            .truncate()
                            .text_ellipsis_start()
                            .child(before),
                    )
                    .when(!selected.is_empty(), |s| {
                        s.child(label().bg(p.active).text_color(p.active_fg).child(selected))
                    })
                    .child(caret)
                    .child(label().child(after))
                    .when(field.text.is_empty(), |s| {
                        s.child(label().pl_1().text_color(p.muted).child(
                            if self.picker.is_some() {
                                "Search repositories or branches"
                            } else {
                                "Find in loaded commits"
                            },
                        ))
                    }),
            );
        if self.picker.is_some() {
            return bar;
        }
        bar.when(field.miss, |s| {
            s.child(label().text_color(p.muted).child("No match"))
        })
        .child(
            div()
                .id("next")
                .px_2()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .hover(move |s| s.bg(p.active))
                .on_click(cx.listener(|this, _, _, cx| this.find_next(true, cx)))
                .child("Next"),
        )
        .child(
            div()
                .id("close-search")
                .px_2()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .hover(move |s| s.bg(p.active))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.find = None;
                    cx.notify();
                }))
                .child("Done"),
        )
    }

    fn find_next(&mut self, advance: bool, cx: &mut Context<Self>) {
        let Some(field) = &self.find else { return };
        let text = String::from_utf16_lossy(&field.text).trim().to_lowercase();
        if let Some(picker) = self.picker.as_mut() {
            picker.visible = picker
                .rows
                .iter()
                .enumerate()
                .filter(|(_, r)| {
                    r.name.to_lowercase().contains(&text) || r.branch.to_lowercase().contains(&text)
                })
                .map(|(i, _)| i)
                .collect();
            picker.selected = 0;
            self.select(0, cx);
            cx.notify();
            return;
        }
        let total = self.log.rows.len();
        if total == 0 {
            return;
        }
        let start = self.log.selected + usize::from(advance && !text.is_empty());
        let found = (start..start + total).map(|i| i % total).find(|row| {
            let item = &self.log.rows[*row];
            [
                &item.subject,
                &item.author,
                &item.short_id,
                &item.decorations,
            ]
            .iter()
            .any(|s| s.to_lowercase().contains(&text))
        });
        if let Some(field) = &mut self.find {
            field.miss = found.is_none();
        }
        if let Some(row) = found {
            self.select(row, cx);
        }
        cx.notify();
    }

    pub(super) fn find_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(field) = &mut self.find else { return };
        if field.marked.is_some() {
            return;
        }
        let mods = event.keystroke.modifiers;
        match event.keystroke.key.as_str() {
            "a" if mods.secondary(cx) => field.selection = 0..field.text.len(),
            _ if mods.modified() => return,
            "escape" if self.picker.is_some() => self.close(),
            "enter" if self.picker.is_some() => self.open(),
            "up" | "down" if self.picker.is_some() => {
                let selected = self.picker.as_ref().unwrap().selected;
                let row = if event.keystroke.key == "up" {
                    selected.saturating_sub(1)
                } else {
                    selected + 1
                };
                self.select(row, cx);
            }
            "escape" => self.find = None,
            "enter" => self.find_next(true, cx),
            "backspace" | "delete" => {
                if field.selection.is_empty() {
                    if event.keystroke.key == "backspace" {
                        field.selection.start = field.previous();
                    } else {
                        field.selection.end = field.next();
                    }
                }
                self.replace_text_in_range(None, "", window, cx);
            }
            "left" | "right" | "home" | "end" => {
                let pos = match event.keystroke.key.as_str() {
                    "home" => 0,
                    "end" => field.text.len(),
                    "left" if !field.selection.is_empty() => field.selection.start,
                    "left" => field.previous(),
                    _ if !field.selection.is_empty() => field.selection.end,
                    _ => field.next(),
                };
                field.selection = pos..pos;
            }
            _ => return,
        }
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
        window.prevent_default();
        cx.stop_propagation();
    }

    fn edit_query(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        mark: bool,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(field) = &mut self.find else { return };
        let range = field.range(
            range
                .or(field.marked.clone())
                .unwrap_or_else(|| field.selection.clone()),
        );
        let input: Vec<u16> = text
            .lines()
            .next()
            .unwrap_or_default()
            .chars()
            .take(128)
            .collect::<String>()
            .encode_utf16()
            .collect();
        if field.text.len() - range.len() + input.len() > 256 {
            return;
        }
        let start = range.start;
        let end = start + input.len();
        field.text.splice(range, input);
        field.marked = (mark && end > start).then_some(start..end);
        field.selection = selected
            .map(|r| field.range(start.saturating_add(r.start)..start.saturating_add(r.end)))
            .unwrap_or(end..end);
        window.notify_text_input_changed(&self.focus);
        self.find_next(false, cx);
    }
}

impl EntityInputHandler for History {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let field = self.find.as_ref()?;
        let range = field.range(range);
        *actual = Some(range.clone());
        Some(String::from_utf16_lossy(&field.text[range]))
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.find.as_ref()?.selection.clone(),
            reversed: false,
        })
    }
    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(field) = &mut self.find {
            field.selection = field.range(range);
            window.notify_text_selection_changed(&self.focus);
            cx.notify();
        }
    }
    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.find.as_ref()?.text.len())
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.find.as_ref()?.marked.clone()
    }
    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(field) = &mut self.find {
            field.marked = None;
            window.notify_text_input_changed(&self.focus);
            cx.notify();
        }
    }
    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit_query(range, text, false, None, window, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit_query(range, text, true, selected, window, cx);
    }
    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(bounds)
    }
    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}
