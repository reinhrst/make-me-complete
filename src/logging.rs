use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum LoggingError {
    #[error("Failed to create log directory: {0}")]
    CreateDirectoryFailed(#[from] std::io::Error),
    #[error("Log file path is invalid")]
    InvalidPath,
}

pub struct Logger {
    log_file: Option<PathBuf>,
    debug_enabled: bool,
}

impl Logger {
    pub fn new(debug: bool) -> Result<Self, LoggingError> {
        let log_file = if debug {
            let log_dir = dirs::cache_dir()
                .unwrap_or_else(|| PathBuf::from("/tmp"))
                .join("zsh-tab-completer");

            std::fs::create_dir_all(&log_dir)?;
            Some(log_dir.join("debug.log"))
        } else {
            None
        };

        Ok(Logger {
            log_file,
            debug_enabled: debug,
        })
    }

    pub fn debug(&self, message: &str) {
        if self.debug_enabled {
            eprintln!("[DEBUG] {}", message);
            self.write_to_file("DEBUG", message);
        }
    }

    pub fn info(&self, message: &str) {
        if self.debug_enabled {
            eprintln!("[INFO] {}", message);
        }
        self.write_to_file("INFO", message);
    }

    pub fn warn(&self, message: &str) {
        if self.debug_enabled {
            eprintln!("[WARN] {}", message);
        }
        self.write_to_file("WARN", message);
    }

    pub fn error(&self, message: &str) {
        eprintln!("[ERROR] {}", message);
        self.write_to_file("ERROR", message);
    }

    fn write_to_file(&self, level: &str, message: &str) {
        if let Some(ref log_path) = self.log_file {
            if let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(log_path)
            {
                let timestamp = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S%.3f UTC");
                let _ = writeln!(file, "[{}] [{}] {}", timestamp, level, message);
            }
        }
    }

    pub fn log_performance(&self, operation: &str, duration_ms: u64) {
        let message = format!("{} completed in {}ms", operation, duration_ms);
        if duration_ms > 50 {
            self.warn(&format!("SLOW: {}", message));
        } else {
            self.debug(&message);
        }
    }

    pub fn log_error_with_fallback(&self, operation: &str, error: &str) {
        let message = format!("{} failed: {} - falling back to default behavior", operation, error);
        self.warn(&message);
    }
}