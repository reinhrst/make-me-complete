use crate::state::{SelectionState, CyclingManager};
use crate::logging::Logger;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SessionError {
    #[error("Session '{0}' not found")]
    SessionNotFound(String),
    #[error("Session '{0}' has expired")]
    SessionExpired(String),
    #[error("Invalid session operation: {0}")]
    InvalidOperation(String),
    #[error("Cache error: {0}")]
    CacheError(String),
}

#[derive(Debug, Clone)]
pub struct SessionMetrics {
    pub created_at: Instant,
    pub last_accessed: Instant,
    pub request_count: usize,
    pub total_response_time_ms: u64,
    pub error_count: usize,
}

impl SessionMetrics {
    pub fn new() -> Self {
        let now = Instant::now();
        SessionMetrics {
            created_at: now,
            last_accessed: now,
            request_count: 0,
            total_response_time_ms: 0,
            error_count: 0,
        }
    }

    pub fn record_request(&mut self, response_time_ms: u64, is_error: bool) {
        self.last_accessed = Instant::now();
        self.request_count += 1;
        self.total_response_time_ms += response_time_ms;

        if is_error {
            self.error_count += 1;
        }
    }

    pub fn average_response_time(&self) -> f64 {
        if self.request_count > 0 {
            self.total_response_time_ms as f64 / self.request_count as f64
        } else {
            0.0
        }
    }

    pub fn is_expired(&self, max_age: Duration) -> bool {
        self.last_accessed.elapsed() > max_age
    }
}

#[derive(Debug)]
pub struct CachedResponse {
    pub response: String,
    pub created_at: Instant,
    pub hit_count: usize,
}

impl CachedResponse {
    pub fn new(response: String) -> Self {
        CachedResponse {
            response,
            created_at: Instant::now(),
            hit_count: 0,
        }
    }

    pub fn is_fresh(&self, max_age: Duration) -> bool {
        self.created_at.elapsed() < max_age
    }
}

pub struct SessionManager {
    cycling_manager: CyclingManager,
    metrics: HashMap<String, SessionMetrics>,
    cache: HashMap<String, CachedResponse>,
    logger: Logger,
    session_timeout: Duration,
    cache_timeout: Duration,
}

impl SessionManager {
    pub fn new(debug: bool) -> Result<Self, SessionError> {
        let logger = Logger::new(debug)
            .map_err(|e| SessionError::CacheError(e.to_string()))?;

        Ok(SessionManager {
            cycling_manager: CyclingManager::new(),
            metrics: HashMap::new(),
            cache: HashMap::new(),
            logger,
            session_timeout: Duration::from_secs(300), // 5 minutes
            cache_timeout: Duration::from_secs(60),     // 1 minute
        })
    }

    pub fn create_session(
        &mut self,
        session_id: String,
        initial_input: String,
        total_items: usize,
        total_groups: usize,
    ) -> Result<(), SessionError> {
        self.logger.debug(&format!("Creating session: {}", session_id));

        // Clean up expired sessions first
        self.cleanup_expired_sessions();

        // Create the session state
        self.cycling_manager
            .create_session(session_id.clone(), initial_input, total_items, total_groups)
            .map_err(|e| SessionError::InvalidOperation(e.to_string()))?;

        // Initialize metrics
        self.metrics.insert(session_id.clone(), SessionMetrics::new());

        self.logger.info(&format!("Session created successfully: {}", session_id));
        Ok(())
    }

    pub fn get_cached_response(&mut self, cache_key: &str) -> Option<String> {
        if let Some(cached) = self.cache.get_mut(cache_key) {
            if cached.is_fresh(self.cache_timeout) {
                cached.hit_count += 1;
                self.logger.debug(&format!("Cache hit for key: {}", cache_key));
                return Some(cached.response.clone());
            } else {
                self.cache.remove(cache_key);
                self.logger.debug(&format!("Cache expired for key: {}", cache_key));
            }
        }
        None
    }

    pub fn cache_response(&mut self, cache_key: String, response: String) {
        // Limit cache size
        if self.cache.len() > 100 {
            self.cleanup_cache();
        }

        self.cache.insert(cache_key.clone(), CachedResponse::new(response));
        self.logger.debug(&format!("Cached response for key: {}", cache_key));
    }

