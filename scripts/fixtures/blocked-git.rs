use std::{env, ffi::OsStr, fs, process, thread, time::Duration};

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let executable = env::current_exe().unwrap();
    let old = executable.parent().and_then(|p| p.file_name()) == Some(OsStr::new("old"));
    if args.first().is_some_and(|x| x == "--version") {
        println!("git version {}", if old { "2.44.1" } else { "2.45.0" });
        return;
    }
    if old {
        process::exit(1);
    }
    if args.first().is_some_and(|x| x == "--descendant") {
        thread::sleep(Duration::from_secs(20));
        return;
    }
    assert!(args.iter().any(|x| x == "rev-parse"));
    let mut child = process::Command::new(&executable)
        .arg("--descendant")
        .spawn()
        .unwrap();
    let pids = format!("{} {}", process::id(), child.id());
    fs::write(executable.with_extension("pids"), pids).unwrap();
    child.wait().unwrap();
}
