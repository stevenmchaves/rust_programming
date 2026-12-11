mod cli;
mod storage;
mod task;

use clap::Parser;
use cli::{Cli, Commands};
use std::path::Path;
use storage::{load_tasks, save_tasks};
use task::Task;

/// Default file for storing tasks in JSON format compile-time constant
/// Define a compile-time constant string slice (&str) holding our default save filename.
/// Constants in Rust must always have an explicit type annotation
const DEFAULT_FILE: &str = "tasks.json";

/// Program Entry Point & Command Dispatch for the CLI application.
fn main() {
    // Parse the command-line arguments into our Cli struct.
    let cli = Cli::parse();
    // Wrap "tasks.json" in a Path reference.
    let path = Path::new(DEFAULT_FILE);
    // Load existing tasks into a mutable (mut) vector so we can add to it or update items.
    // .expect(...) unwraps the Ok value or panics with a clear message if something went wrong.
    let mut tasks = load_tasks(path).expect("Failed to load tasks");

    match cli.command {
        Commands::Add { description } => {
            // Joins the Vec<String> words into a single space-separated String (.join(" ")),
            // checks that it isn't blank (eprintln! prints to standard error), appends a new Task
            // to tasks, saves to disk, and prints confirmation.
            let desc = description.join(" ");
            if desc.is_empty() {
                eprintln!("Task description cannot be empty.");
                return;
            }
            tasks.push(Task {
                done: false,
                description: desc,
            });
            save_tasks(path, &tasks).expect("Failed to save tasks");
            println!("Added task.");
        }
        Commands::List => {
            // Iterates over tasks using .iter().enumerate(), which yields pairs of (index, &Task).
            // Notice if task.done { "x" } else { " " }—in Rust, if/else is an expression that
            // returns a value! i + 1 converts 0-based indexing to 1-based numbering for the user.
            if tasks.is_empty() {
                println!("No tasks yet! Try: cargo run -p my-rust-project -- add Learn Rust");
            } else {
                for (i, task) in tasks.iter().enumerate() {
                    let check = if task.done { "x" } else { " " };
                    println!("{}. [{}] {}", i + 1, check, task.description);
                }
            }
        }
        Commands::Done { number } => {
            // Validates that number is within bounds (1..=tasks.len()) so subtracting 1 (number -
            // 1) never underflows a usize or panics with an out-of-bounds index, marks done =
            // true, and saves.
            if number > 0 && number <= tasks.len() {
                tasks[number - 1].done = true;
                save_tasks(path, &tasks).expect("Failed to save tasks");
                println!("Marked task {} as done!", number);
            } else {
                eprintln!("Invalid task number.");
            }
        }
        Commands::Remove { number } => {
            if number > 0 && number <= tasks.len() {
                let removed = tasks.remove(number - 1);
                save_tasks(path, &tasks).expect("Failed to save tasks");
                println!("Removed task: {}", removed.description);
            } else {
                eprintln!("Invalid task number.");
            }
        }
        Commands::Clear => {
            tasks.clear();
            save_tasks(path, &tasks).expect("Failed to save tasks");
            println!("Cleared all tasks.");
        }
    }
}

/// Tells the Rust compiler to only compile this module when running cargo test.
#[cfg(test)]
/// Define an inner tests module and import everything (*) from the parent file (super) so we can
/// call private functions like load_tasks and save_tasks.
mod tests {
    use super::*;

    #[test]
    fn test_remove_and_clear_tasks() {
        let mut tasks = vec![
            Task {
                done: false,
                description: String::from("First"),
            },
            Task {
                done: false,
                description: String::from("Second"),
            },
        ];

        let removed = tasks.remove(0);
        assert_eq!(removed.description, "First");
        assert_eq!(tasks.len(), 1);

        tasks.clear();
        assert!(tasks.is_empty());
    }
}
