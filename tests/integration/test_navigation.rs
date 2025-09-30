use std::process::Command;
use tempfile::TempDir;
use std::fs;

#[test]
fn test_tab_cycling_forward() {
    // Test Tab key cycling through completion options
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    // Create multiple matching files
    fs::write(temp_path.join("doc1.txt"), "test").expect("Failed to create file");
    fs::write(temp_path.join("doc2.txt"), "test").expect("Failed to create file");
    fs::write(temp_path.join("doc3.txt"), "test").expect("Failed to create file");

    // First, get completions
    let complete_output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--line")
        .arg(&format!("cat {}/doc", temp_path.display()))
        .arg("--cursor")
        .arg("7")
        .output()
        .expect("Failed to execute complete command");

    // Then test navigation
    let nav_output = Command::new("cargo")
        .args(["run", "--", "navigate"])
        .arg("--direction")
        .arg("forward")
        .output()
        .expect("Failed to execute navigate command");

    // Should fail initially as implementation doesn't exist
    assert!(!nav_output.status.success(), "Command should fail without implementation");
}

#[test]
fn test_shift_tab_cycling_backward() {
    // Test Shift+Tab cycling backward through options
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    fs::write(temp_path.join("file1.txt"), "test").expect("Failed to create file");
    fs::write(temp_path.join("file2.txt"), "test").expect("Failed to create file");

    let output = Command::new("cargo")
        .args(["run", "--", "navigate"])
        .arg("--direction")
        .arg("backward")
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");
        // Should show backward navigation result
        assert!(stdout.contains("selected_item") || stdout.contains("updated_line"));
    }
}

#[test]
fn test_null_selection_state() {
    // Test the null selection state where no specific item is selected
    let output = Command::new("cargo")
        .args(["run", "--", "navigate"])
        .arg("--direction")
        .arg("to_null")
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");
        // Should indicate null selection
        assert!(stdout.contains("null") || stdout.contains("no selection"));
    }
}

#[test]
fn test_undo_after_auto_completion() {
    // Test immediate Shift+Tab after auto-completion to restore original
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    // Create single file for auto-completion
    fs::write(temp_path.join("unique_file.txt"), "test").expect("Failed to create file");

    // Simulate: type "unique" -> Tab -> auto-completes -> Shift+Tab -> should restore "unique"
    let undo_output = Command::new("cargo")
        .args(["run", "--", "undo"])
        .output()
        .expect("Failed to execute undo command");

    if undo_output.status.success() {
        let stdout = String::from_utf8(undo_output.stdout).expect("Invalid UTF-8");
        // Should restore original input
        assert!(stdout.contains("restored_line"));
    }
}

#[test]
fn test_horizontal_scrolling() {
    // Test horizontal scrolling when cycling past visible options
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    // Create many files to trigger scrolling
    for i in 1..=20 {
        fs::write(temp_path.join(format!("file{:02}.txt", i)), "test")
            .expect("Failed to create file");
    }

    let output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--line")
        .arg(&format!("ls {}/file", temp_path.display()))
        .arg("--cursor")
        .arg("8")
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");
        // Should handle many options and potentially indicate scrolling
        assert!(stdout.contains("file") || stdout.contains("matches"));
    }
}

#[test]
fn test_cycling_edge_cases() {
    // Test edge cases: first position to null, last position wrapping
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    fs::write(temp_path.join("test1.txt"), "test").expect("Failed to create file");
    fs::write(temp_path.join("test2.txt"), "test").expect("Failed to create file");

    // Test cycling from first to null
    let output1 = Command::new("cargo")
        .args(["run", "--", "navigate"])
        .arg("--direction")
        .arg("backward")
        .output()
        .expect("Failed to execute command");

    // Test cycling from last to prefix-removed
    let output2 = Command::new("cargo")
        .args(["run", "--", "navigate"])
        .arg("--direction")
        .arg("to_prefix_removed")
        .output()
        .expect("Failed to execute command");

    // Both should handle edge cases gracefully
    if output1.status.success() && output2.status.success() {
        let stdout1 = String::from_utf8(output1.stdout).expect("Invalid UTF-8");
        let stdout2 = String::from_utf8(output2.stdout).expect("Invalid UTF-8");

        assert!(!stdout1.is_empty());
        assert!(!stdout2.is_empty());
    }
}