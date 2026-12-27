use history_protocol::{Edge as WireEdge, GraphRow as WireRow};
use rustgit_client::graph::{Edge, GraphRow};

pub fn decode(row: WireRow) -> GraphRow {
    let edges = |list: Vec<WireEdge>| {
        list.into_iter()
            .map(|WireEdge(from, to, color, dotted)| Edge {
                from,
                to,
                color,
                dotted,
            })
            .collect()
    };
    GraphRow {
        lane: row.lane,
        color: row.color,
        head: row.head,
        incoming: edges(row.incoming),
        arriving: edges(row.arriving),
        outgoing: edges(row.outgoing),
    }
}
