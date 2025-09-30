use crate::state::CyclingManager;
use clap::Args;
use serde_json;
use std::io;
use std::time::Instant;
use thiserror::Error;

#[derive(Args)]
pub struct NavigateArgs {
    /// Session ID for state management
    #[arg(long)]
    pub session_id: String,

    /// Navigation direction (next, previous)
    #[arg(long)]
    pub direction: String,

    /// Output format (json or text)
    #[arg(long, default_value = "json")]
    pub format: String,

    /// Enable debug output
    #[arg(long)]
    pub debug: bool,
}

#[derive(Error, Debug)]
pub enum NavigateError {
    #[error("Invalid session ID '{0}', must be alphanumeric and 1-64 characters")]
    InvalidSessionId(String),
    #[error("Invalid direction '{0}', must be 'next' or 'previous'")]
    InvalidDirection(String),
    #[error("Invalid format '{0}', must be 'json' or 'text'")]
    InvalidFormat(String),
    #[error("Session '{0}' not found")]
    SessionNotFound(String),
    #[error("Navigation failed: {0}")]
    NavigationFailed(String),
    #[error("JSON serialization error: {0}")]
    JsonSerialization(#[from] serde_json::Error),
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
}

impl NavigateArgs {
    /// Validate input arguments
    pub fn validate(&self) -> Result<(), NavigateError> {
        // Validate session ID
        if self.session_id.is_empty() || self.session_id.len() > 64 {
            return Err(NavigateError::InvalidSessionId(self.session_id.clone()));
        }

        if !self.session_id.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            return Err(NavigateError::InvalidSessionId(self.session_id.clone()));
        }

        // Validate direction
        match self.direction.as_str() {
            "next" | "previous" => {},
            _ => return Err(NavigateError::InvalidDirection(self.direction.clone())),
        }

        // Validate format
        match self.format.as_str() {
            "json" | "text" => {},
            _ => return Err(NavigateError::InvalidFormat(self.format.clone())),
        }

        Ok(())
    }
}

pub fn handle_navigate(args: NavigateArgs) -> Result<(), NavigateError> {
    let start_time = Instant::now();

    // Validate input
    args.validate()?;

    if args.debug {
        eprintln!("Navigate command: session_id='{}', direction='{}'",
                 args.session_id, args.direction);
    }

    // Get cycling manager instance
    let mut cycling_manager = CyclingManager::new();

    // Perform navigation
    let result = match args.direction.as_str() {
        "next" => cycling_manager.navigate_next(&args.session_id),
        "previous" => cycling_manager.navigate_previous(&args.session_id),
        _ => unreachable!(), // Already validated
    };

    let navigation_result = match result {
        Ok(Some(new_state)) => {
            if args.debug {
                eprintln!("Navigation successful: {:?}", new_state.mode);
            }
            serde_json::json!({
                "success": true,
                "session_id": args.session_id,
                "selection_state": new_state,
                "response_time_ms": start_time.elapsed().as_millis()
            })
        },
        Ok(None) => {
            if args.debug {
                eprintln!("Navigation reached end of cycle");
            }
            serde_json::json!({
                "success": true,
                "session_id": args.session_id,
                "end_of_cycle": true,
                "response_time_ms": start_time.elapsed().as_millis()
            })
        },
        Err(e) => {
            if args.debug {
                eprintln!("Navigation error: {}", e);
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
            let json = serde_json::to_string(&navigation_result)?;
            println!("{}", json);
        },
        "text" => {
            if navigation_result["success"].as_bool().unwrap_or(false) {
                if navigation_result.get("end_of_cycle").is_some() {
                    println!("End of cycle reached");
                } else {
                    println!("Navigation successful");
                }
            } else {
                println!("Navigation failed: {}",
                        navigation_result["error"].as_str().unwrap_or("Unknown error"));
            }
        },
        _ => unreachable!(), // Already validated
    }

    if args.debug {
        eprintln!("Navigation took: {}ms", start_time.elapsed().as_millis());
    }

    Ok(())
}