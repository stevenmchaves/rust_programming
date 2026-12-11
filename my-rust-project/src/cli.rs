/// Brings external macros from external crates into scope
/// Parser macro from the clap crate used to define the CLI structure
/// Subcommand macro from the clap crate used to define subcommands for the CLI
use clap::{Parser, Subcommand};

/// Procedural macro that automatically generates all the argument-parsing code for the Cli struct at compile time.
#[derive(Parser)]
/// Sets metadata that appears when a user runs your program with --help
#[command(name = "tasks", about = "A simple Rust CLI task manager")]
/// Define the top-level Cli struct.
/// The #[command(subcommand)] attribute tells clap to expect a subcommand (add, list, or done) rather than a simple flag.
pub struct Cli {
    #[command(subcommand)]
    pub(crate) command: Commands,
}

#[derive(Subcommand)]
/// Define the Commands enum representing the possible subcommands for the CLI.
/// Each variant corresponds to a subcommand: Add, List, or Done.
pub enum Commands {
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
