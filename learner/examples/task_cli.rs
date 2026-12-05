use std::{env, process::ExitCode};

fn main() -> ExitCode {
    match env::args().nth(1) {
        Some(title) if !title.trim().is_empty() => {
            println!("Task: {title}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Usage: task_cli <title>");
            ExitCode::FAILURE
        }
    }
}
