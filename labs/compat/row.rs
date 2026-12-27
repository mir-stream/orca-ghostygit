#![cfg(target_arch = "wasm32")]

use ghostygit_history_view::{HistoryRow, RowColors};
use gpui::{prelude::*, *};
use rustgit_client::graph::GraphRow;

// This caller owns no GhostyGit Client, worker, filesystem or desktop window.
pub fn render_row(
    graph: &GraphRow,
    colors: RowColors,
    show_author_and_date: bool,
    hint: impl Fn(SharedString, &mut App) -> AnyView + 'static,
) -> AnyElement {
    HistoryRow {
        subject: "변경 205",
        author: "Example",
        date: "2026-01-01",
        decorations: "HEAD -> refs/heads/main",
        current_branch: "main",
        graph,
        graph_lanes: 2,
        selected: true,
        show_author_and_date,
    }
    .render(0, colors, hint)
    .into_any_element()
}
