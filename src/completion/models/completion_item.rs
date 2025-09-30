use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchType {
    CaseSensitive,
    CaseInsensitive,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemType {
    File,
    Directory,
    Command,
    Option,
    Variable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionItem {
    /// The completion text to be inserted
    pub text: String,
    /// Optional description for display
    pub description: Option<String>,
    /// Whether match is case-sensitive or case-insensitive
    pub match_type: MatchType,
    /// Category (file, directory, command, option)
    pub item_type: ItemType,
    /// Formatted text for visual display with highlighting
    pub display_text: String,
}

#[derive(Error, Debug)]
pub enum CompletionItemError {
    #[error("Text cannot be empty")]
    EmptyText,
    #[error("Text cannot contain newline characters")]
    InvalidText,
    #[error("Description cannot contain newline characters")]
    InvalidDescription,
    #[error("Display text contains invalid terminal escape sequences")]
    InvalidDisplayText,
}

impl CompletionItem {
    pub fn new(
        text: String,
        description: Option<String>,
        match_type: MatchType,
        item_type: ItemType,
    ) -> Result<Self, CompletionItemError> {
        // Validation: text must not be empty
        if text.is_empty() {
            return Err(CompletionItemError::EmptyText);
        }

        // Validation: text must not contain newline characters
        if text.contains('\n') {
            return Err(CompletionItemError::InvalidText);
        }

        // Validation: description if present must be single line
        if let Some(ref desc) = description {
            if desc.contains('\n') {
                return Err(CompletionItemError::InvalidDescription);
            }
        }

        // Generate display text with basic highlighting
        let display_text = Self::generate_display_text(&text, &match_type);

        // Validation: display_text must be valid terminal escape sequences
        if !Self::is_valid_display_text(&display_text) {
            return Err(CompletionItemError::InvalidDisplayText);
        }

        Ok(CompletionItem {
            text,
            description,
            match_type,
            item_type,
            display_text,
        })
    }

    /// Generate display text with highlighting for distinguishing letters
    fn generate_display_text(text: &str, match_type: &MatchType) -> String {
        // For now, just return the text as-is
        // TODO: Add bold highlighting for distinguishing letters
        match match_type {
            MatchType::CaseSensitive => format!("\x1b[1m{}\x1b[0m", text), // Bold for case-sensitive
            MatchType::CaseInsensitive => text.to_string(),
        }
    }

    /// Validate that display text contains valid terminal escape sequences
    fn is_valid_display_text(text: &str) -> bool {
        // Basic validation: check for common ANSI escape sequences
        // This is a simplified check - in production, use a proper ANSI parser
        let mut chars = text.chars();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' {
                // ANSI escape sequence
                if chars.next() != Some('[') {
                    return false;
                }
                // Skip to 'm' (end of color sequence) or other valid terminators
                while let Some(next_ch) = chars.next() {
                    if next_ch.is_ascii_alphabetic() {
                        break;
                    }
                }
            } else if ch.is_control() && ch != '\t' {
                // Control characters other than tab are not allowed
                return false;
            }
        }
        true
    }

    /// Get priority for sorting (case-sensitive matches first)
    pub fn sort_priority(&self) -> u8 {
        match self.match_type {
            MatchType::CaseSensitive => 0,
            MatchType::CaseInsensitive => 1,
        }
    }

    /// Check if this item matches a prefix
    pub fn matches_prefix(&self, prefix: &str) -> bool {
        match self.match_type {
            MatchType::CaseSensitive => self.text.starts_with(prefix),
            MatchType::CaseInsensitive => {
                self.text.to_lowercase().starts_with(&prefix.to_lowercase())
            }
        }
    }
}

impl PartialOrd for CompletionItem {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CompletionItem {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Sort by priority first (case-sensitive before case-insensitive)
        self.sort_priority()
            .cmp(&other.sort_priority())
            .then_with(|| self.text.cmp(&other.text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_completion_item_creation() {
        let item = CompletionItem::new(
            "test.txt".to_string(),
            Some("Test file".to_string()),
            MatchType::CaseSensitive,
            ItemType::File,
        );

        assert!(item.is_ok());
        let item = item.unwrap();
        assert_eq!(item.text, "test.txt");
        assert_eq!(item.description, Some("Test file".to_string()));
    }

    #[test]
    fn test_empty_text_validation() {
        let result = CompletionItem::new(
            "".to_string(),
            None,
            MatchType::CaseSensitive,
            ItemType::File,
        );

        assert!(matches!(result, Err(CompletionItemError::EmptyText)));
    }

    #[test]
    fn test_newline_validation() {
        let result = CompletionItem::new(
            "test\nfile".to_string(),
            None,
            MatchType::CaseSensitive,
            ItemType::File,
        );

        assert!(matches!(result, Err(CompletionItemError::InvalidText)));
    }

    #[test]
    fn test_sorting_priority() {
        let case_sensitive = CompletionItem::new(
            "Test".to_string(),
            None,
            MatchType::CaseSensitive,
            ItemType::File,
        ).unwrap();

        let case_insensitive = CompletionItem::new(
            "test".to_string(),
            None,
            MatchType::CaseInsensitive,
            ItemType::File,
        ).unwrap();

        assert!(case_sensitive < case_insensitive);
    }

    #[test]
    fn test_prefix_matching() {
        let item = CompletionItem::new(
            "document.txt".to_string(),
            None,
            MatchType::CaseInsensitive,
            ItemType::File,
        ).unwrap();

        assert!(item.matches_prefix("doc"));
        assert!(item.matches_prefix("DOC"));
        assert!(!item.matches_prefix("file"));
    }
}