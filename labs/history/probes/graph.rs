// Only these fields cross into the original graph code. No filesystem or Git implementation.
mod git {
    pub struct Commit {
        pub id: String,
        pub parents: Vec<String>,
        pub decorations: String,
    }
}

#[allow(dead_code)]
mod references {
    include!(concat!(env!("GRAPH_INPUT"), "/references.rs"));
}
#[allow(dead_code)]
mod graph {
    include!(concat!(env!("GRAPH_INPUT"), "/graph.rs"));
}

use git::Commit;
use graph::{Graph, GraphRow};

fn commits(start: u32, end: u32, total: u32) -> Vec<Commit> {
    // Two overlapping branches and a short branch. Some merges straddle a 200-row page.
    const PARENTS: [&[u32]; 16] = [
        &[1],
        &[3, 2],
        &[5],
        &[6, 4],
        &[7],
        &[9],
        &[8],
        &[8],
        &[10],
        &[10],
        &[11],
        &[12],
        &[14, 13],
        &[14],
        &[15],
        &[16],
    ];
    (start..end)
        .map(|i| {
            let parents = PARENTS[(i % 16) as usize]
                .iter()
                .map(|n| i / 16 * 16 + n)
                .filter(|n| *n < total)
                .map(|n| format!("{n:040x}"))
                .collect();
            Commit {
                id: format!("{i:040x}"),
                parents,
                decorations: match i {
                    0 => "HEAD -> refs/heads/main",
                    2 => "refs/remotes/origin/tiles",
                    4 => "refs/heads/한글",
                    11 => "tag: refs/tags/v0.8.0",
                    _ => "",
                }
                .to_owned(),
            }
        })
        .collect()
}

fn equal(left: &GraphRow, right: &GraphRow) -> bool {
    left.lane == right.lane
        && left.color == right.color
        && left.head == right.head
        && left.incoming == right.incoming
        && left.arriving == right.arriving
        && left.outgoing == right.outgoing
}

#[unsafe(no_mangle)]
pub extern "C" fn compare(total: u32, page: u32, reset: bool) -> u32 {
    let baseline = Graph::default().append(&commits(0, total, total));
    assert_eq!(baseline.len(), total as usize);
    let mut graph = Graph::default();
    for start in (0..total).step_by(page as usize) {
        if reset {
            graph = Graph::default();
        }
        let end = (start + page).min(total);
        let rows = graph.append(&commits(start, end, total));
        assert_eq!(rows.len(), (end - start) as usize);
        for (offset, row) in rows.iter().enumerate() {
            if !equal(&baseline[start as usize + offset], row) {
                return start + offset as u32 + 1;
            }
        }
    }
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn stream(total: u32, page: u32) -> usize {
    let mut graph = Graph::default();
    let mut merges = 0;
    for start in (0..total).step_by(page as usize) {
        let end = (start + page).min(total);
        let rows = graph.append(&commits(start, end, total));
        merges += rows.iter().filter(|row| row.outgoing.len() > 1).count();
    }
    merges
}
