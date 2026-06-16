use std::fmt;

/// Error types for find-pid
#[derive(Debug)]
pub enum FindPidError {
    /// Command execution error
    CommandError(String),
    /// Process not found
    ProcessNotFound,
    /// Permission denied
    PermissionDenied(u32),
    /// Invalid arguments
    InvalidArguments(String),
}

impl fmt::Display for FindPidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FindPidError::CommandError(msg) => write!(f, "Command error: {}", msg),
            FindPidError::ProcessNotFound => write!(f, "No processes found"),
            FindPidError::PermissionDenied(pid) => {
                write!(
                    f,
                    "Permission denied to kill process {}. Try using sudo.",
                    pid
                )
            }
            FindPidError::InvalidArguments(msg) => write!(f, "Invalid arguments: {}", msg),
        }
    }
}

impl std::error::Error for FindPidError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let error = FindPidError::CommandError("test error".to_string());
        assert_eq!(format!("{}", error), "Command error: test error");
    }

    #[test]
    fn test_process_not_found() {
        let error = FindPidError::ProcessNotFound;
        assert_eq!(format!("{}", error), "No processes found");
    }

    #[test]
    fn test_permission_denied() {
        let error = FindPidError::PermissionDenied(1234);
        assert!(format!("{}", error).contains("1234"));
    }
}
