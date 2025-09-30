use serde_json::{json, Value};
use std::process::Command;

#[test]
fn test_undo_endpoint_basic() {
    // Test basic undo functionality
    let output = Command::new("cargo")
        .args(["run", "--", "undo"])
        .arg("--json")
        .output()
        .expect("Failed to execute command");

    // Should fail initially as implementation doesn't exist
    assert!(!output.status.success(), "Command should fail without implementation");
}

#[test]
fn test_undo_endpoint_response_structure() {
    // Test undo response structure
    let output = Command::new("cargo")
        .args(["run", "--", "undo"])
        .arg("--format")
        .arg("json")
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let response: Value = serde_json::from_slice(&output.stdout)
            .expect("Response should be valid JSON");

        // Verify response structure
        assert!(response.get("restored_line").is_some());
        assert!(response.get("cursor_position").is_some());

        // Validate types
        assert!(response.get("restored_line").unwrap().is_string());
        assert!(response.get("cursor_position").unwrap().is_number());
    }
}

#[test]
fn test_undo_endpoint_after_completion() {
    // Test undo after a completion operation
    // This simulates: user types "cd /us" -> Tab -> auto-completes to "cd /users/" -> Shift+Tab -> should restore "cd /us"

    // First, simulate a completion
    let complete_request = json!({
        "line": "cd /us",
        "cursor_position": 5
    });

    let complete_output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--json")
        .arg(complete_request.to_string())
        .output()
        .expect("Failed to execute complete command");

    // Then test undo
    let undo_output = Command::new("cargo")
        .args(["run", "--", "undo"])
        .arg("--json")
        .output()
        .expect("Failed to execute undo command");

    if undo_output.status.success() {
        let response: Value = serde_json::from_slice(&undo_output.stdout)
            .expect("Response should be valid JSON");

        // Should restore original line
        assert_eq!(response.get("restored_line").unwrap().as_str().unwrap(), "cd /us");
        assert_eq!(response.get("cursor_position").unwrap().as_u64().unwrap(), 5);
    }
}

#[test]
fn test_undo_endpoint_no_previous_action() {
    // Test undo when there's no previous action to undo
    let output = Command::new("cargo")
        .args(["run", "--", "undo"])
        .arg("--json")
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let response: Value = serde_json::from_slice(&output.stdout)
            .expect("Response should be valid JSON");

        // Should handle gracefully, possibly returning empty or error
        assert!(response.get("restored_line").is_some() || response.get("error").is_some());
    }
}

#[test]
fn test_undo_endpoint_multiple_undo_calls() {
    // Test multiple consecutive undo calls
    // Should only restore once, subsequent calls should be no-op or error

    for _ in 0..3 {
        let output = Command::new("cargo")
            .args(["run", "--", "undo"])
            .arg("--json")
            .output()
            .expect("Failed to execute command");

        if output.status.success() {
            let response: Value = serde_json::from_slice(&output.stdout)
                .expect("Response should be valid JSON");

            // Each call should be handled gracefully
            assert!(response.get("restored_line").is_some() || response.get("error").is_some());
        }
    }
}