    pub fn record_session_activity(
        &mut self,
        session_id: &str,
        response_time_ms: u64,
        is_error: bool,
    ) {
        if let Some(metrics) = self.metrics.get_mut(session_id) {
            metrics.record_request(response_time_ms, is_error);

            // Log performance warnings
            if response_time_ms > 50 {
                self.logger.warn(&format!(
                    "Slow response for session {}: {}ms",
                    session_id, response_time_ms
                ));
            }

            // Log error rates
            let error_rate = metrics.error_count as f64 / metrics.request_count as f64;
            if error_rate > 0.1 && metrics.request_count >= 10 {
                self.logger.warn(&format!(
                    "High error rate for session {}: {:.2}%",
                    session_id, error_rate * 100.0
                ));
            }
        }
    }

    pub fn navigate_session(
        &mut self,
        session_id: &str,
        direction: &str,
    ) -> Result<Option<&SelectionState>, SessionError> {
        self.validate_session(session_id)?;

        let result = match direction {
            "next" => self.cycling_manager.navigate_next(session_id),
            "previous" => self.cycling_manager.navigate_previous(session_id),
            _ => return Err(SessionError::InvalidOperation(format!("Invalid direction: {}", direction))),
        };

        result.map_err(|e| SessionError::InvalidOperation(e.to_string()))
    }

    pub fn undo_session(&mut self, session_id: &str) -> Result<Option<String>, SessionError> {
        self.validate_session(session_id)?;

        self.cycling_manager
            .undo(session_id)
            .map_err(|e| SessionError::InvalidOperation(e.to_string()))
    }

    pub fn close_session(&mut self, session_id: &str) -> Result<(), SessionError> {
        self.logger.debug(&format!("Closing session: {}", session_id));

        self.cycling_manager.close_session(session_id)
            .map_err(|e| SessionError::InvalidOperation(e.to_string()))?;

        // Log session metrics before removal
        if let Some(metrics) = self.metrics.get(session_id) {
            self.logger.info(&format!(
                "Session {} completed: {} requests, avg response: {:.2}ms, errors: {}",
                session_id,
                metrics.request_count,
                metrics.average_response_time(),
                metrics.error_count
            ));
        }

        self.metrics.remove(session_id);
        Ok(())
    }

    fn validate_session(&self, session_id: &str) -> Result<(), SessionError> {
        if let Some(metrics) = self.metrics.get(session_id) {
            if metrics.is_expired(self.session_timeout) {
                return Err(SessionError::SessionExpired(session_id.to_string()));
            }
        } else {
            return Err(SessionError::SessionNotFound(session_id.to_string()));
        }
        Ok(())
    }

    fn cleanup_expired_sessions(&mut self) {
        let expired_sessions: Vec<String> = self
            .metrics
            .iter()
            .filter(|(_, metrics)| metrics.is_expired(self.session_timeout))
            .map(|(id, _)| id.clone())
            .collect();

        for session_id in expired_sessions {
            self.logger.debug(&format!("Cleaning up expired session: {}", session_id));
            let _ = self.close_session(&session_id);
        }
    }

    fn cleanup_cache(&mut self) {
        let cache_keys: Vec<String> = self.cache.keys().cloned().collect();
        let mut removed_count = 0;

        // Remove expired entries first
        for key in &cache_keys {
            if let Some(cached) = self.cache.get(key) {
                if !cached.is_fresh(self.cache_timeout) {
                    self.cache.remove(key);
                    removed_count += 1;
                }
            }
        }

        // If still too many, remove least used
        if self.cache.len() > 50 {
            let mut entries: Vec<_> = self.cache.iter().map(|(k, v)| (k.clone(), v.hit_count)).collect();
            entries.sort_by_key(|(_, hit_count)| *hit_count);

            let remove_count = self.cache.len() - 50;
            let keys_to_remove: Vec<String> = entries.iter().take(remove_count).map(|(k, _)| k.clone()).collect();

            for key in keys_to_remove {
                self.cache.remove(&key);
                removed_count += 1;
            }
        }

        if removed_count > 0 {
            self.logger.debug(&format!("Cleaned up {} cache entries", removed_count));
        }
    }

    pub fn get_session_metrics(&self, session_id: &str) -> Option<&SessionMetrics> {
        self.metrics.get(session_id)
    }

    pub fn get_global_metrics(&self) -> (usize, usize, f64) {
        let total_sessions = self.metrics.len();
        let total_requests: usize = self.metrics.values().map(|m| m.request_count).sum();
        let avg_response_time: f64 = if total_requests > 0 {
            let total_time: u64 = self.metrics.values().map(|m| m.total_response_time_ms).sum();
            total_time as f64 / total_requests as f64
        } else {
            0.0
        };

        (total_sessions, total_requests, avg_response_time)
    }
}