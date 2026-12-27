pub const MAIN: &[usize] = &[0, 1, 3, 6, 8, 10, 11, 12, 14, 15];
pub const CYCLE: usize = 16;

pub struct Change {
    pub title: &'static str,
    pub author: &'static str,
    pub file: &'static str,
    pub before: &'static str,
    pub after: &'static str,
}

const fn change(
    title: &'static str,
    author: &'static str,
    file: &'static str,
    before: &'static str,
    after: &'static str,
) -> Change {
    Change {
        title,
        author,
        file,
        before,
        after,
    }
}

pub const CHANGES: [Change; CYCLE * 2] = [
    change(
        "Keep the active route visible on resize",
        "Mina Park",
        "src/map/viewport.rs",
        "view.fit_all();",
        "view.fit_active(route);",
    ),
    change(
        "Merge branch 'tile-cache'",
        "Alex Kim",
        "src/map/mod.rs",
        "mod tiles;",
        "mod tile_cache;",
    ),
    change(
        "Reuse tiles across zoom levels",
        "Rin Lee",
        "src/map/tile_cache.rs",
        "let hit = cache.get(key);",
        "let hit = cache.nearest(key);",
    ),
    change(
        "Merge branch 'quick-find'",
        "Alex Kim",
        "src/search/mod.rs",
        "pub use list::Search;",
        "pub use quick::Search;",
    ),
    change(
        "한글 검색 결과의 순서 유지",
        "서윤",
        "src/search/rank.rs",
        "items.sort_unstable();",
        "items.sort_by_key(rank);",
    ),
    change(
        "Expire stale layers in the background",
        "Rin Lee",
        "src/map/layers.rs",
        "layers.clear();",
        "layers.retain(is_fresh);",
    ),
    change(
        "Align the distance scale with the grid",
        "Mina Park",
        "src/map/scale.rs",
        "let step = 8;",
        "let step = grid.step();",
    ),
    change(
        "Restore the last search on Escape",
        "서윤",
        "src/search/input.rs",
        "query.clear();",
        "query.restore();",
    ),
    change(
        "Preserve pin order when a route changes",
        "Sam Reed",
        "src/map/pins.rs",
        "pins.sort();",
        "pins.sort_by_key(order);",
    ),
    change(
        "Bound the tile cache by memory usage",
        "Rin Lee",
        "src/map/tile_cache.rs",
        "cache.limit(128);",
        "cache.budget_mib(32);",
    ),
    change(
        "Add a route layer for offline maps",
        "Mina Park",
        "src/map/route.rs",
        "use map::Layer;",
        "use offline::RouteLayer;",
    ),
    change(
        "Use metric distances by default",
        "Sam Reed",
        "src/units.rs",
        "Unit::Miles",
        "Unit::Kilometers",
    ),
    change(
        "Merge branch 'trackpad'",
        "Alex Kim",
        "src/input/mod.rs",
        "mod wheel;",
        "mod gestures;",
    ),
    change(
        "Normalize trackpad deltas on HiDPI displays",
        "서윤",
        "src/input/gestures.rs",
        "let dx = e.delta;",
        "let dx = e.delta / scale;",
    ),
    change(
        "Snap the zoom level after panning",
        "Sam Reed",
        "src/map/zoom.rs",
        "state.level = z;",
        "state.level = z.round();",
    ),
    change(
        "Handle an empty route on startup",
        "Alex Kim",
        "src/app.rs",
        "route.unwrap()",
        "route.unwrap_or_default()",
    ),
    change(
        "Remember the selected waypoint",
        "Mina Park",
        "src/map/pins.rs",
        "select(None);",
        "select(last_pin);",
    ),
    change(
        "Merge branch 'route-export'",
        "Alex Kim",
        "src/export/mod.rs",
        "mod text;",
        "mod gpx;",
    ),
    change(
        "Keep waypoint names in GPX files",
        "Rin Lee",
        "src/export/gpx.rs",
        "point.write_id();",
        "point.write_name();",
    ),
    change(
        "Merge branch 'labels'",
        "Sam Reed",
        "src/map/mod.rs",
        "use text::Tag;",
        "use labels::Tag;",
    ),
    change(
        "지도에서 겹치는 지명 숨기기",
        "서윤",
        "src/map/labels.rs",
        "labels.show_all();",
        "labels.cull_overlaps();",
    ),
    change(
        "Include elevation in exported tracks",
        "Alex Kim",
        "src/export/track.rs",
        "let height = None;",
        "let height = point.alt;",
    ),
    change(
        "Fit long names in the route summary",
        "Mina Park",
        "src/sidebar.rs",
        "row.wrap();",
        "row.truncate();",
    ),
    change(
        "Keep labels legible at low zoom",
        "서윤",
        "src/map/labels.rs",
        "let scale = zoom;",
        "let scale = zoom.max(1.);",
    ),
    change(
        "Deduplicate adjacent segments",
        "Sam Reed",
        "src/geometry.rs",
        "let line = points;",
        "let line = dedup(points);",
    ),
    change(
        "Validate track coordinates before export",
        "Rin Lee",
        "src/export/track.rs",
        "write(track);",
        "write(track.validate()?);",
    ),
    change(
        "Simplify the route selection model",
        "Alex Kim",
        "src/state.rs",
        "route_id: u64,",
        "route_id: RouteId,",
    ),
    change(
        "Include a sample route in the guide",
        "Mina Park",
        "docs/guide.md",
        "Open a route.",
        "Open the sample route.",
    ),
    change(
        "Merge branch 'map-style'",
        "Sam Reed",
        "src/style/mod.rs",
        "mod color;",
        "mod palette;",
    ),
    change(
        "Match trail contrast to the map theme",
        "Rin Lee",
        "src/style/trail.rs",
        "let ink = DARK;",
        "let ink = theme.trail();",
    ),
    change(
        "Restore the camera after relaunch",
        "Alex Kim",
        "src/camera.rs",
        "Camera::default()",
        "Camera::restore()",
    ),
    change(
        "Set the initial map projection",
        "Sam Reed",
        "src/map/mod.rs",
        "Projection::Flat",
        "Projection::Mercator",
    ),
];

pub fn sample_id(index: usize) -> String {
    format!(
        "{:07x}",
        (index as u32)
            .wrapping_mul(0x9e37_79b1)
            .wrapping_add(0x4e07a2f)
            & 0xfff_ffff
    )
}

pub fn age(index: usize) -> String {
    let minutes = 4 + index * 17;
    match minutes {
        0..60 => format!("{minutes}m"),
        60..1440 => format!("{}h", minutes / 60),
        _ => format!("{}d", minutes / 1440),
    }
}

pub fn reference(index: usize) -> Option<&'static str> {
    match index {
        0 => Some("main"),
        2 => Some("tile-cache"),
        4 => Some("quick-find"),
        11 => Some("v0.8.0"),
        13 => Some("trackpad"),
        _ => None,
    }
}
