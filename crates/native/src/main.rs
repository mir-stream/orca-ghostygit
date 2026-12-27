mod history;
mod repository;
mod runtime;

fn main() {
    if runtime::serve().is_err() {
        std::process::exit(1);
    }
}
