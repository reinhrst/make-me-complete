use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompletionContext {
    Command,
    Argument,
    Option,
    File,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionRequest {
    /// Full command line text
    pub line: String,
    /// Current cursor position in line
    pub cursor_position: usize,
    /// Parsing context (command, argument, option)
    pub context: CompletionContext,
    /// Current working directory
    pub working_directory: PathBuf,
    /// Relevant environment variables
    pub environment: HashMap<String, String>,
}

#[derive(Error, Debug)]
pub enum CompletionRequestError {
    #[error("cursor_position ({0}) must be <= line length ({1})")]
    InvalidCursorPosition(usize, usize),
    #[error("Line exceeds maximum length of 8192 characters")]
    LineTooLong,
    #[error("Working directory does not exist: {0}")]
    InvalidWorkingDirectory(String),
    #[error("Line contains invalid UTF-8 characters")]
    InvalidUtf8,
}

impl CompletionRequest {
    pub fn new(
        line: String,
        cursor_position: usize,
        context: Option<CompletionContext>,
        working_directory: Option<PathBuf>,
        environment: Option<HashMap<String, String>>,
    ) -> Result<Self, CompletionRequestError> {
        // Validation: cursor_position must be <= line.len()
        if cursor_position > line.len() {
            return Err(CompletionRequestError::InvalidCursorPosition(
                cursor_position,
                line.len(),
            ));
        }

        // Validation: line must not exceed maximum length
        if line.len() > 8192 {
            return Err(CompletionRequestError::LineTooLong);
        }

        // Validation: line must be valid UTF-8 (String already guarantees this)
        if !line.is_ascii() && !line.chars().all(|c| !c.is_control() || c == '\t') {
            return Err(CompletionRequestError::InvalidUtf8);
        }

        let working_directory = working_directory.unwrap_or_else(|| {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"))
        });

        // Validation: working_directory must exist
        if !working_directory.exists() {
            return Err(CompletionRequestError::InvalidWorkingDirectory(
                working_directory.display().to_string(),
            ));
        }

        let context = context.unwrap_or_else(|| Self::detect_context(&line, cursor_position));

        let environment = environment.unwrap_or_default();

        Ok(CompletionRequest {
            line,
            cursor_position,
            context,
            working_directory,
            environment,
        })
    }

    /// Detect completion context from the line and cursor position
    fn detect_context(line: &str, cursor_position: usize) -> CompletionContext {
        let before_cursor = &line[..cursor_position];
        let words: Vec<&str> = before_cursor.split_whitespace().collect();

        if words.is_empty() {
            return CompletionContext::Command;
        }

        // Simple heuristics for context detection
        let current_word = words.last().map_or("", |v| v);

        if words.len() == 1 {
            CompletionContext::Command
        } else if current_word.starts_with('-') {
            CompletionContext::Option
        } else if current_word.contains('/') || current_word.contains('.') {
            CompletionContext::File
        } else {
            CompletionContext::Argument
        }
    }

    /// Get the current token being completed
    pub fn current_token(&self) -> &str {
        let before_cursor = &self.line[..self.cursor_position];

        // Find the start of the current token
        let token_start = before_cursor
            .rfind(' ')
            .map(|pos| pos + 1)
            .unwrap_or(0);

        &before_cursor[token_start..]
    }

    /// Get the prefix for completion (text before cursor in current token)
    pub fn completion_prefix(&self) -> &str {
        self.current_token()
    }

    /// Get text after cursor (should be preserved during completion)
    pub fn text_after_cursor(&self) -> &str {
        &self.line[self.cursor_position..]
    }

    /// Create a simple completion request for testing
    pub fn simple(line: &str, cursor_position: usize) -> Result<Self, CompletionRequestError> {
        Self::new(
            line.to_string(),
            cursor_position,
            None,
            None,
            None,
        )
    }

    /// Check if this request is for file completion
    pub fn is_file_completion(&self) -> bool {
        matches!(self.context, CompletionContext::File) ||
        self.current_token().contains('/') ||
        self.current_token().contains('.')
    }

    /// Check if this request is for command completion
    pub fn is_command_completion(&self) -> bool {
        matches!(self.context, CompletionContext::Command)
    }

    /// Get the directory to search for file completions
    pub fn completion_directory(&self) -> PathBuf {
        let token = self.current_token();

        if token.contains('/') {
            let path = PathBuf::from(token);
            if let Some(parent) = path.parent() {
                if parent.is_absolute() {
                    parent.to_path_buf()
                } else {
                    self.working_directory.join(parent)
                }
            } else {
                self.working_directory.clone()
            }
        } else {
            self.working_directory.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_creation() {
        let request = CompletionRequest::simple("cd /tmp", 7);

        assert!(request.is_ok());
        let request = request.unwrap();
        assert_eq!(request.line, "cd /tmp");
        assert_eq!(request.cursor_position, 7);
    }

    #[test]
    fn test_invalid_cursor_position() {
        let result = CompletionRequest::simple("test", 10);

        assert!(matches!(
            result,
            Err(CompletionRequestError::InvalidCursorPosition(10, 4))
        ));
    }

    #[test]
    fn test_context_detection() {
        let cases = vec![
            ("git", 3, CompletionContext::Command),
            ("git status", 10, CompletionContext::Argument),
            ("ls --help", 9, CompletionContext::Option),
            ("cat /tmp/file", 12, CompletionContext::File),
        ];

        for (line, cursor, expected_context) in cases {
            let request = CompletionRequest::simple(line, cursor).unwrap();
            assert_eq!(request.context, expected_context, "Failed for: {}", line);
        }
    }

    #[test]
    fn test_current_token() {
        let request = CompletionRequest::simple("cd /usr/bin/py", 14).unwrap();
        assert_eq!(request.current_token(), "/usr/bin/py");

        let request = CompletionRequest::simple("ls -la /tmp", 11).unwrap();
        assert_eq!(request.current_token(), "/tmp");
    }

    #[test]
    fn test_completion_prefix() {
        let request = CompletionRequest::simple("cd /usr/bin/py", 14).unwrap();
        assert_eq!(request.completion_prefix(), "/usr/bin/py");
    }

    #[test]
    fn test_text_after_cursor() {
        let request = CompletionRequest::simple("cd /usr some_text", 7).unwrap();
        assert_eq!(request.text_after_cursor(), " some_text");
    }

    #[test]
    fn test_file_completion_detection() {
        let file_request = CompletionRequest::simple("cat /tmp/file", 13).unwrap();
        assert!(file_request.is_file_completion());

        let command_request = CompletionRequest::simple("git status", 10).unwrap();
        assert!(!command_request.is_file_completion());
    }

    #[test]
    fn test_completion_directory() {
        let request = CompletionRequest::simple("ls /usr/bin/py", 14).unwrap();
        let expected = PathBuf::from("/usr/bin");
        assert_eq!(request.completion_directory(), expected);
    }
}