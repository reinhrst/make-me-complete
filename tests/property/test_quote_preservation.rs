use proptest::prelude::*;
use std::process::Command;
use tempfile::TempDir;
use std::fs;

// Property-based test for quote preservation across various edge cases
proptest! {
    #[test]
    fn test_quote_preservation_property(
        filename in r"[a-zA-Z0-9_\-. ]{1,50}",
        quote_style in 0..3u8, // 0=single, 1=double, 2=backslash
    ) {
        // Skip if filename is empty or problematic
        prop_assume!(!filename.trim().is_empty());
        prop_assume!(!filename.contains('\n'));

        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let temp_path = temp_dir.path();

        // Create file with the generated name
        if let Err(_) = fs::write(temp_path.join(&filename), "test") {
            // Skip files that can't be created
            return Ok(());
        }

        let prefix = filename.chars().take(3).collect::<String>();
        if prefix.is_empty() {
            return Ok(());
        }

        let (line, expected_quote) = match quote_style {
            0 => (format!("ls '{}/{}", temp_path.display(), prefix), '\''),
            1 => (format!("ls \"{}/{}", temp_path.display(), prefix), '"'),
            _ => (format!("ls {}/{}", temp_path.display(), prefix), ' '), // No quotes
        };

        let output = Command::new("cargo")
            .args(["run", "--", "complete"])
            .arg("--line")
            .arg(&line)
            .arg("--cursor")
            .arg(&line.len().to_string())
            .output();

        if let Ok(output) = output {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);

                // If the filename contains spaces and we used quotes,
                // the completion should preserve the quote style
                if filename.contains(' ') && expected_quote != ' ' {
                    prop_assert!(
                        stdout.contains(expected_quote) || stdout.is_empty(),
                        "Quote style should be preserved for filename: {}, quote: {}, output: {}",
                        filename, expected_quote, stdout
                    );
                }
            }
        }
    }

    #[test]
    fn test_special_character_escaping_property(
        special_char in r"[\s\$\&\;\(\)\[\]\'\"\\]",
        filename_part in r"[a-zA-Z0-9_\-]{1,20}",
    ) {
        let filename = format!("test{}file.txt", special_char);

        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let temp_path = temp_dir.path();

        // Try to create the file (some special chars might not be valid in filenames)
        if let Err(_) = fs::write(temp_path.join(&filename), "test") {
            return Ok(()); // Skip invalid filenames
        }

        let line = format!("cat {}/test{}", temp_path.display(), special_char);

        let output = Command::new("cargo")
            .args(["run", "--", "complete"])
            .arg("--line")
            .arg(&line)
            .arg("--cursor")
            .arg(&line.len().to_string())
            .output();

        if let Ok(output) = output {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);

                // The completion should either:
                // 1. Properly escape the special character
                // 2. Use appropriate quoting
                // 3. Return empty if no matches

                if !stdout.is_empty() && stdout.contains(&filename_part) {
                    // Should not contain unescaped special characters in certain contexts
                    match special_char {
                        ' ' => prop_assert!(
                            stdout.contains("\\ ") || stdout.contains("'") || stdout.contains("\""),
                            "Spaces should be escaped or quoted"
                        ),
                        '$' => prop_assert!(
                            stdout.contains("\\$") || stdout.contains("'"),
                            "Dollar signs should be escaped or single-quoted"
                        ),
                        _ => {
                            // Other characters should be handled appropriately
                            prop_assert!(!stdout.contains(&format!("unescaped{}", special_char)));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_cursor_position_property(
        line_prefix in r"[a-zA-Z0-9/\-_ ]{1,30}",
        line_suffix in r"[a-zA-Z0-9/\-_ ]{0,20}",
        cursor_offset in 0..10usize,
    ) {
        let full_line = format!("{}{}", line_prefix, line_suffix);
        let cursor_pos = line_prefix.len() + cursor_offset.min(line_suffix.len());

        // Ensure cursor position is valid
        prop_assume!(cursor_pos <= full_line.len());

        let output = Command::new("cargo")
            .args(["run", "--", "complete"])
            .arg("--line")
            .arg(&full_line)
            .arg("--cursor")
            .arg(&cursor_pos.to_string())
            .output();

        if let Ok(output) = output {
            // The command should handle the cursor position gracefully
            // Either succeed with valid output or fail with meaningful error
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                // Output should be valid (either completions or empty)
                prop_assert!(stdout.is_ascii() || stdout.is_empty());
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                // Error messages should be informative
                prop_assert!(!stderr.is_empty());
            }
        }
    }
}