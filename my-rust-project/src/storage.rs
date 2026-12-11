use crate::task::Task;

/// std library for file system operations, input/output, and path handling
/// Provides the `fs`, `io`, and `Path` modules for file system operations, input/output, and path handling.
/// Provides the main entry point for the CLI task manager application.
/// Default path as a `Path` object for the default file for storing tasks in JSON format
use std::fs;
use std::io;
use std::path::Path;

/// Loading and parsing a JSON file containing tasks.
/// Returns an empty vector if the file does not exist.
/// Takes a borrowed file path (&Path) and returns io::Result<Vec<Task>> (an alias for
/// Result<Vec<Task>, std::io::Error>).
pub fn load_tasks(path: &Path) -> io::Result<Vec<Task>> {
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
pub fn save_tasks(path: &Path, tasks: &[Task]) -> io::Result<()> {
    // Format the tasks as human-readable, indented JSON (to_string_pretty)
    // and write the string to disk.
    let json = serde_json::to_string_pretty(tasks)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(path, json)
}

#[cfg(test)]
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
}
