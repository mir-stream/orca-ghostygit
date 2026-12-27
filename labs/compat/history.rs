use rustgit_client::{
    diff::Document,
    git::Repository,
    graph::{Graph, GraphRow},
    history::Store,
};
use std::{env, error::Error, path::Path};

fn same_row(a: &GraphRow, b: &GraphRow) -> bool {
    a.lane == b.lane
        && a.color == b.color
        && a.head == b.head
        && a.incoming == b.incoming
        && a.arriving == b.arriving
        && a.outgoing == b.outgoing
}

fn main() -> Result<(), Box<dyn Error>> {
    let fixture = env::var_os("HISTORY_FIXTURE").ok_or("Run node labs/compat/check.mjs")?;
    let repo = Repository::open(&fixture)?;
    let history = repo.prepare_log(Default::default())?;
    let (first, more) = history.page(&repo, 0)?;
    assert!(more);
    assert_eq!(first.len(), 200);
    assert_eq!(first[0].subject, "변경 205");
    assert_eq!(first[199].parents.len(), 2);
    let (last, more) = history.page(&repo, 200)?;
    assert!(!more);
    assert_eq!(last.len(), 5);
    assert_eq!(last[0].subject, "변경 5");

    let commits = [first.as_slice(), last.as_slice()].concat();
    let expected = Graph::default().append(&commits);
    let mut store = Store::new()?;
    store.append(first, true)?;
    store.append(last, false)?;
    let first = store.read(0)?;
    let last = store.read(200)?;
    let cached = first.commits.iter().chain(&last.commits);
    assert_eq!(cached.clone().count(), commits.len());
    for (actual, expected) in cached.zip(&commits) {
        assert_eq!(actual.id, expected.id);
        assert_eq!(actual.parents, expected.parents);
        assert_eq!(actual.subject, expected.subject);
        assert_eq!(actual.author, expected.author);
        assert_eq!(actual.email, expected.email);
        assert_eq!(actual.date, expected.date);
        assert_eq!(actual.decorations, expected.decorations);
    }
    let split = first.graph[199].outgoing.iter().map(|e| (e.from, e.to));
    assert_eq!(split.collect::<Vec<_>>(), [(0, 0), (0, 1)]);
    let paged = first.graph.iter().chain(&last.graph);
    assert_eq!(expected.len(), 205);
    assert_eq!(paged.clone().count(), 205);
    assert!(paged.zip(&expected).all(|(a, b)| same_row(a, b)));
    let reset = Graph::default().append(&last.commits);
    assert!(!same_row(&reset[0], &expected[200]));

    let id = &commits[0].id;
    let files = repo.commit_file_statuses(id)?;
    assert_eq!(files.len(), 3);
    let file = |name: &str, status: u8| {
        let entry = files
            .iter()
            .find(|entry| entry.path == Path::new(name))
            .expect("fixture file");
        assert_eq!(entry.status, status);
        &entry.path
    };
    file("final.txt", b'R');
    let diff = repo.commit_diff(id, file("문서/파일.txt", b'M'))?;
    let document = Document::parse(diff.text, diff.truncated);
    assert!(!document.truncated && !document.binary);
    assert!(!document.changes.is_empty());
    assert!(document.patch.contains("-내용 204\n+내용 205\n"));
    let large = repo.commit_diff(id, file("context.txt", b'M'))?;
    let preview = Document::parse(large.text, large.truncated);
    assert!(!preview.truncated && !preview.binary);
    assert!(preview.patch.len() > 512 * 1024);
    assert_eq!(preview.patch.matches("\n@@ ").count(), 1);
    assert_eq!(preview.row_count(), 1025);
    assert_eq!(preview.changes, [1024]);
    let row = preview.row(1024);
    let (before, after) = (row.before.unwrap(), row.after.unwrap());
    assert_eq!((before.number(), after.number()), (1025, 1025));
    assert_eq!(
        (preview.line(&before), preview.line(&after)),
        ("end 204", "end 205")
    );
    println!("205 commits, 200 + 5 cached rows match, reset diverges at row 201");
    println!(
        "UTF-8 diff, rename and {}-byte single-hunk patch OK",
        preview.patch.len()
    );
    Ok(())
}
