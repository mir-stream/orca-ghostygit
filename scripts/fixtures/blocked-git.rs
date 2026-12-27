use std::{env, fs, process, thread, time::Duration};

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.first().is_some_and(|x| x == "--descendant") {
        thread::sleep(Duration::from_secs(20));
        return;
    }
    let executable = env::current_exe().unwrap();
    if args.iter().any(|s| s == "log") {
        let mut child = process::Command::new(&executable)
            .arg("--descendant")
            .spawn()
            .unwrap();
        let pids = format!("{} {}", process::id(), child.id());
        fs::write(executable.with_extension("pids"), pids).unwrap();
        child.wait().unwrap();
    } else {
        let status = process::Command::new(env!("FIXTURE_GIT"))
            .args(args)
            .status()
            .unwrap();
        process::exit(status.code().unwrap_or(1));
    }
}
