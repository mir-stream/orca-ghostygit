use crate::{Palette, fixture::CYCLE};
use gpui::{Bounds, IntoElement, PathBuilder, Rgba, Styled, Window, canvas, fill, point, px, size};

pub const ROW: f32 = 32.0;
pub const WIDTH: f32 = 62.0;

fn link(
    window: &mut Window,
    bounds: Bounds<gpui::Pixels>,
    from: (usize, f32),
    to: (usize, f32),
    color: Rgba,
) {
    let pos = |(lane, y): (usize, f32)| bounds.origin + point(px(17.0 + lane as f32 * 16.0), px(y));
    let mut path = PathBuilder::stroke(px(1.75));
    path.move_to(pos(from));
    if from.0 == to.0 {
        path.line_to(pos(to));
    } else {
        let middle = (from.1 + to.1) / 2.0;
        path.cubic_bezier_to(pos(to), pos((from.0, middle)), pos((to.0, middle)));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

pub fn graph(
    index: usize,
    first: bool,
    last: bool,
    main_only: bool,
    selected: bool,
    palette: Palette,
) -> impl IntoElement {
    let phase = index % CYCLE;
    let lane = match phase {
        2 | 5 | 9 | 13 => 1,
        4 | 7 => 2,
        _ => 0,
    };
    let middle = ROW * 0.5;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let colors = palette.lanes;
            link(
                window,
                bounds,
                (0, if first { middle } else { 0.0 }),
                (0, if last && lane == 0 { middle } else { ROW }),
                colors[0],
            );
            if !main_only {
                for (branch, start, end) in [(1, 1, 10), (2, 3, 8), (1, 12, 14)] {
                    if phase < start || phase > end || (last && phase == start) {
                        continue;
                    }
                    let from = if phase == start {
                        (0, middle)
                    } else {
                        (branch, 0.0)
                    };
                    let to = if phase == end {
                        (0, middle)
                    } else if last && branch == lane {
                        (branch, middle)
                    } else {
                        (branch, ROW)
                    };
                    link(window, bounds, from, to, colors[branch]);
                }
            }
            let center = bounds.origin + point(px(17.0 + lane as f32 * 16.0), px(middle));
            let mut dot = |radius: f32, color: Rgba| {
                let d = px(radius * 2.0);
                window.paint_quad(
                    fill(
                        Bounds::new(center - point(px(radius), px(radius)), size(d, d)),
                        color,
                    )
                    .corner_radii(px(radius)),
                );
            };
            dot(if selected { 6.0 } else { 4.0 }, colors[lane]);
            if selected || matches!(phase, 1 | 3 | 12) {
                dot(2.25, if selected { palette.active } else { palette.bg });
            }
        },
    )
    .w(px(if main_only { 34.0 } else { WIDTH }))
    .h(px(ROW))
    .flex_shrink_0()
}
