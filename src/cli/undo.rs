use crate::state::CyclingManager;
use clap::Args;
use serde_json;
use std::io;
use std::time::Instant;
use thiserror::Error;

#[derive(Args)]
pub struct UndoArgs {
    /// Session ID for state management
    #[arg(long)]
    pub session_id: String,

    /// Output format (json or text)
    #[arg(long, default_value = "json")]
    pub format: String,

    /// Enable debug output
    #[arg(long)]
    pub debug: bool,
}

#[derive(Error, Debug)]
pub enum UndoError {
    #[error("Invalid session ID '{0}', must be alphanumeric and 1-64 characters")]
    InvalidSessionId(String),
    #[error("Invalid format '{0}', must be 'json' or 'text'")]
    InvalidFormat(String),
    #[error("Session '{0}' not found")]
    SessionNotFound(String),
    #[error("No undo state available for session '{0}'")]
    NoUndoState(String),
    #[error("Undo operation failed: {0}")]
    UndoFailed(String),
    #[error("JSON serialization error: {0}")]
    JsonSerialization(#[from] serde_json::Error),
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
}

impl UndoArgs {
    /// Validate input arguments
    pub fn validate(&self) -> Result<(), UndoError> {
        // Validate session ID
        if self.session_id.is_empty() || self.session_id.len() > 64 {
            return Err(UndoError::InvalidSessionId(self.session_id.clone()));
        }

        if !self.session_id.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            return Err(UndoError::InvalidSessionId(self.session_id.clone()));
        }

        // Validate format
        match self.format.as_str() {
            "json" | "text" => {},
            _ => return Err(UndoError::InvalidFormat(self.format.clone())),
        }

        Ok(())
    }
}

pub fn handle_undo(args: UndoArgs) -> Result<(), UndoError> {
    let start_time = Instant::now();

    // Validate input
    args.validate()?;

    if args.debug {
        eprintln!("Undo command: session_id='{}'", args.session_id);
    }

    // Get cycling manager instance
    let mut cycling_manager = CyclingManager::new();

    // Perform undo operation
    let result = cycling_manager.undo(&args.session_id);

    let undo_result = match result {
        Ok(Some(original_input)) => {
            if args.debug {
                eprintln!("Undo successful: restored to '{}'", original_input);
            }
            serde_json::json!({
                "success": true,
                "session_id": args.session_id,
                "original_input": original_input,
                "response_time_ms": start_time.elapsed().as_millis()
            })
        },
        Ok(None) => {
            if args.debug {
                eprintln!("No undo state available for session");
            }
            serde_json::json!({
                "success": false,
                "error": format!("No undo state available for session '{}'", args.session_id),
                "session_id": args.session_id,
                "response_time_ms": start_time.elapsed().as_millis()
            })
        },
        Err(e) => {
            if args.debug {
                eprintln!("Undo error: {}", e);
            }
            serde_json::json!({
                "success": false,
                "error": e.to_string(),
                "session_id": args.session_id,
                "response_time_ms": start_time.elapsed().as_millis()
            })
        }
    };

    // Output response
    match args.format.as_str() {
        "json" => {
            let json = serde_json::to_string(&undo_result)?;
            println!("{}", json);
        },
        "text" => {
            if undo_result["success"].as_bool().unwrap_or(false) {
                if let Some(original) = undo_result["original_input"].as_str() {
                    println!("Restored: {}", original);
                } else {
                    println!("Undo successful");
                }
            } else {
                println!("Undo failed: {}",
                        undo_result["error"].as_str().unwrap_or("Unknown error"));
            }
        },
        _ => unreachable!(), // Already validated
    }

    if args.debug {
        eprintln!("Undo took: {}ms", start_time.elapsed().as_millis());
    }

    Ok(())
}