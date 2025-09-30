use super::{CompletionGroup, CompletionItem};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionResponse {
    /// Grouped completion items
    pub groups: Vec<CompletionGroup>,
    /// Shared prefix for all completions
    pub common_prefix: Option<String>,
    /// Status or error message
    pub status_message: Option<String>,
    /// Total number of completion items
    pub total_matches: usize,
    /// Processing time for performance monitoring
    pub response_time_ms: u64,
}

#[derive(Error, Debug)]
pub enum CompletionResponseError {
    #[error("total_matches ({0}) does not equal sum of items in groups ({1})")]
    InconsistentCount(usize, usize),
    #[error("common_prefix is not a prefix of all completion items")]
    InvalidCommonPrefix,
    #[error("response_time_ms ({0}) exceeds maximum allowed time of 50ms")]
    ResponseTimeTooSlow(u64),
}

impl CompletionResponse {
    pub fn new(
        mut groups: Vec<CompletionGroup>,
        common_prefix: Option<String>,
        status_message: Option<String>,
        response_time_ms: u64,
    ) -> Result<Self, CompletionResponseError> {
        // Sort groups by their sort order
        groups.sort();

        // Calculate total matches
        let total_matches = groups.iter().map(|g| g.len()).sum();

        // Validation: total_matches must equal sum of items across all groups
        let actual_count: usize = groups.iter().map(|g| g.len()).sum();
        if total_matches != actual_count {
            return Err(CompletionResponseError::InconsistentCount(
                total_matches,
                actual_count,
            ));
        }

        // Validation: common_prefix if present must be prefix of all completion items
        if let Some(ref prefix) = common_prefix {
            for group in &groups {
                for item in &group.items {
                    if !item.text.starts_with(prefix) {
                        return Err(CompletionResponseError::InvalidCommonPrefix);
                    }
                }
            }
        }

        // Validation: response_time_ms should be < 50ms for interactive performance
        if response_time_ms > 50 {
            return Err(CompletionResponseError::ResponseTimeTooSlow(response_time_ms));
        }

        Ok(CompletionResponse {
            groups,
            common_prefix,
            status_message,
            total_matches,
            response_time_ms,
        })
    }

    /// Create an empty response
    pub fn empty(response_time_ms: u64) -> Self {
        CompletionResponse {
            groups: Vec::new(),
            common_prefix: None,
            status_message: Some("No matches found".to_string()),
            total_matches: 0,
            response_time_ms,
        }
    }

    /// Create a response with error message
    pub fn error(message: String, response_time_ms: u64) -> Self {
        CompletionResponse {
            groups: Vec::new(),
            common_prefix: None,
            status_message: Some(message),
            total_matches: 0,
            response_time_ms,
        }
    }

    /// Get all completion items across all groups
    pub fn all_items(&self) -> Vec<&CompletionItem> {
        self.groups
            .iter()
            .flat_map(|group| group.items.iter())
            .collect()
    }

    /// Get the number of groups
    pub fn group_count(&self) -> usize {
        self.groups.len()
    }

    /// Check if there are any completions
    pub fn has_completions(&self) -> bool {
        self.total_matches > 0
    }

    /// Check if there's only one completion (auto-completion candidate)
    pub fn is_single_completion(&self) -> bool {
        self.total_matches == 1
    }

    /// Get the single completion item if there's only one
    pub fn single_completion(&self) -> Option<&CompletionItem> {
        if self.is_single_completion() {
            self.all_items().into_iter().next()
        } else {
            None
        }
    }

    /// Calculate the overall common prefix across all groups
    pub fn calculate_common_prefix(&self) -> Option<String> {
        if let Some(ref existing_prefix) = self.common_prefix {
            return Some(existing_prefix.clone());
        }

        let all_items = self.all_items();
        if all_items.is_empty() {
            return None;
        }

        let first_text = &all_items[0].text;
        let mut prefix = first_text.clone();

        for item in &all_items[1..] {
            while !item.text.starts_with(&prefix) && !prefix.is_empty() {
                prefix.pop();
            }
            if prefix.is_empty() {
                return None;
            }
        }

        if prefix.is_empty() || prefix == *first_text {
            None
        } else {
            Some(prefix)
        }
    }

