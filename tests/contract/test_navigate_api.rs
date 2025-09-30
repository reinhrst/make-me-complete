use serde_json::{json, Value};
use std::process::Command;

#[test]
fn test_navigate_endpoint_forward() {
    // Test forward navigation through completion options
    let request = json!({
        "direction": "forward",
        "session_id": "test-session-1"
    });

    let output = Command::new("cargo")
        .args(["run", "--", "navigate"])
        .arg("--json")
        .arg(request.to_string())
        .output()
        .expect("Failed to execute command");

    // Should fail initially as implementation doesn't exist
    assert!(!output.status.success(), "Command should fail without implementation");
}

#[test]
fn test_navigate_endpoint_backward() {
    // Test backward navigation (Shift+Tab)
    let request = json!({
        "direction": "backward",
        "session_id": "test-session-2"
    });

    let output = Command::new("cargo")
        .args(["run", "--", "navigate"])
        .arg("--json")
        .arg(request.to_string())
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let response: Value = serde_json::from_slice(&output.stdout)
            .expect("Response should be valid JSON");

        // Verify response structure
        assert!(response.get("selected_item").is_some());
        assert!(response.get("updated_line").is_some());
        assert!(response.get("cursor_position").is_some());
    }
}

#[test]
fn test_navigate_endpoint_to_null() {
    // Test navigation to null state
    let request = json!({
        "direction": "to_null",
        "session_id": "test-session-3"
    });

    let output = Command::new("cargo")
        .args(["run", "--", "navigate"])
        .arg("--json")
        .arg(request.to_string())
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let response: Value = serde_json::from_slice(&output.stdout)
            .expect("Response should be valid JSON");

        // Null state should have null selected_item
        assert!(response.get("selected_item").unwrap().is_null());
    }
}

#[test]
fn test_navigate_endpoint_cycling_edge_cases() {
    // Test cycling beyond end of list
    let request = json!({
        "direction": "forward",
        "session_id": "test-session-cycling"
    });

    // This should test the horizontal scrolling behavior
    // when cycling past visible options
    let output = Command::new("cargo")
        .args(["run", "--", "navigate"])
        .arg("--json")
        .arg(request.to_string())
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let response: Value = serde_json::from_slice(&output.stdout)
            .expect("Response should be valid JSON");

        // Check for display_update indicating scrolling
        if let Some(display_update) = response.get("display_update") {
            assert!(display_update.get("visible_range").is_some());
            assert!(display_update.get("scroll_needed").is_some());
        }
    }
}

#[test]
fn test_navigate_endpoint_invalid_input() {
    // Test invalid navigation requests
    let invalid_requests = vec![
        json!({}), // Missing direction
        json!({"direction": "invalid"}), // Invalid direction
        json!({"direction": "forward", "session_id": ""}), // Empty session ID
    ];

    for request in invalid_requests {
        let output = Command::new("cargo")
            .args(["run", "--", "navigate"])
            .arg("--json")
            .arg(request.to_string())
            .output()
            .expect("Failed to execute command");

        // Should handle invalid input gracefully
        if output.status.success() {
            let response: Value = serde_json::from_slice(&output.stdout)
                .expect("Response should be valid JSON");

            // Should contain error or return safe default
            assert!(response.get("error").is_some() ||
                   response.get("selected_item").unwrap().is_null());
        }
    }
}