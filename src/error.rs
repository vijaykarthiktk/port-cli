//! Structured error types for the `port` CLI.
//!
//! All errors implement [`thiserror::Error`] and carry enough context for the
//! user to understand what went wrong and how to fix it.

use thiserror::Error;

/// Top-level error enum for the `port` CLI.
#[derive(Debug, Error)]
pub enum PortError {
    /// The user does not have permission to inspect or kill the target process.
    #[error(
        "Permission denied: {0}\n\
         \n  Tip: re-run with elevated privileges:\n\
         \n      sudo port {1}"
    )]
    PermissionDenied(String, String),

    /// The requested port is already occupied.
    #[error("Port {0} is in use by {1} (PID {2})")]
    PortInUse(u16, String, u32),

    /// The requested port is free (used as a non-fatal signal in `check`).
    #[error("Port {0} is not in use")]
    PortFree(u16),

    /// A process with the given PID could not be found.
    #[error("Process with PID {0} not found.\n  It may have already exited.")]
    ProcessNotFound(u32),

    /// The port number is outside the valid range 1–65535.
    #[error("Invalid port {0}: must be in the range 1–65535")]
    InvalidPort(u32),

    /// The port range string is malformed.
    #[error(
        "Invalid port range \"{0}\".\n\
         \n  Expected format: START-END  (e.g.  3000-3010)"
    )]
    InvalidRange(String),

    /// The current platform is not supported.
    #[error("Platform not supported: {0}")]
    PlatformUnsupported(String),

    /// A network-level error occurred.
    #[error("Network error: {0}")]
    NetworkError(String),

    /// A kill operation failed.
    #[error("Failed to kill PID {0}: {1}\n  Try: sudo port free {2} --force")]
    KillFailed(u32, String, u16),

    /// Wraps a raw [`std::io::Error`].
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

impl PortError {
    /// Maps this error to a POSIX-style exit code.
    pub fn exit_code(&self) -> i32 {
        match self {
            PortError::PermissionDenied(..) => 13,
            PortError::PortInUse(..) => 1,
            PortError::PortFree(_) => 0,
            PortError::ProcessNotFound(_) => 2,
            PortError::InvalidPort(_) | PortError::InvalidRange(_) => 3,
            PortError::PlatformUnsupported(_) => 4,
            PortError::NetworkError(_) => 5,
            PortError::KillFailed(..) => 7,
            PortError::Io(_) => 6,
        }
    }
}
