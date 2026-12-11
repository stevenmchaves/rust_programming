/// Brings external macros from external crates into scope
/// Parser macro from the clap crate used to define the CLI structure
/// Subcommand macro from the clap crate used to define subcommands for the CLI
use clap::{Parser, Subcommand};

/// Serde library for serializing and deserializing data structures
/// Provides the `Deserialize` and `Serialize` traits for converting Rust data structures to and from JSON.
use serde::{Deserialize, Serialize};

/// std library for file system operations, input/output, and path handling
/// Provides the `fs`, `io`, and `Path` modules for file system operations, input/output, and path handling.
/// Provides the main entry point for the CLI task manager application.
/// Default path as a `Path` object for the default file for storing tasks in JSON format
use std::fs;
use std::io;
use std::path::Path;

/// Default file for storing tasks in JSON format compile-time constant
/// Define a compile-time constant string slice (&str) holding our default save filename.
/// Constants in Rust must always have an explicit type annotation
const DEFAULT_FILE: &str = "tasks.json";

/// Procedural macro that automatically generates all the argument-parsing code for the Cli struct at compile time.
#[derive(Parser)]
/// Sets metadata that appears when a user runs your program with --help
#[command(name = "tasks", about = "A simple Rust CLI task manager")]
/// Define the top-level Cli struct.
/// The #[command(subcommand)] attribute tells clap to expect a subcommand (add, list, or done) rather than a simple flag.
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
/// Define the Commands enum representing the possible subcommands for the CLI.
/// Each variant corresponds to a subcommand: Add, List, or Done.
enum Commands {
    /// Add a new task
    Add {
        /// Task description
        /// Captures one or more words after add into a dynamic list (Vec) of owned Strings
        description: Vec<String>,
    },
    /// List all tasks
    /// A unit variant holding no extra data
    List,
    /// Mark a task as complete
    /// Captures a single non-negative integer (usize) after done.
    /// If the user types text instead of a number, clap automatically rejects it.
    Done {
        /// Task number from the list
        number: usize,
    },
    /// Remove a single task by number
    Remove {
        /// Task number from the list
        number: usize,
    },
    /// Remove all tasks from the list
    Clear,
}

/// Attaches four traits automatically: Serialize, Deserialize, Debug, and PartialEq
#[derive(Serialize, Deserialize, Debug, PartialEq)]
/// Define the fields of a single task: a boolean (true/false) for completion status and an owned String for the task text.
struct Task {
    done: bool,
    description: String,
}

/// Loading and parsing a JSON file containing tasks.
/// Returns an empty vector if the file does not exist.
/// Takes a borrowed file path (&Path) and returns io::Result<Vec<Task>> (an alias for
/// Result<Vec<Task>, std::io::Error>).
fn load_tasks(path: &Path) -> io::Result<Vec<Task>> {
    // Guard clause: if tasks.json hasn't been created yet on the first run, return Ok wrapping an
    // empty Vec instead of crashing with a "File not found" error.
    if !path.exists() {
        return Ok(Vec::new());
    }
    // Read the entire file into a String. The ? at the end unwraps the Ok string if reading
    // succeeds, or immediately returns the Err from load_tasks if reading fails.
    let content = fs::read_to_string(path)?;
    // Parse the JSON string into Vec<Task>. Because serde_json::from_str returns a
    // serde_json::Error instead of an io::Error, .map_err(...) converts the error type so the ?
    // operator can return it cleanly.
    let tasks = serde_json::from_str(&content)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    // Wrap the parsed vector in Ok(...) and return it (no semicolon in Rust means
    // "return this expression")
    Ok(tasks)
}

/// Saving tasks to a JSON file.
/// save_tasks borrows a slice of tasks (&[Task])—borrowing a slice instead of &Vec<Task> is
/// idiomatic Rust because it works with vectors, arrays, or sub-slices—and returns io::Result<()>
/// (() is the "unit" type, meaning nothing is returned on success).
fn save_tasks(path: &Path, tasks: &[Task]) -> io::Result<()> {
    // Format the tasks as human-readable, indented JSON (to_string_pretty)
    // and write the string to disk.
    let json = serde_json::to_string_pretty(tasks)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(path, json)
}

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
    use std::env;

    #[test]
    fn test_save_and_load_tasks() {
        // Creates a path inside the OS temp directory (env::temp_dir()), removes any leftover file
        // from a previous run (let _ = ... explicitly ignores the Result in case the file didn't
        // exist), saves two sample Task structs, reads them back, verifies they match with
        // assert_eq!, and cleans up the temp file.
        let temp_path = env::temp_dir().join("rust_cli_test_tasks.json");
        let _ = fs::remove_file(&temp_path);

        let sample_tasks = vec![
            Task {
                done: false,
                description: String::from("Learn clap and serde"),
            },
            Task {
                done: true,
                description: String::from("Set up GitHub Actions"),
            },
        ];

        save_tasks(&temp_path, &sample_tasks).expect("Should save tasks to JSON");
        let loaded = load_tasks(&temp_path).expect("Should load tasks from JSON");

        assert_eq!(sample_tasks, loaded);
        let _ = fs::remove_file(&temp_path);
    }

    #[test]
    fn test_load_missing_file_returns_empty() {
        // Verifies our guard clause in load_tasks by confirming that passing a path that doesn't
        // exist returns Ok(vec![]) rather than an error.
        let missing_path = env::temp_dir().join("non_existent_tasks_file_12345.json");
        let _ = fs::remove_file(&missing_path);

        let loaded = load_tasks(&missing_path).expect("Missing file should return empty Vec");
        assert!(loaded.is_empty());
    }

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
