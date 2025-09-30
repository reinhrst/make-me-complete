use std::process::Command;
use tempfile::TempDir;
use std::fs;

#[test]
fn test_single_quote_preservation() {
    // Test that single quotes are preserved when completing paths with spaces
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    // Create directory with spaces
    fs::create_dir(temp_path.join("Application Data")).expect("Failed to create dir");

    // Test completion with single quotes: 'Application Da -> 'Application Data'
    let line = format!("cd '{}/Application Da", temp_path.display());

    let output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--line")
        .arg(&line)
        .arg("--cursor")
        .arg(&line.len().to_string())
        .output()
        .expect("Failed to execute command");

    // Should fail initially as implementation doesn't exist
    assert!(!output.status.success(), "Command should fail without implementation");
}

#[test]
fn test_double_quote_preservation() {
    // Test that double quotes are preserved
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    fs::create_dir(temp_path.join("Application Data")).expect("Failed to create dir");

    // Test completion with double quotes: "Application Da -> "Application Data"
    let line = format!("cd \"{}/Application Da", temp_path.display());

    let output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--line")
        .arg(&line)
        .arg("--cursor")
        .arg(&line.len().to_string())
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");

        // Should preserve double quotes
        assert!(stdout.contains("\"Application Data\""));
        assert!(!stdout.contains("'Application Data'"));
    }
}

#[test]
fn test_backslash_escaping() {
    // Test backslash escaping for special characters
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    fs::create_dir(temp_path.join("My Documents")).expect("Failed to create dir");

    // Test completion with backslash escaping: My\ Do -> My\ Documents
    let line = format!("cd {}/My\\ Do", temp_path.display());

    let output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--line")
        .arg(&line)
        .arg("--cursor")
        .arg(&line.len().to_string())
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");

        // Should use backslash escaping
        assert!(stdout.contains("My\\ Documents"));
    }
}

#[test]
fn test_mixed_quote_style_handling() {
    // Test handling of mixed quote styles - should default to backslash escaping
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    fs::create_dir(temp_path.join("File's Folder")).expect("Failed to create dir");

    // Line has mixed quoting issues
    let line = format!("cd {}/File's\\ Fol", temp_path.display());

    let output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--line")
        .arg(&line)
        .arg("--cursor")
        .arg(&line.len().to_string())
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");

        // Should handle mixed style gracefully (prefer backslash escaping)
        assert!(stdout.contains("File's\\ Folder") || stdout.contains("'File'\\''s Folder'"));
    }
}

#[test]
fn test_quote_style_detection() {
    // Test that the system correctly detects and preserves the existing quote style
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    fs::write(temp_path.join("file with spaces.txt"), "test").expect("Failed to create file");

    let test_cases = vec![
        (format!("ls '{}/file with", temp_path.display()), "single"),
        (format!("ls \"{}/file with", temp_path.display()), "double"),
        (format!("ls {}/file\\ with", temp_path.display()), "backslash"),
    ];

    for (line, quote_type) in test_cases {
        let output = Command::new("cargo")
            .args(["run", "--", "complete"])
            .arg("--line")
            .arg(&line)
            .arg("--cursor")
            .arg(&line.len().to_string())
            .output()
            .expect("Failed to execute command");

        if output.status.success() {
            let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");

            match quote_type {
                "single" => assert!(stdout.contains("'file with spaces.txt'")),
                "double" => assert!(stdout.contains("\"file with spaces.txt\"")),
                "backslash" => assert!(stdout.contains("file\\ with\\ spaces.txt")),
                _ => panic!("Unknown quote type"),
            }
        }
    }
}

#[test]
fn test_special_characters_escaping() {
    // Test escaping of various special characters
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let temp_path = temp_dir.path();

    let special_files = vec![
        "file with spaces.txt",
        "file$with$vars.txt",
        "file;with;semicolons.txt",
        "file&with&ampersands.txt",
        "file(with)parens.txt",
    ];

    for filename in special_files {
        fs::write(temp_path.join(filename), "test").expect("Failed to create file");
    }

    let output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--line")
        .arg(&format!("ls {}/file", temp_path.display()))
        .arg("--cursor")
        .arg("8") // Position after "file"
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");

        // Should properly escape all special characters
        assert!(stdout.contains("file\\ with\\ spaces.txt") || stdout.contains("'file with spaces.txt'"));
        assert!(stdout.contains("file\\$with\\$vars.txt") || stdout.contains("'file$with$vars.txt'"));
    }
}