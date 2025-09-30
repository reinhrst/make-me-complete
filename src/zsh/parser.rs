use crate::completion::models::CompletionContext;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Invalid cursor position {0}, line length is {1}")]
    InvalidCursorPosition(usize, usize),
    #[error("Failed to parse command line: {0}")]
    ParseFailed(String),
    #[error("Unsupported shell syntax: {0}")]
    UnsupportedSyntax(String),
}

pub fn parse_command_line(line: &str, cursor_position: usize) -> Result<CompletionContext, ParseError> {
    if cursor_position > line.len() {
        return Err(ParseError::InvalidCursorPosition(cursor_position, line.len()));
    }

    // Basic parsing for now - will be enhanced in later phases
    let prefix = &line[..cursor_position];
    let words: Vec<&str> = prefix.split_whitespace().collect();

    let context = if words.is_empty() {
        CompletionContext::Command
    } else if words.len() == 1 && !prefix.ends_with(' ') {
        CompletionContext::Command
    } else {
        CompletionContext::Argument
    };

    Ok(context)
}