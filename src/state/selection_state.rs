use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SelectionMode {
    /// No selection, showing common prefix only
    Null,
    /// Specific item selected
    Item,
    /// Prefix removed state (intermediate state during cycling)
    PrefixRemoved,
    /// Selection closed, no longer active
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionState {
    /// Current selection mode
    pub mode: SelectionMode,
    /// Index of currently selected item (global across all groups)
    pub selected_index: Option<usize>,
    /// Which group contains the selected item
    pub group_index: usize,
    /// Range of visible items for horizontal scrolling
    pub visible_range: (usize, usize),
    /// Original command line for undo functionality
    pub original_input: String,
    /// Session ID for state management
    pub session_id: String,
}

#[derive(Error, Debug)]
pub enum SelectionStateError {
    #[error("selected_index ({0}) is out of range (max: {1})")]
    IndexOutOfRange(usize, usize),
    #[error("group_index ({0}) is out of range (max: {1})")]
    GroupIndexOutOfRange(usize, usize),
    #[error("visible_range ({0}, {1}) is invalid")]
    InvalidVisibleRange(usize, usize),
    #[error("Invalid state transition from {0:?} to {1:?}")]
    InvalidTransition(SelectionMode, SelectionMode),
}

impl SelectionState {
    pub fn new(
        original_input: String,
        session_id: String,
        total_items: usize,
        _total_groups: usize,
    ) -> Result<Self, SelectionStateError> {
        // Validation: visible_range must be within bounds
        let visible_range = if total_items > 0 {
            (0, total_items.min(10)) // Show up to 10 items initially
        } else {
            (0, 0)
        };

        if visible_range.0 > visible_range.1 {
            return Err(SelectionStateError::InvalidVisibleRange(
                visible_range.0,
                visible_range.1,
            ));
        }

        Ok(SelectionState {
            mode: SelectionMode::Null,
            selected_index: None,
            group_index: 0,
            visible_range,
            original_input,
            session_id,
        })
    }

    /// Transition to a new selection mode
    pub fn transition_to(&mut self, new_mode: SelectionMode) -> Result<(), SelectionStateError> {
        // Validate state transitions
        match (&self.mode, &new_mode) {
            // Valid transitions
            (SelectionMode::Null, SelectionMode::Item) => {},
            (SelectionMode::Item, SelectionMode::Item) => {},
            (SelectionMode::Item, SelectionMode::Null) => {},
            (SelectionMode::Item, SelectionMode::PrefixRemoved) => {},
            (SelectionMode::PrefixRemoved, SelectionMode::Null) => {},
            (SelectionMode::PrefixRemoved, SelectionMode::Item) => {},
            (_, SelectionMode::Closed) => {}, // Can always close
            (SelectionMode::Closed, _) => {
                return Err(SelectionStateError::InvalidTransition(
                    self.mode.clone(),
                    new_mode,
                ));
            },
            _ => {
                return Err(SelectionStateError::InvalidTransition(
                    self.mode.clone(),
                    new_mode,
                ));
            }
        }

        self.mode = new_mode;

        // Reset selected_index when transitioning to Null or PrefixRemoved
        match self.mode {
            SelectionMode::Null | SelectionMode::PrefixRemoved | SelectionMode::Closed => {
                self.selected_index = None;
            }
            SelectionMode::Item => {
                // Keep existing selected_index or set to 0
                if self.selected_index.is_none() {
                    self.selected_index = Some(0);
                }
            }
        }

        Ok(())
    }

    /// Select a specific item by index
    pub fn select_item(
        &mut self,
        index: usize,
        total_items: usize,
        _total_groups: usize,
    ) -> Result<(), SelectionStateError> {
        // Validation: index must be valid
        if index >= total_items {
            return Err(SelectionStateError::IndexOutOfRange(index, total_items));
        }

        // Calculate which group contains this item
        // This is a simplified calculation - in practice, we'd need group sizes
        let group_index = 0; // Simplified for now

        self.selected_index = Some(index);
        self.group_index = group_index;
        self.transition_to(SelectionMode::Item)?;

        // Update visible range if needed
        self.update_visible_range(index, total_items);

        Ok(())
    }

    /// Update visible range for horizontal scrolling
    fn update_visible_range(&mut self, selected_index: usize, total_items: usize) {
        let window_size = 10; // Number of visible items

        if total_items <= window_size {
            self.visible_range = (0, total_items);
            return;
        }

        let (start, end) = self.visible_range;
        let window_size = end - start;

        // Check if selected item is outside visible range
        if selected_index < start {
            // Scroll left
            self.visible_range = (selected_index, selected_index + window_size);
        } else if selected_index >= end {
            // Scroll right
            self.visible_range = (selected_index - window_size + 1, selected_index + 1);
        }

        // Ensure we don't exceed bounds
        if self.visible_range.1 > total_items {
            let diff = self.visible_range.1 - total_items;
            self.visible_range.0 = self.visible_range.0.saturating_sub(diff);
            self.visible_range.1 = total_items;
        }
    }

    /// Move to next item
    pub fn next_item(&mut self, total_items: usize, total_groups: usize) -> Result<bool, SelectionStateError> {
        if total_items == 0 {
            return Ok(false);
        }

        match self.mode {
            SelectionMode::Null => {
                self.select_item(0, total_items, total_groups)?;
                Ok(true)
            }
            SelectionMode::Item => {
                if let Some(current_index) = self.selected_index {
                    let next_index = current_index + 1;
                    if next_index >= total_items {
                        // Cycle to prefix-removed state
                        self.transition_to(SelectionMode::PrefixRemoved)?;
                        Ok(true)
                    } else {
                        self.select_item(next_index, total_items, total_groups)?;
                        Ok(true)
                    }
                } else {
                    self.select_item(0, total_items, total_groups)?;
                    Ok(true)
                }
            }
            SelectionMode::PrefixRemoved => {
                self.transition_to(SelectionMode::Null)?;
                Ok(true)
            }
            SelectionMode::Closed => Ok(false),
        }
    }

    /// Move to previous item
    pub fn previous_item(&mut self, total_items: usize, total_groups: usize) -> Result<bool, SelectionStateError> {
        if total_items == 0 {
            return Ok(false);
        }

        match self.mode {
            SelectionMode::Null => {
                self.transition_to(SelectionMode::PrefixRemoved)?;
                Ok(true)
            }
            SelectionMode::Item => {
                if let Some(current_index) = self.selected_index {
                    if current_index == 0 {
                        // Cycle to null state
                        self.transition_to(SelectionMode::Null)?;
                        Ok(true)
                    } else {
                        self.select_item(current_index - 1, total_items, total_groups)?;
                        Ok(true)
                    }
                } else {
                    self.transition_to(SelectionMode::Null)?;
                    Ok(true)
                }
            }
            SelectionMode::PrefixRemoved => {
                // Go to last item
                self.select_item(total_items - 1, total_items, total_groups)?;
                Ok(true)
            }
            SelectionMode::Closed => Ok(false),
        }
    }

    /// Close the selection (any non-tab key pressed)
    pub fn close(&mut self) -> Result<(), SelectionStateError> {
        self.transition_to(SelectionMode::Closed)
    }

    /// Check if scrolling is needed for current selection
    pub fn needs_scrolling(&self, total_items: usize) -> bool {
        total_items > (self.visible_range.1 - self.visible_range.0)
    }

    /// Get the currently selected item index (if any)
    pub fn current_selection(&self) -> Option<usize> {
        match self.mode {
            SelectionMode::Item => self.selected_index,
            _ => None,
        }
    }

    /// Check if we're in null selection state
    pub fn is_null_selection(&self) -> bool {
        matches!(self.mode, SelectionMode::Null)
    }

    /// Check if we're in prefix-removed state
    pub fn is_prefix_removed(&self) -> bool {
        matches!(self.mode, SelectionMode::PrefixRemoved)
    }

    /// Check if selection is closed
    pub fn is_closed(&self) -> bool {
        matches!(self.mode, SelectionMode::Closed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_creation() {
        let state = SelectionState::new(
            "cd /tmp".to_string(),
            "session-1".to_string(),
            5,
            2,
        );

        assert!(state.is_ok());
        let state = state.unwrap();
        assert_eq!(state.mode, SelectionMode::Null);
        assert_eq!(state.original_input, "cd /tmp");
    }

    #[test]
    fn test_item_selection() {
        let mut state = SelectionState::new(
            "test".to_string(),
            "session-1".to_string(),
            5,
            2,
        ).unwrap();

        let result = state.select_item(2, 5, 2);
        assert!(result.is_ok());
        assert_eq!(state.mode, SelectionMode::Item);
        assert_eq!(state.selected_index, Some(2));
    }

    #[test]
    fn test_navigation() {
        let mut state = SelectionState::new(
            "test".to_string(),
            "session-1".to_string(),
            3,
            1,
        ).unwrap();

        // Start in null, move to first item
        assert!(state.next_item(3, 1).unwrap());
        assert_eq!(state.current_selection(), Some(0));

        // Move to second item
        assert!(state.next_item(3, 1).unwrap());
        assert_eq!(state.current_selection(), Some(1));

        // Move to third item
        assert!(state.next_item(3, 1).unwrap());
        assert_eq!(state.current_selection(), Some(2));

        // Move past end to prefix-removed
        assert!(state.next_item(3, 1).unwrap());
        assert!(state.is_prefix_removed());
    }

    #[test]
    fn test_backward_navigation() {
        let mut state = SelectionState::new(
            "test".to_string(),
            "session-1".to_string(),
            3,
            1,
        ).unwrap();

        state.select_item(1, 3, 1).unwrap();

        // Move backward
        assert!(state.previous_item(3, 1).unwrap());
        assert_eq!(state.current_selection(), Some(0));

        // Move to null from first item
        assert!(state.previous_item(3, 1).unwrap());
        assert!(state.is_null_selection());
    }

    #[test]
    fn test_state_transitions() {
        let mut state = SelectionState::new(
            "test".to_string(),
            "session-1".to_string(),
            3,
            1,
        ).unwrap();

        // Valid transitions
        assert!(state.transition_to(SelectionMode::Item).is_ok());
        assert!(state.transition_to(SelectionMode::Null).is_ok());
        assert!(state.transition_to(SelectionMode::PrefixRemoved).is_ok());
        assert!(state.transition_to(SelectionMode::Closed).is_ok());

        // Invalid transition from closed
        assert!(state.transition_to(SelectionMode::Item).is_err());
    }

    #[test]
    fn test_visible_range_scrolling() {
        let mut state = SelectionState::new(
            "test".to_string(),
            "session-1".to_string(),
            20, // Many items
            1,
        ).unwrap();

        // Select item near end to trigger scrolling
        state.select_item(15, 20, 1).unwrap();

        // Should have adjusted visible range
        assert!(state.visible_range.0 > 0);
        assert!(state.needs_scrolling(20));
    }
}