    /// Create a response for successful completion
    pub fn success(
        groups: Vec<CompletionGroup>,
        response_time_ms: u64,
    ) -> Result<Self, CompletionResponseError> {
        let common_prefix = Self::calculate_common_prefix_for_groups(&groups);

        Self::new(groups, common_prefix, None, response_time_ms)
    }

    /// Helper to calculate common prefix for groups
    fn calculate_common_prefix_for_groups(groups: &[CompletionGroup]) -> Option<String> {
        let all_texts: Vec<&str> = groups
            .iter()
            .flat_map(|group| group.items.iter())
            .map(|item| item.text.as_str())
            .collect();

        if all_texts.is_empty() {
            return None;
        }

        let first = all_texts[0];
        let mut prefix = first.to_string();

        for text in &all_texts[1..] {
            while !text.starts_with(&prefix) && !prefix.is_empty() {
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

    /// Get status message for display
    pub fn display_message(&self) -> String {
        if let Some(ref message) = self.status_message {
            message.clone()
        } else if self.total_matches == 0 {
            "No matches".to_string()
        } else if self.total_matches == 1 {
            "1 match".to_string()
        } else {
            format!("{} matches", self.total_matches)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::completion::models::{ItemType, MatchType};

    fn create_test_item(text: &str) -> CompletionItem {
        CompletionItem::new(
            text.to_string(),
            None,
            MatchType::CaseSensitive,
            ItemType::File,
        ).unwrap()
    }

    fn create_test_group(header: &str, items: Vec<CompletionItem>) -> CompletionGroup {
        CompletionGroup::new(header.to_string(), items, None, 0).unwrap()
    }

    #[test]
    fn test_response_creation() {
        let items = vec![
            create_test_item("file1.txt"),
            create_test_item("file2.txt"),
        ];
        let group = create_test_group("Files", items);

        let response = CompletionResponse::new(
            vec![group],
            Some("file".to_string()),
            None,
            25,
        );

        assert!(response.is_ok());
        let response = response.unwrap();
        assert_eq!(response.total_matches, 2);
        assert_eq!(response.common_prefix, Some("file".to_string()));
    }

    #[test]
    fn test_empty_response() {
        let response = CompletionResponse::empty(30);

        assert_eq!(response.total_matches, 0);
        assert!(response.status_message.is_some());
        assert!(!response.has_completions());
    }

    #[test]
    fn test_single_completion() {
        let items = vec![create_test_item("unique_file.txt")];
        let group = create_test_group("Files", items);

        let response = CompletionResponse::success(vec![group], 20).unwrap();

        assert!(response.is_single_completion());
        assert_eq!(response.single_completion().unwrap().text, "unique_file.txt");
    }

    #[test]
    fn test_common_prefix_calculation() {
        let items = vec![
            create_test_item("document1.txt"),
            create_test_item("document2.txt"),
            create_test_item("document3.txt"),
        ];
        let group = create_test_group("Files", items);

        let response = CompletionResponse::success(vec![group], 25).unwrap();
        let prefix = response.calculate_common_prefix();

        assert_eq!(prefix, Some("document".to_string()));
    }

    #[test]
    fn test_response_time_validation() {
        let items = vec![create_test_item("test.txt")];
        let group = create_test_group("Files", items);

        let result = CompletionResponse::new(
            vec![group],
            None,
            None,
            100, // Too slow
        );

        assert!(matches!(
            result,
            Err(CompletionResponseError::ResponseTimeTooSlow(100))
        ));
    }

    #[test]
    fn test_invalid_common_prefix() {
        let items = vec![
            create_test_item("apple.txt"),
            create_test_item("banana.txt"),
        ];
        let group = create_test_group("Files", items);

        let result = CompletionResponse::new(
            vec![group],
            Some("common".to_string()), // Not actually common
            None,
            25,
        );

        assert!(matches!(
            result,
            Err(CompletionResponseError::InvalidCommonPrefix)
        ));
    }

    #[test]
    fn test_display_message() {
        let empty_response = CompletionResponse::empty(25);
        assert_eq!(empty_response.display_message(), "No matches found");

        let items = vec![create_test_item("test.txt")];
        let group = create_test_group("Files", items);
        let single_response = CompletionResponse::success(vec![group], 25).unwrap();
        assert_eq!(single_response.display_message(), "1 match");
    }
}