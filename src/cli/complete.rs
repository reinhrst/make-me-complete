use crate::completion::models::{CompletionRequest, CompletionResponse};
use crate::completion::engine::CompletionEngine;
use crate::zsh::parser::parse_command_line;
use crate::logging::Logger;
use clap::Args;
use serde_json;
use std::io;
use std::time::Instant;
use thiserror::Error;

#[derive(Args)]
pub struct CompleteArgs {
    /// Command line to complete
    #[arg(long)]
    pub line: String,

    /// Cursor position in the line
    #[arg(long)]
    pub cursor: usize,

    /// Output format (json or text)
    #[arg(long, default_value = "json")]
    pub format: String,

    /// Maximum number of results
    #[arg(long, default_value = "50")]
    pub limit: usize,

    /// Enable debug output
    #[arg(long)]
    pub debug: bool,
}

#[derive(Error, Debug)]
pub enum CompleteError {
    #[error("Invalid cursor position {0}, line length is {1}")]
    InvalidCursorPosition(usize, usize),
    #[error("Line exceeds maximum length of {0} characters")]
    LineTooLong(usize),
    #[error("Invalid format '{0}', must be 'json' or 'text'")]
    InvalidFormat(String),
    #[error("Limit {0} exceeds maximum of {1}")]
    LimitTooHigh(usize, usize),
    #[error("Line contains invalid UTF-8 sequences")]
    InvalidEncoding,
    #[error("Line contains control characters")]
    ControlCharacters,
    #[error("Completion engine error: {0}")]
    CompletionEngine(#[from] Box<dyn std::error::Error + Send + Sync>),
    #[error("JSON serialization error: {0}")]
    JsonSerialization(#[from] serde_json::Error),
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
}

const MAX_LINE_LENGTH: usize = 8192;
const MAX_LIMIT: usize = 1000;

impl CompleteArgs {
    /// Validate and sanitize input arguments
    pub fn validate(&self) -> Result<(), CompleteError> {
        // Validate line length
        if self.line.len() > MAX_LINE_LENGTH {
            return Err(CompleteError::LineTooLong(MAX_LINE_LENGTH));
        }

        // Validate cursor position
        if self.cursor > self.line.len() {
            return Err(CompleteError::InvalidCursorPosition(self.cursor, self.line.len()));
        }

        // Validate format
        match self.format.as_str() {
            "json" | "text" => {},
            _ => return Err(CompleteError::InvalidFormat(self.format.clone())),
        }

        // Validate limit
        if self.limit > MAX_LIMIT {
            return Err(CompleteError::LimitTooHigh(self.limit, MAX_LIMIT));
        }

        // Check for valid UTF-8
        if !self.line.is_ascii() && self.line.chars().any(|c| c.is_control() && c != '\t') {
            return Err(CompleteError::ControlCharacters);
        }

        Ok(())
    }

    /// Sanitize the input line by removing/replacing problematic characters
    pub fn sanitize_line(&self) -> String {
        self.line
            .chars()
            .filter(|c| !c.is_control() || *c == '\t')
            .collect::<String>()
            .trim_end()
            .to_string()
    }
}

pub fn handle_complete(args: CompleteArgs) -> Result<(), CompleteError> {
    let start_time = Instant::now();
    let logger = Logger::new(args.debug).unwrap_or_else(|_| Logger::new(false).unwrap());

    // Validate input with logging
    if let Err(e) = args.validate() {
        logger.error(&format!("Input validation failed: {}", e));
        return output_fallback_response(&args, &logger, start_time, "validation error");
    }

    logger.debug(&format!("Complete command: line='{}', cursor={}, format={}",
                         args.line, args.cursor, args.format));

    // Sanitize input
    let sanitized_line = args.sanitize_line();
    let cursor_pos = args.cursor.min(sanitized_line.len());

    // Parse command line context with fallback
    let parsed_context = match parse_command_line(&sanitized_line, cursor_pos) {
        Ok(context) => context,
        Err(e) => {
            logger.log_error_with_fallback("Command line parsing", &e.to_string());
            return output_fallback_response(&args, &logger, start_time, "parse error");
        }
    };

    // Create completion request with fallback
    let request = match CompletionRequest::new(
        sanitized_line,
        cursor_pos,
        Some(parsed_context),
        Some(std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("/"))),
        Some(std::env::vars().collect()),
    ) {
        Ok(req) => req,
        Err(e) => {
            logger.log_error_with_fallback("Request creation", &e.to_string());
            return output_fallback_response(&args, &logger, start_time, "request error");
        }
    };

    // Initialize completion engine with timeout protection
    let engine = CompletionEngine::new();

    // Get completions with comprehensive error handling
    let response = match engine.complete(&request) {
        Ok(mut resp) => {
            // Apply limit
            for group in &mut resp.groups {
                if group.items.len() > args.limit {
                    group.items.truncate(args.limit);
                }
            }
            resp
        },
        Err(e) => {
            logger.log_error_with_fallback("Completion engine", &e.to_string());
            return output_fallback_response(&args, &logger, start_time, "engine error");
        }
    };

    // Record performance metrics
    let duration_ms = start_time.elapsed().as_millis() as u64;
    logger.log_performance("Completion", duration_ms);

    // Output response with error handling
    let output_result = match args.format.as_str() {
        "json" => {
            match serde_json::to_string(&response) {
                Ok(json) => {
                    println!("{}", json);
                    Ok(())
                }
                Err(e) => {
                    logger.error(&format!("JSON serialization failed: {}", e));
                    output_fallback_response(&args, &logger, start_time, "serialization error")
                }
            }
        },
        "text" => {
            match output_text_response(&response, args.debug) {
                Ok(_) => Ok(()),
                Err(e) => {
                    logger.error(&format!("Text output failed: {}", e));
                    output_fallback_response(&args, &logger, start_time, "output error")
                }
            }
        },
        _ => unreachable!(), // Already validated
    };

    logger.debug(&format!("Completion completed in {}ms", duration_ms));
    output_result
}

fn output_fallback_response(
    args: &CompleteArgs,
    logger: &Logger,
    start_time: Instant,
    error_type: &str,
) -> Result<(), CompleteError> {
    let duration_ms = start_time.elapsed().as_millis() as u64;

    logger.warn(&format!("Using fallback response due to: {}", error_type));

    // Create a graceful fallback response that indicates ZSH should use default completion
    let fallback_response = match args.format.as_str() {
        "json" => {
            let response = serde_json::json!({
                "success": false,
                "fallback": true,
                "error_type": error_type,
                "message": "Use default ZSH completion",
                "response_time_ms": duration_ms
            });
            serde_json::to_string(&response)?
        },
        _ => "# FALLBACK: Use default ZSH completion".to_string(),
    };

    println!("{}", fallback_response);
    Ok(())
}

fn output_empty_response(args: &CompleteArgs, start_time: Instant) -> Result<(), CompleteError> {
    let response = CompletionResponse::empty(start_time.elapsed().as_millis() as u64);

    match args.format.as_str() {
        "json" => {
            let json = serde_json::to_string(&response)?;
            println!("{}", json);
        },
        "text" => {
            println!("No matches found");
        },
        _ => unreachable!(),
    }

    Ok(())
}

fn output_text_response(response: &CompletionResponse, debug: bool) -> Result<(), io::Error> {
    if response.total_matches == 0 {
        println!("No matches found");
        return Ok(());
    }

    if debug {
        println!("# {} matches ({}ms)", response.total_matches, response.response_time_ms);
    }

    for group in &response.groups {
        if !group.header.is_empty() && response.groups.len() > 1 {
            println!("## {}", group.header);
        }

        for item in &group.items {
            if let Some(ref desc) = item.description {
                println!("{}\t{}", item.text, desc);
            } else {
                println!("{}", item.text);
            }
        }
    }

    Ok(())
}