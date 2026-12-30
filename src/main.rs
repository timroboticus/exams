//! `exam --exam FILE ...`: see `cli.rs`.

fn main() {
    if !exams::cli::run() {
        eprintln!("exam: --exam, --export, --picture, --replay, --clip, --dump or --tiny");
        std::process::exit(2);
    }
}
