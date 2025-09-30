use super::selection_state::{SelectionState, SelectionStateError};
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug)]
pub struct CyclingManager {
    sessions: HashMap<String, SelectionState>,
}

#[derive(Error, Debug)]
pub enum CyclingManagerError {
    #[error("Session '{0}' not found")]
    SessionNotFound(String),
    #[error("Selection state error: {0}")]
    SelectionState(#[from] SelectionStateError),
    #[error("Invalid session operation: {0}")]
    InvalidOperation(String),
}

impl CyclingManager {
    pub fn new() -> Self {
        CyclingManager {
            sessions: HashMap::new(),
        }
    }

    pub fn create_session(&mut self, session_id: String, initial_input: String, total_items: usize, total_groups: usize) -> Result<(), CyclingManagerError> {
        let state = SelectionState::new(initial_input, session_id.clone(), total_items, total_groups)?;
        self.sessions.insert(session_id, state);
        Ok(())
    }

    pub fn navigate_next(&mut self, session_id: &str) -> Result<Option<&SelectionState>, CyclingManagerError> {
        let state = self.sessions.get_mut(session_id)
            .ok_or_else(|| CyclingManagerError::SessionNotFound(session_id.to_string()))?;

        // For now, return placeholder - actual navigation logic will be implemented
        state.next_item(0, 0)?;
        Ok(Some(state))
    }

    pub fn navigate_previous(&mut self, session_id: &str) -> Result<Option<&SelectionState>, CyclingManagerError> {
        let state = self.sessions.get_mut(session_id)
            .ok_or_else(|| CyclingManagerError::SessionNotFound(session_id.to_string()))?;

        // For now, return placeholder - actual navigation logic will be implemented
        state.previous_item(0, 0)?;
        Ok(Some(state))
    }

    pub fn undo(&mut self, session_id: &str) -> Result<Option<String>, CyclingManagerError> {
        let state = self.sessions.get(session_id)
            .ok_or_else(|| CyclingManagerError::SessionNotFound(session_id.to_string()))?;

        // Return original input for undo
        Ok(Some(state.original_input.clone()))
    }

    pub fn close_session(&mut self, session_id: &str) -> Result<(), CyclingManagerError> {
        self.sessions.remove(session_id);
        Ok(())
    }
}