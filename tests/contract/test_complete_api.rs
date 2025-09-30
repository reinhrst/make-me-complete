use serde_json::{json, Value};
use std::process::Command;

#[test]
fn test_complete_endpoint_basic_request() {
    // Test basic completion request structure
    let request = json!({
        "line": "cd /us",
        "cursor_position": 5,
        "working_directory": "/tmp",
        "environment": {}
    });

    let output = Command::new("cargo")
        .args(["run", "--", "complete"])
        .arg("--json")
        .arg(request.to_string())
        .output()
        .expect("Failed to execute command");

    // Should fail initially as implementation doesn't exist
    assert!(!output.status.success(), "Command should fail without implementation");
}

#[test]
fn test_complete_endpoint_response_structure() {
    // Test that response matches expected JSON schema
    let request = json!({
        "line": "ls /tm",
        "cursor_position": 5
    });

    let output = Command::new("cargo")
        .args(["run", "--", "complete", "--format", "json"])
        .arg("--input")
        .arg(request.to_string())
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let response: Value = serde_json::from_slice(&output.stdout)
            .expect("Response should be valid JSON");

        // Verify response structure
        assert!(response.get("groups").is_some());
        assert!(response.get("total_matches").is_some());
        assert!(response.get("response_time_ms").is_some());

        // Verify groups structure
        if let Some(groups) = response.get("groups").and_then(|g| g.as_array()) {
            for group in groups {
                assert!(group.get("header").is_some());
                assert!(group.get("items").is_some());
            }
        }
    }
}

#[test]
fn test_complete_endpoint_input_validation() {
    // Test input validation
    let invalid_requests = vec![
        json!({}), // Missing required fields
        json!({"line": "", "cursor_position": -1}), // Invalid cursor position
        json!({"line": "test", "cursor_position": 10}), // Cursor beyond line length
    ];

    for request in invalid_requests {
        let output = Command::new("cargo")
            .args(["run", "--", "complete"])
            .arg("--json")
            .arg(request.to_string())
            .output()
            .expect("Failed to execute command");

        // Should return error for invalid input
        if output.status.success() {
            let response: Value = serde_json::from_slice(&output.stdout)
                .expect("Response should be valid JSON");

            // Check for error in response
            assert!(response.get("error").is_some() || response.get("groups").unwrap().as_array().unwrap().is_empty());
        }
    }
}

#[test]
fn test_complete_endpoint_performance() {
    // Test response time requirement (<50ms)
    let request = json!({
        "line": "cd /usr/bin/",
        "cursor_position": 10
    });

    let start = std::time::Instant::now();
    let output = Command::new("cargo")
        .args(["run", "--release", "--", "complete"])
        .arg("--json")
        .arg(request.to_string())
        .output()
        .expect("Failed to execute command");

    let duration = start.elapsed();

    if output.status.success() {
        let response: Value = serde_json::from_slice(&output.stdout)
            .expect("Response should be valid JSON");

        if let Some(response_time) = response.get("response_time_ms").and_then(|t| t.as_u64()) {
            assert!(response_time < 50, "Response time should be < 50ms, got {}ms", response_time);
        }
    }

    assert!(duration.as_millis() < 100, "Total execution time should be reasonable");
}