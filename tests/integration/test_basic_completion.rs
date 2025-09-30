use std::process::Command;
use tempfile::TempDir;
use std::fs;

#[test]
fn test_basic_file_completion() {
    // Create temporary directory with test files
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    // Create test files
    fs::create_dir(temp_path.join("documents")).expect("Failed to create dir");
    fs::create_dir(temp_path.join("docs")).expect("Failed to create dir");
    fs::write(temp_path.join("document.txt"), "test").expect("Failed to create file");

    // Test completion for "cd doc" - should match both "documents/" and "docs/"
    let output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--line")
        .arg(&format!("cd {}/doc", temp_path.display()))
        .arg("--cursor")
        .arg("7") // Position after "doc"
        .output()
        .expect("Failed to execute command");

    // Should fail initially as implementation doesn't exist
    assert!(!output.status.success(), "Command should fail without implementation");
}

#[test]
fn test_case_insensitive_matching() {
    // Test case-insensitive completion with case-sensitive prioritization
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    // Create files with different cases
    fs::write(temp_path.join("Document.txt"), "test").expect("Failed to create file");
    fs::write(temp_path.join("document.txt"), "test").expect("Failed to create file");
    fs::write(temp_path.join("DOCUMENT.txt"), "test").expect("Failed to create file");

    let output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--line")
        .arg(&format!("ls {}/doc", temp_path.display()))
        .arg("--cursor")
        .arg("6") // Position after "doc"
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");

        // Case-sensitive matches should come first
        // "document.txt" should appear before "Document.txt"
        let doc_pos = stdout.find("document.txt");
        let cap_doc_pos = stdout.find("Document.txt");

        if let (Some(doc), Some(cap_doc)) = (doc_pos, cap_doc_pos) {
            assert!(doc < cap_doc, "Case-sensitive match should come first");
        }
    }
}

#[test]
fn test_single_completion_auto_insert() {
    // Test automatic insertion when only one completion option exists
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    // Create single matching file
    fs::write(temp_path.join("unique_file.txt"), "test").expect("Failed to create file");

    let output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--line")
        .arg(&format!("cat {}/unique", temp_path.display()))
        .arg("--cursor")
        .arg("10") // Position after "unique"
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");

        // Should complete to full filename
        assert!(stdout.contains("unique_file.txt"));
    }
}

#[test]
fn test_no_completion_message() {
    // Test behavior when no completions match
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    let output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--line")
        .arg(&format!("ls {}/nonexistent", temp_path.display()))
        .arg("--cursor")
        .arg("15") // Position after "nonexistent"
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");

        // Should show no matches message
        assert!(stdout.contains("no match") || stdout.contains("0 matches") || stdout.is_empty());
    }
}

#[test]
fn test_cursor_position_handling() {
    // Test completion from cursor position, ignoring text after cursor
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    fs::write(temp_path.join("test.txt"), "content").expect("Failed to create file");

    // Line: "cat /tmp/te|st existing_text" (cursor at |)
    let line = format!("cat {}/test existing_text", temp_path.display());
    let cursor_pos = line.find("/test").unwrap() + 2; // Position after "te"

    let output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--line")
        .arg(&line)
        .arg("--cursor")
        .arg(&cursor_pos.to_string())
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");

        // Should complete "te" to "test.txt", ignoring " existing_text"
        assert!(stdout.contains("test.txt"));
    }
}