/// Serde library for serializing and deserializing data structures
/// Provides the `Deserialize` and `Serialize` traits for converting Rust data structures to and from JSON.
use serde::{Deserialize, Serialize};

/// Attaches four traits automatically: Serialize, Deserialize, Debug, and PartialEq
#[derive(Serialize, Deserialize, Debug, PartialEq)]
/// Define the fields of a single task: a boolean (true/false) for completion status and an owned String for the task text.
pub struct Task {
    pub(crate) done: bool,
    pub(crate) description: String,
}

impl Task {
    pub fn new(description: String) -> Self {
        Self {
            done: false,
            description,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_task_is_incomplete() {
        let task = Task::new(String::from("Learn Rust modules"));
        assert!(!task.done);
        assert_eq!(task.description, "Learn Rust modules");
    }
}
