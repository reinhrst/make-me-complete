use super::CompletionItem;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionGroup {
    /// Group display name (e.g., "Files", "Commands")
    pub header: String,
    /// Completion items in this group
    pub items: Vec<CompletionItem>,
    /// Maximum lines to show (default: 3)
    pub max_display_lines: usize,
    /// Priority for group display ordering
    pub sort_order: u8,
}

#[derive(Error, Debug)]
pub enum CompletionGroupError {
    #[error("Header cannot be empty")]
    EmptyHeader,
    #[error("Group must contain at least one item")]
    EmptyItems,
    #[error("max_display_lines must be between 1 and 10")]
    InvalidDisplayLines,
}

impl CompletionGroup {
    pub fn new(
        header: String,
        mut items: Vec<CompletionItem>,
        max_display_lines: Option<usize>,
        sort_order: u8,
    ) -> Result<Self, CompletionGroupError> {
        // Validation: header must not be empty
        if header.is_empty() {
            return Err(CompletionGroupError::EmptyHeader);
        }

        // Validation: items must contain at least one item
        if items.is_empty() {
            return Err(CompletionGroupError::EmptyItems);
        }

        let max_display_lines = max_display_lines.unwrap_or(3);

        // Validation: max_display_lines must be between 1 and 10
        if !(1..=10).contains(&max_display_lines) {
            return Err(CompletionGroupError::InvalidDisplayLines);
        }

        // Sort items within group: case-sensitive matches first
        items.sort();

        Ok(CompletionGroup {
            header,
            items,
            max_display_lines,
            sort_order,
        })
    }

    /// Get the number of items in this group
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Check if the group is empty
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Get items that match a specific prefix
    pub fn filter_by_prefix(&self, prefix: &str) -> Vec<&CompletionItem> {
        self.items
            .iter()
            .filter(|item| item.matches_prefix(prefix))
            .collect()
    }

    /// Get the display items (limited by max_display_lines)
    pub fn display_items(&self) -> &[CompletionItem] {
        let max_items = self.max_display_lines * 3; // Assume 3 columns
        if self.items.len() <= max_items {
            &self.items
        } else {
            &self.items[..max_items]
        }
    }

    /// Get the common prefix shared by all items in this group
    pub fn common_prefix(&self) -> Option<String> {
        if self.items.is_empty() {
            return None;
        }

        let first = &self.items[0].text;
        let mut prefix = first.clone();

        for item in &self.items[1..] {
            while !item.text.starts_with(&prefix) && !prefix.is_empty() {
                prefix.pop();
            }
            if prefix.is_empty() {
                return None;
            }
        }

        if prefix.is_empty() || prefix == *first {
            None
        } else {
            Some(prefix)
        }
    }

    /// Create a group for files
    pub fn files(items: Vec<CompletionItem>) -> Result<Self, CompletionGroupError> {
        Self::new("Files".to_string(), items, None, 0)
    }

    /// Create a group for directories
    pub fn directories(items: Vec<CompletionItem>) -> Result<Self, CompletionGroupError> {
        Self::new("Directories".to_string(), items, None, 1)
    }

    /// Create a group for commands
    pub fn commands(items: Vec<CompletionItem>) -> Result<Self, CompletionGroupError> {
        Self::new("Commands".to_string(), items, None, 2)
    }

    /// Create a group for options
    pub fn options(items: Vec<CompletionItem>) -> Result<Self, CompletionGroupError> {
        Self::new("Options".to_string(), items, None, 3)
    }
}

impl PartialOrd for CompletionGroup {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CompletionGroup {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.sort_order.cmp(&other.sort_order)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::completion::models::{ItemType, MatchType};

    fn create_test_item(text: &str, match_type: MatchType) -> CompletionItem {
        CompletionItem::new(
            text.to_string(),
            None,
            match_type,
            ItemType::File,
        ).unwrap()
    }

    #[test]
    fn test_group_creation() {
        let items = vec![
            create_test_item("file1.txt", MatchType::CaseSensitive),
            create_test_item("file2.txt", MatchType::CaseInsensitive),
        ];

        let group = CompletionGroup::new(
            "Test Files".to_string(),
            items,
            Some(2),
            0,
        );

        assert!(group.is_ok());
        let group = group.unwrap();
        assert_eq!(group.header, "Test Files");
        assert_eq!(group.len(), 2);
        assert_eq!(group.max_display_lines, 2);
    }

    #[test]
    fn test_empty_header_validation() {
        let items = vec![create_test_item("test.txt", MatchType::CaseSensitive)];

        let result = CompletionGroup::new(
            "".to_string(),
            items,
            None,
            0,
        );

        assert!(matches!(result, Err(CompletionGroupError::EmptyHeader)));
    }

    #[test]
    fn test_empty_items_validation() {
        let result = CompletionGroup::new(
            "Test".to_string(),
            vec![],
            None,
            0,
        );

        assert!(matches!(result, Err(CompletionGroupError::EmptyItems)));
    }

    #[test]
    fn test_sorting_within_group() {
        let items = vec![
            create_test_item("File", MatchType::CaseInsensitive),
            create_test_item("file", MatchType::CaseSensitive),
        ];

        let group = CompletionGroup::new("Test".to_string(), items, None, 0).unwrap();

        // Case-sensitive should come first
        assert_eq!(group.items[0].text, "file");
        assert_eq!(group.items[1].text, "File");
    }

    #[test]
    fn test_common_prefix() {
        let items = vec![
            create_test_item("document1.txt", MatchType::CaseSensitive),
            create_test_item("document2.txt", MatchType::CaseSensitive),
            create_test_item("document3.txt", MatchType::CaseSensitive),
        ];

        let group = CompletionGroup::new("Docs".to_string(), items, None, 0).unwrap();
        let prefix = group.common_prefix();

        assert_eq!(prefix, Some("document".to_string()));
    }

    #[test]
    fn test_filter_by_prefix() {
        let items = vec![
            create_test_item("document.txt", MatchType::CaseSensitive),
            create_test_item("file.txt", MatchType::CaseSensitive),
            create_test_item("docs.txt", MatchType::CaseSensitive),
        ];

        let group = CompletionGroup::new("Files".to_string(), items, None, 0).unwrap();
        let filtered = group.filter_by_prefix("doc");

        assert_eq!(filtered.len(), 2); // document.txt and docs.txt
    }
}